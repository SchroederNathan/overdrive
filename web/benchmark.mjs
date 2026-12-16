// Run the delivery worker, Wasm and shaders on a local GPU. One simulation
// tick per picture, with a queue fence after every frame. These are costs,
// not browser refresh rates. No instrumentation is shipped to players.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { offscreen } from './gpu.mjs';

const [dir = 'web/dist', ...scenes] = process.argv.slice(2);
const worker = await import(resolve(dir, 'worker.mjs'));
const module = new WebAssembly.Module(readFileSync(resolve(dir, 'fixture.wasm')));
const width = Number(process.env.WIDTH ?? 2560), height = Number(process.env.HEIGHT ?? 1440);
const scale = Number(process.env.SCALE ?? 100);
assert(Number.isInteger(width) && width > 0 && width % 64 === 0 && Number.isInteger(height) && height > 0,
  'invalid readback size. fix: choose a positive height and a width divisible by 64');
assert(Number.isInteger(scale) && scale >= 45 && scale <= 100, 'invalid SCALE. fix: choose 45 through 100');

// Count the work reaching the driver, including instancing and both ink
// passes. A render pass can use more than one command buffer.
function counters() {
  let calls, triangles, bytes;
  function measure(device) {
    const write = device.queue.writeBuffer.bind(device.queue);
    device.queue.writeBuffer = (buffer, offset, data, start = 0, length) => {
      const element = data.BYTES_PER_ELEMENT ?? 1;
      bytes += length === undefined ? data.byteLength - start * element : length * element;
      return write(buffer, offset, data, start, length);
    };
    const create = device.createCommandEncoder.bind(device);
    device.createCommandEncoder = descriptor => {
      const encoder = create(descriptor);
      const begin = encoder.beginRenderPass.bind(encoder);
      encoder.beginRenderPass = options => {
        const pass = begin(options);
        for (const name of ['draw', 'drawIndexed']) {
          const draw = pass[name].bind(pass);
          pass[name] = (count, instances = 1, ...rest) => {
            calls++;
            triangles += Math.floor(count / 3) * instances;
            return draw(count, instances, ...rest);
          };
        }
        return pass;
      };
      return encoder;
    };
  }
  return { measure, reset() { calls = triangles = bytes = 0; }, read: () => ({ calls, triangles, bytes }) };
}

function summary(values) {
  values.sort((a, b) => a - b);
  const at = q => +values[Math.floor(values.length * q)].toFixed(3);
  return { median: at(.5), p95: at(.95) };
}

for (const scene of scenes.length ? scenes : ['quay', 'basin', 'teams', 'free']) {
  assert(['quay', 'basin', 'teams', 'free'].includes(scene), 'unknown scene. fix: choose quay, basin, teams or free');
  const meter = counters();
  meter.reset();
  const gpu = await offscreen(worker, module, false, { width, height, measure: meter.measure });
  const { game, session } = gpu;
  const call = (name, ...args) => assert.equal(game[name](session, ...args), 0, name);
  function put(bytes) {
    const ptr = game.allocate(session, bytes.length);
    new Uint8Array(game.memory.buffer, ptr, bytes.length).set(bytes);
  }
  function key(code) {
    put(new TextEncoder().encode(code));
    call('devices_key', 1);
  }
  function send(topic, payload) {
    put(worker.encode({ at:game.next_tick(session), player:0, kind:{ name:'Message', 0:{ topic, payload } } }, worker.input));
    call('input');
  }
  const args = worker.encode({ paused:false, entry:0 }, worker.argumentsShape);
  const start = Buffer.alloc(args.length + 8);
  start.set(args);
  start.writeBigUInt64LE(BigInt(worker.seed), args.length);
  put(start);
  call('make');
  call('devices_install');
  call('attach', 0, width, height, 1);
  await gpu.attach();
  call('devices_focus', 1);
  call('devices_lock', 1);
  if (scene !== 'basin') key(scene === 'free' ? 'KeyU' : 'KeyI');
  const match = scene === 'teams' || scene === 'free';
  if (match) key('KeyN');
  send('picture', [scale, 0]);
  if (match) call('advance', 320n);
  const rows = [];
  // The fixed quay sweep fits entirely inside the 180-tick countdown.
  // Practice runs use actual pilots and therefore change with game rules.
  for (let t = -24; t < (match ? 360 : 144); t++) {
    meter.reset();
    if (!match && t >= 0) call('devices_motion', 17, 0);
    const before = performance.now();
    call('advance', 1n);
    const advanced = performance.now();
    await gpu.frame(scale);
    const done = performance.now();
    if (t >= 0) rows.push({ simulationMS: advanced - before, frameMS: done - before, ...meter.read() });
  }
  await gpu.close();
  assert(rows.every(r => r.triangles > 1000 && r.bytes > 0), 'missing draw or upload. fix: check worker counters');
  const metrics = Object.fromEntries(Object.keys(rows[0]).map(k => [k, summary(rows.map(row => row[k]))]));
  console.log(JSON.stringify({ scene, width, height, scale, frames: rows.length, ...metrics }));
}

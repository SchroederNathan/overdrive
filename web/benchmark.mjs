// Run the delivery worker, Wasm and shaders on a local GPU. Use one tick
// per picture or feed a faster display clock to live Practice. Fence the
// queue after each picture. No instrumentation is shipped to players.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { offscreen } from './gpu.mjs';
import { options, pictureSettings, runnerSettings, presets } from './quality.mjs';

const [dir = 'web/dist', ...scenes] = process.argv.slice(2);
const hz = Number(process.env.HZ ?? 60);
assert([60,90,120,144].includes(hz), 'unsupported display rate. fix: use HZ=60, 90, 120 or 144');
// Keep the demo inside the first match in both releases. The fixed camera
// sweep must always end before the countdown does.
const seconds = Number(process.env.PRACTICE_SECONDS ?? 6);
assert(Number.isInteger(seconds) && seconds >= 1 && seconds <= 60,
  'invalid Practice duration. fix: set PRACTICE_SECONDS to a whole number from 1 to 60');
const preset = process.env.PRESET;
assert(!preset || Object.hasOwn(presets, preset), 'unknown PRESET. fix: use Performance, Balanced, High or Ultra');
const timestamps = process.env.TIMESTAMPS === '1';
// Count the work reaching the driver, including instancing and both ink
// passes. A render pass can use more than one command buffer.
function counters() {
  let calls, triangles, bytes, index, gpu, query, result, readback;
  function measure(device) {
    if (timestamps) {
      gpu = device;
      query = device.createQuerySet({type:'timestamp', count:16});
      result = device.createBuffer({size:128, usage:GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC});
      readback = device.createBuffer({size:128, usage:GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST});
    }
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
        if (timestamps) {
          assert(index < 16 && !options.timestampWrites, 'unexpected render passes. fix: update the benchmark queries');
          const timestampWrites = { querySet:query, beginningOfPassWriteIndex:index++, endOfPassWriteIndex:index++ };
          options = { ...options, timestampWrites };
        }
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
  // Resolve only after the timed interval. The sum excludes CPU work, the
  // queue wait and gaps between render passes. No readback on normal runs.
  async function read() {
    const counts = { calls, triangles, bytes };
    if (!timestamps) return counts;
    assert(index >= 4, 'missing timestamps. fix: check the scene and HUD passes');
    const encoder = gpu.createCommandEncoder();
    encoder.resolveQuerySet(query, 0, index, result, 0);
    encoder.copyBufferToBuffer(result, 0, readback, 0, 8 * index);
    gpu.queue.submit([encoder.finish()]);
    await readback.mapAsync(GPUMapMode.READ);
    const values = new BigUint64Array(readback.getMappedRange());
    let renderMS = 0;
    for (let i = 0; i < index; i += 2) {
      assert(values[i+1] >= values[i], 'GPU clock reset. fix: repeat the trial');
      renderMS += Number(values[i+1] - values[i]) / 1e6;
    }
    readback.unmap();
    return { ...counts, renderMS };
  }
  return { measure, read, reset() { calls = triangles = bytes = index = 0; } };
}

function summary(values) {
  values.sort((a, b) => a - b);
  const at = q => +values[Math.floor(values.length * q)].toFixed(3);
  return { median: at(.5), p95: at(.95), p99: at(.99) };
}

async function build(directory, preset) {
  const worker = await import(resolve(directory, 'worker.mjs'));
  const module = new WebAssembly.Module(readFileSync(resolve(directory, 'fixture.wasm')));
  const settings = preset && options(presets[preset]);
  const resolution = settings ? settings.resolution : 100;
  const outputScale = Math.max(1, resolution / 100);
  const width = Math.round(Number(process.env.WIDTH ?? 2560) * outputScale);
  const height = Math.round(Number(process.env.HEIGHT ?? 1440) * outputScale);
  const scale = Number(process.env.SCALE ?? Math.min(100, resolution));
  assert(Number.isInteger(width) && width > 0 && width % 64 === 0 && Number.isInteger(height) && height > 0,
    'invalid readback size. fix: choose a positive height and a width divisible by 64');
  assert(Number.isInteger(scale) && scale >= 45 && scale <= 100, 'invalid SCALE. fix: choose 45 through 100');
  return { worker, module, preset, settings, width, height, scale };
}

async function prepare({worker, module, preset, settings, width, height, scale}, scene) {
  const meter = counters();
  meter.reset();
  const gpu = await offscreen(worker, module, false, { width, height, timestamps, measure: meter.measure });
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
  if (settings) {
    send('preferences', Object.values(runnerSettings(settings)));
    send('picture', Object.values(pictureSettings(settings, scale)));
  } else {
    send('picture', [scale, 0]); // Two-byte scale for older builds.
  }
  if (match) call('advance', 320n);
  const rows = [];
  let ticks = 0;
  async function frame(t) {
    meter.reset();
    if (!match && t >= 0) call('devices_motion', 17, 0);
    let phase = 1, steps = 1;
    const before = performance.now();
    if (hz > 60) {
      call('live', 1000 + (t + hz) * 1000 / hz);
      const turn = new DataView(game.memory.buffer, game.output(session), game.output_len(session));
      assert(turn.getUint8(0) & 1, 'skipped picture. fix: check the Practice clock');
      phase = turn.getFloat32(1, true);
      steps = turn.getUint32(5, true);
    } else {
      call('advance', 1n);
    }
    const advanced = performance.now();
    await gpu.frame(scale, phase);
    const done = performance.now();
    if (t >= 0) {
      ticks += steps;
      rows.push({ simulationMS: advanced - before, frameMS: done - before, ...await meter.read() });
    }
  }
  async function finish(baseline) {
    await gpu.close();
    assert.equal(ticks, match ? 60 * seconds : 144, 'wrong simulation length. fix: check the synthetic clock');
    assert(rows.every(r => r.triangles > 1000 && r.bytes > 0), 'missing draw or upload. fix: check worker counters');
    const metrics = Object.fromEntries(Object.keys(rows[0]).map(k => [k, summary(rows.map(row => row[k]))]));
    const overInterval = rows.filter(row => row.frameMS > 1000 / hz).length;
    console.log(JSON.stringify({ scene, preset, baseline, width, height, scale, hz, ticks,
      frames:rows.length, overInterval, ...metrics }));
  }
  return { frame, finish };
}

// Compare each picture on the same GPU, waiting for the queue to drain
// between submissions. Swap order on every frame to share clock changes.
const current = await build(dir, preset);
const baseline = process.env.BASELINE && await build(process.env.BASELINE);
const defaults = hz > 60 ? ['teams','free'] : ['quay','basin','teams','free'];
for (const scene of scenes.length ? scenes : defaults) {
  assert(['quay', 'basin', 'teams', 'free'].includes(scene), 'unknown scene. fix: choose quay, basin, teams or free');
  const match = scene === 'teams' || scene === 'free';
  assert(hz === 60 || match, 'high refresh needs a match. fix: choose teams or free');
  const next = await prepare(current, scene);
  const old = baseline && await prepare(baseline, scene);
  // The fixed quay sweep fits entirely inside the 180-tick countdown.
  // Practice uses actual pilots and therefore changes with game rules.
  // Warm the cadence detector for one second at higher refresh rates.
  for (let t = hz > 60 ? -hz : -24; t < (match ? hz * seconds : 144); t++) {
    if (old && (t & 1)) await old.frame(t);
    await next.frame(t);
    if (old && !(t & 1)) await old.frame(t);
  }
  if (old) await old.finish(true);
  await next.finish(false);
}

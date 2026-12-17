// Feed a synthetic display clock to the shipped worker. Read each frame back
// so drawing one pose twice cannot count as two distinct pictures.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { offscreen } from './gpu.mjs';

const flags = process.argv.slice(2);
const dir = flags.find(arg => !arg.startsWith('--')) ?? 'web/dist';
const free = flags.includes('--free');
const off = flags.includes('--no-smoothing');
const baseline = flags.includes('--baseline');
const hz = Number(process.env.HZ ?? 120);
assert([60, 90, 120, 144].includes(hz), 'unknown refresh rate. fix: choose HZ=60, 90, 120 or 144');
const worker = await import(resolve(dir, 'worker.mjs'));
const module = new WebAssembly.Module(readFileSync(resolve(dir, 'fixture.wasm')));
const gpu = await offscreen(worker, module, false, { width: 960, height: 540, quiet: true });
const { game, session } = gpu;
const call = (name, ...args) => assert.equal(game[name](session, ...args), 0, name);
function put(bytes) {
  const ptr = game.allocate(session, bytes.length);
  new Uint8Array(game.memory.buffer, ptr, bytes.length).set(bytes);
}
const args = worker.encode({ paused:false, entry:0 }, worker.argumentsShape);
const start = Buffer.alloc(args.length + 8);
start.set(args);
start.writeBigUInt64LE(BigInt(worker.seed), args.length);
put(start);
call('make');
call('devices_install');
call('attach', 0, gpu.width, gpu.height, 1);
await gpu.attach();
call('devices_focus', 1);
call('devices_lock', 1);
for (const key of [free ? 'KeyU' : 'KeyI', 'KeyW', 'ArrowRight']) {
  put(new TextEncoder().encode(key));
  call('devices_key', 1);
}
if (off) {
  const picture = { topic:'picture', payload:[100,0,2,2,2,1,0] };
  put(worker.encode({ at:game.next_tick(session), player:0, kind:{ name:'Message', 0:picture } }, worker.input));
  call('input');
}
call('advance', 200n);
let ticks = 0, draws = 0, repeats = 0, last;
const pictures = new Set();
for (let i = -60; i < hz; i++) {
  // Calling Wasm directly bypasses Exact's worker clock. When a steady
  // display matches the tick rate, pace() adds one microsecond on lock
  // so rounding to whole nanoseconds cannot alternate zero and two ticks.
  const alignment = hz === 60 && i > -60 ? 0.001 : 0;
  call('live', 1000 + (i + 60) * 1000 / hz + alignment);
  const turn = Buffer.from(game.memory.buffer, game.output(session), game.output_len(session));
  if (i >= 0) {
    const advanced = turn.readUInt32LE(5);
    if (hz === 60) assert.equal(advanced, 1, 'uneven clock. fix: match the worker pacing on a 60 Hz display');
    ticks += advanced;
  }
  if (!(turn[0] & 1)) continue;
  await gpu.frame(100, turn.readFloatLE(1));
  if (i < -1) continue;
  const hash = createHash('sha256');
  await gpu.sample(bytes => hash.update(bytes));
  const fingerprint = hash.digest('hex');
  if (i >= 0) {
    draws++;
    pictures.add(fingerprint);
    if (fingerprint === last) repeats++;
  }
  last = fingerprint;
}
await gpu.close();
console.log({ mode:free ? 'free' : 'teams', hz, ticks, draws, repeats, distinct:pictures.size });
assert.equal(ticks, 60);
assert.equal(draws, hz);
assert.equal(repeats, baseline || off ? hz - ticks : 0,
  'unexpected repeated frames. fix: check Practice smoothing at the presentation phase');
assert.equal(pictures.size, baseline || off ? ticks : draws);

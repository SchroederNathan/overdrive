// Feed a 120 Hz display clock to the shipped worker. Read each frame back
// so drawing one pose twice cannot count as two distinct pictures.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { offscreen } from './gpu.mjs';

const dir = process.argv[2] ?? 'web/dist';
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
for (const key of ['KeyI', 'KeyW', 'ArrowRight']) {
  put(new TextEncoder().encode(key));
  call('devices_key', 1);
}
call('advance', 200n);
let ticks = 0, draws = 0, repeats = 0, last;
for (let i = -60; i < 120; i++) {
  call('live', 1000 + (i + 60) * 1000 / 120);
  const turn = Buffer.from(game.memory.buffer, game.output(session), game.output_len(session));
  if (i >= 0) ticks += turn.readUInt32LE(5);
  if (!(turn[0] & 1)) continue;
  await gpu.frame(100, turn.readFloatLE(1));
  const { fingerprint } = await gpu.sample();
  if (i >= 0) {
    draws++;
    if (fingerprint === last) repeats++;
  }
  last = fingerprint;
}
await gpu.close();
console.log({ ticks, draws, repeats });
assert.equal(ticks, 60);
assert.equal(draws, 120);
if (!process.argv.includes('--baseline')) assert.equal(repeats, 0, 'repeated Practice frames. fix: sample movement at the presentation phase');

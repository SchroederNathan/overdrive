// Compare a complete native device-input victory with the same run in the delivered WebAssembly.
import { readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import assert from 'node:assert/strict';

const dir = process.argv.slice(2).find(arg => arg !== '--gpu') ?? 'web/dist';
const worker = await import(resolve(dir, 'worker.mjs'));
const { argumentsShape, seed, encode } = worker;
const module = new WebAssembly.Module(readFileSync(join(dir, 'fixture.wasm')));
const gpu = process.argv.includes('--gpu') ? await (await import('./gpu.mjs')).offscreen(worker, module) : null;
const game = gpu?.game ?? new WebAssembly.Instance(module, {}).exports;
const session = gpu?.session ?? game.session_new(1, 1n);
const put = bytes => {
  const offset = game.allocate(session, bytes.length);
  new Uint8Array(game.memory.buffer, offset, bytes.length).set(bytes);
};
function call(method, ...args) {
  assert.equal(game[method](session, ...args), 0, method);
}
const args = encode({ paused: false }, argumentsShape);
const start = Buffer.alloc(args.length + 8);
start.set(args);
start.writeBigUInt64LE(seed, args.length);
put(start);
call('make');
call('devices_install');
call('attach', 0, gpu?.width ?? 1280, gpu?.height ?? 720, 1);
if (gpu) await gpu.attach();
call('devices_focus', 1);
const events = readFileSync('target/pilot/victory.script','utf8').trim().split('\n').map(line => line.split(' '));
const [ticks, hash] = readFileSync('target/pilot/victory.hash','utf8').trim().split(' ');
let i = 0;
for (let t = 0; t < Number(ticks); t++) {
  while (i < events.length && Number(events[i][0]) === t) {
    const [, kind, code, state] = events[i++];
    switch (kind) {
      case 'lock': call('devices_lock', +(code === 'granted')); break;
      case 'motion': call('devices_motion', Number(code), Number(state)); break;
      case 'button': {
        const button = ['MouseLeft', 'MouseMiddle', 'MouseRight'].indexOf(code);
        assert(button >= 0);
        call('devices_button', button, +(state === 'down'));
        break;
      }
      case 'key':
        put(new TextEncoder().encode(code));
        call('devices_key', +(state === 'down'));
        break;
      default: throw Error(kind);
    }
  }
  call('advance', 1n);
  if (gpu) await gpu.frame();
  else {
    call('frame', 0, 1);
    assert(game.output_len(session) > 0);
  }
}
assert.equal(events.length, i);
call('hash');
const result = Buffer.from(game.memory.buffer,game.output(session),game.output_len(session)).toString();
assert.equal(result, hash, 'WebAssembly and the native run diverged');
assert.equal(game.panicked(session), 0);
if (gpu) await gpu.close();
else game.session_free(session);
console.log('Native and web victory agree over', ticks, 'frames and', i, 'device events. Hash', result);

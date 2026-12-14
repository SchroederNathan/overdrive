// Run after building the web page with Bun. The optional argument is a second
// copy of the same build, e.g. a directory downloaded from the public site.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';


const dir = process.argv[2] ?? import.meta.dirname + '/dist';
const { argumentsShape, seed, encode, input, decodeReport } = await import(resolve(dir, 'worker.mjs'));
const tickRate = 60;
const module = new WebAssembly.Module(readFileSync(join(dir, 'fixture.wasm')));
const sizes = [
  [1280, 720, 1], [1280, 720, 2], [812, 375, 1.5], [393, 852, 1.5],
  [3440, 1440, Math.sqrt(2560 / 3440)], [3840, 2160, .4], [3840, 2160, 1],
  [390, 844, Math.sqrt(1920 * 1080 / (390 * 844))], [640, 360, 4.5],
];

for (const [width, height, ratio] of sizes) {
  const wasm = new WebAssembly.Instance(module, {}).exports;
  const session = wasm.session_new(1, 1n);
  const request = (name, ...args) => assert.equal(wasm[name](session, ...args), 0, name);
  const put = bytes => {
    const at = wasm.allocate(session, bytes.length);
    new Uint8Array(wasm.memory.buffer, at, bytes.length).set(bytes);
  };
  const output = () => Buffer.from(wasm.memory.buffer, wasm.output(session), wasm.output_len(session));
  const key = (code, down) => {
    put(new TextEncoder().encode(code));
    request('devices_key', +down);
  };
  const args = encode({ paused: false, entry: 0 }, argumentsShape);
  const start = Buffer.alloc(args.length + 8);
  start.set(args);
  start.writeBigUInt64LE(seed, args.length);
  put(start);
  request('make');
  request('devices_install');
  const bridge = wasm.bridge_new(session, true);
  assert(bridge);
  // The bridge publishes only values that changed since the last frame.
  const published = {};
  const screen = () => {
    request('bridge_take', bridge);
    const bytes = output();
    for (const name of ['panel', 'tab', 'pulse']) {
      const offset = bytes.indexOf(name);
      if (offset < 0) continue;
      if (bytes[offset - 5] === 3) {
        delete published[name];
        continue;
      }
      assert(offset >= 9 && bytes.readUInt32LE(offset + name.length) === 1,
        `malformed ${name} publication`);
      published[name] = bytes[offset + name.length + 4];
    }
    return published.panel;
  };
  request('attach', 0, width, height, ratio);
  request('frame', 0, 1);
  assert(wasm.output_len(session) > 0, 'the held start needs a frame before any input');
  assert.equal(screen(), 0);
  request('report', 0, 1);
  const report = decodeReport(output());
  assert.equal(report.tick, 0);
  assert(report.pixels.every(n => n > 0));
  request('devices_focus', 1);

  // Read the frame buffer actually sent to the GPU. In render.rs the first
  // vector is position and look, the second is the clock and ammo counter.
  let tick = 0;
  function advance(n, flash, shots, ammo) {
    request('advance', BigInt(n));
    tick += n;
    request('frame', 0, 1);
    const frame = output();
    const marker = Buffer.from(new Float32Array([tick / tickRate, flash, shots, 64 + ammo]).buffer);
    const index = frame.indexOf(marker);
    assert(index >= 16, `missing frame header or unexpected ammo at tick ${tick}`);
    return {
      yaw: frame.readFloatLE(index - 8),
      pitch: frame.readFloatLE(index - 4),
      arrival: frame.readFloatLE(index + 40),
      focal: frame.readFloatLE(index + 56),
      speed: frame.readFloatLE(index + 68),
      attached: frame.readFloatLE(index + 84),
      reachable: frame.readFloatLE(index + 88),
    };
  }
  function drag(x, y) {
    for (const phase of [0, 1, 2]) request('devices_pointer', width / 2 + x, height / 2 + y, 0, 0, phase);
  }
  drag(-100, 40);
  assert.equal(advance(1, 999, 0, 24).yaw, 0);
  for (const code of ['KeyL', 'KeyW', 'KeyV']) key(code, true);
  drag(8, 9);
  drag(14, 10);
  const turn = advance(1, 999, 0, 24);
  assert(Math.abs(turn.yaw - .132) < 1e-5 && Math.abs(turn.pitch + .114) < 1e-5);
  assert(advance(16, 999, 0, 24).speed > 12);
  key('KeyJ', true);
  drag(-10, -14);
  const shot = advance(1, 0, 1, 23);
  assert(Math.abs(shot.yaw - .072) < 1e-5 && Math.abs(shot.pitch + .03) < 1e-5);
  request('devices_focus', 0);
  request('devices_focus', 1);
  drag(200, 200);
  const stopped = advance(18, 18, 1, 23);
  assert.equal(stopped.yaw, shot.yaw);
  assert.equal(stopped.speed, 0);

  // Locked motion can exceed the entire display in either direction.
  request('devices_lock', 1);
  request('devices_motion', 8000, -2000);
  const spun = advance(1, 19, 1, 23);
  assert(Math.abs(spun.yaw - (shot.yaw + 20 - 6 * Math.PI)) < 1e-5);
  assert(Math.abs(spun.pitch - 89 * Math.PI / 180) < 1e-5);
  request('devices_lock', 0);
  request('devices_motion', -8000, 2000);
  assert.equal(advance(1, 20, 1, 23).yaw, spun.yaw);
  request('devices_lock', 1);
  request('devices_motion', -8000, 0);
  assert(Math.abs(advance(1, 21, 1, 23).yaw - shot.yaw) < 1e-5);
  // The first wave resets the arrival clock without changing the ammo counter.
  assert.equal(advance(20, 41, 1, 23).arrival, 0);
  assert.equal(advance(8, 49, 1, 23).arrival, 8);
  assert.equal(advance(20, 69, 1, 23).arrival, 24);
  for (const mode of [1, 0]) {
    for (const edge of [1, 0]) {
      put(new TextEncoder().encode('map'));
      request('devices_action', edge);
      request('advance', 1n);
      request('frame', 0, 1);
    }
    assert.equal(screen(), mode);
  }
  // Touch dispatches these same key events. A shop purchase must survive
  // tab changes and resume with the new ammo counter on the first live frame.
  const tap = (code, panel, tab) => {
    for (const down of [true, false]) {
      key(code, down);
      request('advance', 1n);
      request('frame', 0, 1);
      assert.equal(screen(), panel, code);
      assert.equal(published.tab, tab, code);
    }
  };
  tap('KeyB', 2, 0);
  tap('KeyF', 2, 0); // Full health, no charge.
  tap('Digit6', 2, 0); // No power installed.
  tap('KeyG', 2, 0); // Reserve costs more than the opening wallet.
  tap('KeyQ', 2, 2);
  tap('KeyE', 2, 0);
  tap('KeyX', 2, 2);
  tap('KeyX', 2, 0);
  tap('KeyE', 2, 1);
  tap('Digit1', 2, 1);
  tap('KeyE', 2, 2);
  tap('Digit2', 2, 2); // 10 CR left, decline.
  tap('KeyQ', 2, 1);
  tap('KeyB', 0, 1);
  // The two map-close edges and the final B release advanced the clock.
  tick += 3;
  assert(Math.abs(advance(1, 999, 1, 16).yaw - shot.yaw) < 1e-5);
  // Exercise the pause menu and the independent scene scale on the actual game.
  const send = (topic, payload) => {
    put(encode({ at: wasm.next_tick(session), player: 0,
      kind: { name: 'Message', 0: { topic, payload } } }, input));
    request('input');
  };
  assert.equal(published.pulse, undefined);
  send('picture', [75, 1]);
  send('preferences', [96, 2, 1, 0, 200, 1, 0, 2, 0, 1]);
  request('devices_lock', 1);
  request('devices_motion', 80, -80);
  const wide = advance(1, 999, 1, 16);
  screen();
  assert.equal(published.pulse, tick % 256);
  assert(Math.abs(wide.focal - 1 / Math.tan(48 * Math.PI / 180)) < 1e-5);
  assert(Math.abs(wide.yaw - shot.yaw - .4) < 1e-5);
  assert(Math.abs(wide.pitch - spun.pitch + .4) < 1e-5);
  send('preferences', [60, 0, 0, 0, 50, 0, 100, 2, 65, 0]);
  request('devices_motion', -80, 1200);
  const narrow = advance(1, 999, 1, 16);
  screen();
  assert.equal(published.pulse, tick % 256);
  assert(Math.abs(narrow.focal - Math.sqrt(3)) < 1e-5);
  assert(Math.abs(narrow.yaw - wide.yaw + .1) < 1e-5);
  assert(Math.abs(narrow.pitch - wide.pitch + 1.5) < 1e-5);
  assert.equal(narrow.reachable, 1);
  send('picture', [100, 0]);
  for (const code of ['KeyE', 'KeyZ', 'KeyH']) {
    key(code, true);
    assert.equal(advance(1, 999, 1, 16).attached, +(code === 'KeyH'), code);
    key(code, false);
    assert.equal(advance(1, 999, 1, 16).attached, 0);
  }
  screen();
  assert.equal(published.pulse, undefined, 'fixed resolution releases the frame publication');
  wasm.session_free(session);
  console.log(`Passed touch, mouse and settings at ${width}×${height}, pixel ratio ${ratio}`);
}

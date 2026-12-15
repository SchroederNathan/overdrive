// Replay every event stream from tests/pilot/clients.rs using the
// shipped session ABI. Compare every predicted tick, including the last
// client step that confirms the end of the recording.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const dir = resolve(process.argv[2] ?? 'web/dist');
const { argumentsShape, seed, encode } = await import(pathToFileURL(resolve(dir, 'worker.mjs')));
const module = new WebAssembly.Module(readFileSync(resolve(dir, 'fixture.wasm')));
const start = Buffer.concat([encode({ paused: false, entry: 0 }, argumentsShape), Buffer.alloc(8)]);
start.writeBigUInt64LE(seed, start.length - 8);
const fix = 'fix: run OVERSLOP_RECORD=1 cargo test --locked --test network confirm_the_court and rebuild the page';

function replay(slot, tape, end, omitJoin = false) {
  const game = new WebAssembly.Instance(module, {}).exports;
  const session = game.session_new(1, 1n);
  let offset = 0, events = 0;
  const put = bytes => {
    const ptr = game.allocate(session, bytes.length);
    new Uint8Array(game.memory.buffer, ptr, bytes.length).set(bytes);
  };
  function take(n) {
    assert.ok(offset + n <= tape.length, 'truncated client recording. ' + fix);
    offset += n;
    return tape.subarray(offset - n, offset);
  }
  try {
    put(start);
    assert.equal(game.make(session), 0, fix);
    for (let tick = 0; tick <= end; tick++) {
      const count = take(4).readUInt32LE();
      for (let i = 0; i < count; i++) {
        const input = take(take(4).readUInt32LE());
        assert.equal(input.readBigUInt64LE(), BigInt(tick), fix);
        if (omitJoin && tick === 0 && i === 0) continue;
        put(input);
        assert.equal(game.input(session), 0, fix);
        events++;
      }
      assert.equal(game.advance(session, 1n), 0, fix);
      assert.equal(game.hash(session), 0, fix);
      const actual = Buffer.from(game.memory.buffer, game.output(session), game.output_len(session)).toString();
      const expected = take(8).readBigUInt64LE().toString(16).padStart(16, '0');
      assert.equal(actual, expected, `seat ${slot} diverged at tick ${tick}. ${fix}`);
    }
    assert.equal(offset, tape.length, fix);
    assert.equal(game.panicked(session), 0, fix);
    console.log(`Seat ${slot} · ${events} events and ${end+1} native/Wasm state hashes agree.`);
  } finally {
    game.session_free(session);
  }
}

for (const [dir, players, end] of [['duo', 2, 11606], ['squad/trio', 3, 11088], ['squad', 4, 10163]]) {
  console.log(`${players} players`);
  for (let slot = 0; slot < players; slot++) {
    const tape = readFileSync(`target/${dir}/seat-${slot}.inputs`);
    assert.throws(() => replay(slot, tape, end, true), /diverged at tick 0\./);
    replay(slot, tape, end);
  }
}

// Run with Bun in a game checkout whose linked Exact repo has the PR base.
// Only the codec runs inside the timer. Verify both outputs before timing.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { wireMode } from '../engine/game/web/build.mjs';

const base = 'e5527fa52028004d0982632c7c1e27a6262d5671';
const git = (...args) => execFileSync('git', ['-C', 'engine', ...args], {encoding:'utf8'});
const versions = [base, git('rev-parse', 'HEAD').trim()];
const sources = versions.map(at => git('show', at + ':game/web/wire.mjs'));
const shape = { seq:'U8', max:32768 };
const message = { record:[['topic','Str'], ['payload',{seq:'U8'}]] };
const input = { record:[
  ['at','U64'], ['player','U8'], ['kind',{variants:[[5,'Message',[['0',message]]]]}],
] };

function codec(text, worker) {
  const source = worker ? wireMode(text, false) : 'const BRIDGE = true;\n' + text;
  // Load the same specialized writer as Exact's publication-wire tests.
  return new Function(source.replaceAll('export ', '') + '\nreturn {encode, decode, encodedSize};')();
}

let sum = 0;
for (const mode of ['pageRoundTrip', 'workerMessage']) {
  const worker = mode === 'workerMessage';
  // One input, each roster's ordinary host frame, the 8 KiB reference
  // payload and the first four-player checkpoint.
  for (const size of [23, 49, 67, 85, 8192, 8657]) {
    const payload = Array.from({length:size}, (_, i) => i & 255);
    const event = { at:83n, player:1, kind:{name:'Message', 0:{topic:'duo', payload}} };
    const count = size >= 8192 ? 8 : 600;
    const pair = sources.map(raw => codec(raw, worker));
    const bytes = pair.map(c => worker ? c.encode(event, input) : c.encode(payload, shape));
    assert.deepEqual(bytes[0], bytes[1]);
    const runs = pair.map(({encode, decode, encodedSize}, i) => {
      if (!worker) {
        assert.deepEqual(decode(bytes[i], shape), payload);
        assert.equal(encodedSize(payload, shape, 65536), bytes[i].length);
      }
      const op = worker
        ? () => encode(event, input)[size - 1]
        : () => encodedSize(payload, shape, 65536) + decode(encode(payload, shape), shape)[size - 1];
      return () => {
        const begin = performance.now();
        for (let j = 0; j < count; j++) sum += op();
        return 1000 * (performance.now() - begin) / count;
      };
    });
    for (const run of runs) run();
    const samples = [[], []];
    for (let k = 0; k < 31; k++) {
      for (const i of k % 2 ? [1, 0] : [0, 1]) samples[i].push(runs[i]());
    }
    for (const [i, values] of samples.entries()) {
      values.sort((a,b) => a - b);
      console.log(JSON.stringify({mode, size, revision:versions[i], batches:values.length, count,
        median_us:values[15], p95_us:values[29]}));
    }
  }
}
assert.ok(sum, 'measurement unused. fix: verify the sampled bytes');

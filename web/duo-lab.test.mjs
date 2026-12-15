import assert from 'node:assert/strict';
import { test } from 'node:test';
import { verifyLoad, facing } from './duo-lab.mjs';

test('every browser must render inside the measured interval of all the other rooms', () => {
  for (const count of [2,3,4]) {
    const load = { rooms: 7, players_per_room:count, players:7*count, all_rooms_active_ms: [100, 5000],
      measured_ticks_per_room: 360, frames_verified: 7*360*count, digests_verified: 21 };
    const verify = (change = {}, start = 105, end = 4105) =>
      verifyLoad({ ...load, ...change }, 8, count, [start, end], 4000);
    assert.equal(verify().sharedMS, 4000);
    for (const change of [{rooms: 6}, {frames_verified: 5039}, {digests_verified: 0}, {players_per_room:1},
      {players:load.players-1}, {all_rooms_active_ms:[106,5000]}, {all_rooms_active_ms:[100,4104]}]) {
      assert.throws(() => verify(change));
    }
    assert.throws(() => verify({}, 105, 2105));
  }
});

test('the film camera turns each guest toward the host from the tick-zero positions', () => {
  const snapshot = Buffer.alloc(8657);
  snapshot.writeUInt32LE(2,4786);
  for (const [i,x] of [2,-2,1.6].entries()) {
    const base = 4790+1277*i;
    snapshot.writeFloatLE(x,base);
    snapshot.writeFloatLE(i===2 ? 1.6 : 0,base+4);
  }
  assert.equal(facing(snapshot,1,4)[0], -Math.PI/2);
  assert.equal(facing(snapshot,2,4)[0], Math.PI/2);
  assert.equal(facing(snapshot,3,4)[0], -Math.PI*3/4);
  assert.throws(() => facing(snapshot,0,3));
  snapshot.writeUInt32LE(1,6);
  assert.throws(() => facing(snapshot,0,4));
});

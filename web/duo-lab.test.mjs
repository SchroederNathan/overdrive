import assert from 'node:assert/strict';
import { test } from 'node:test';
import { verifyLoad } from './duo-lab.mjs';

test('both browsers must render entirely inside the other rooms’ common interval', () => {
  const load = { rooms: 7, all_rooms_active_ms: [100, 5000], measured_ticks_per_room: 360,
    frames_verified: 5040, digests_verified: 21 };
  const verify = (change = {}, start = 105, end = 4105) =>
    verifyLoad({ ...load, ...change }, 8, [start, end], 4000);
  assert.equal(verify().sharedMS, 4000);
  for (const change of [{rooms: 6}, {frames_verified: 5039}, {digests_verified: 0},
    {all_rooms_active_ms:[106,5000]}, {all_rooms_active_ms:[100,4104]}]) {
    assert.throws(() => verify(change));
  }
  assert.throws(() => verify({}, 105, 2105));
});

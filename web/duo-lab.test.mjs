import assert from 'node:assert/strict';
import { test } from 'node:test';
import { verifyLoad, facing, compareBroadcasts, offlineOverlap } from './duo-lab.mjs';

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

test('all couriers receive identical checkpoints and shared frames through a simultaneous reconnect', () => {
  const checkpoint = (epoch, slot, tick) => Buffer.from([1,epoch,0,0,0,slot,tick,0,0,0,11,12,13]);
  const frame = (epoch, tick) => Buffer.from([2,epoch,0,0,0,tick,0,0,0,14,15,16]);
  for (const n of [2,3,4]) {
    // A dropped client can miss the last old frame. Its checkpoint still
    // has to restore the same tick as every other client.
    const tracks = Array.from({length:n}, (_,i)=>[checkpoint(1,i,0),frame(1,1),
      ...(i ? [frame(1,2)] : []),checkpoint(2,i,2),frame(2,3)]);
    assert.deepEqual(compareBroadcasts(tracks), {players:n,epochs:2,sharedFrames:2});
    for (const index of [0,1,3,4]) {
      const packet = tracks.at(-1)[index];
      packet[packet.length-1] ^= 1;
      assert.throws(()=>compareBroadcasts(tracks), /disagree/);
      packet[packet.length-1] ^= 1;
    }
    tracks.at(-1).pop();
    tracks.at(-1).pop();
    assert.throws(()=>compareBroadcasts(tracks), /checkpoint/);
  }
});

test('a full outage needs a gap shared by all browsers before anyone reconnects', () => {
  const first = [{opened:1,closed:200}, {opened:460}];
  const last = [{opened:30,closed:240}, {opened:490}];
  assert.equal(offlineOverlap([first, last]), 220);
  assert.throws(()=>offlineOverlap([first, [{opened:30,closed:470}, {opened:800}]]), /overlap/);
  assert.throws(()=>offlineOverlap([first, [{opened:30}]]), /overlap/);
});

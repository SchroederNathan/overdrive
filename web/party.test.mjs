import { test } from 'node:test';
import assert from 'node:assert/strict';
import { arrival, Party } from './party.mjs';

const key = 'f'.repeat(32);
test('a direct invite is removed from the address bar and outranks an old ticket', () => {
  const location = new URL('https://arena.test/?entry=2#join=' + key);
  let cleared;
  const found = arrival(location, {replaceState: (_, _title, url) => { cleared = url; }}, key);
  assert.deepEqual(found, {type:'join', invite:key});
  assert.equal(cleared, '/?entry=2');
  assert.equal(arrival(new URL('https://arena.test/#join=bad'), {}, null), null);
});

function rig() {
  const history = [], sockets = [], timers = [];
  const party = new Party({
    open: () => {
      const sent = [];
      const s = { readyState: 1, bufferedAmount: 0, sent, send: msg => sent.push(msg), close: () => s.onclose() };
      sockets.push(s);
      return s;
    },
    deliver: bytes => history.push(['bytes',bytes[0]]),
    clock: live => history.push(['clock',live]),
    save: key => history.push(['save',key]),
    update: state => history.push(['state',state.status]),
    later: fn => history.push(['retry',fn]),
    timeout: fn => timers.push(fn),
  });
  party.connect({type:'create'});
  const seat = s => {
    s.onopen();
    s.onmessage({data:JSON.stringify({type:'seat',slot:0,ticket:key,invite:'i'.repeat(32)})});
  };
  seat(sockets[0]);
  return {party,history,sockets,seat,timers};
}
const binary = (prefix, size=64) => {
  const bytes = new Uint8Array(size);
  bytes.set(prefix);
  return bytes.buffer;
};
test('the simulation stays held until the first checkpoint and pauses when the friend leaves', () => {
  const { party, history, sockets:[s] } = rig();
  party.ready();
  assert.equal(s.sent.at(-1),'{"type":"ready"}');
  const room = playing => s.onmessage({data:JSON.stringify({type:'room',playing,ready:[true,playing],connected:[true,true]})});
  room(true);
  assert.ok(!history.some(([t,v])=>t==='clock' && v));
  s.onmessage({data:binary([1,2])});
  assert.deepEqual(history.filter(([t])=>t==='clock'||t==='bytes').slice(-2),[['bytes',1],['clock',true]]);
  const before = s.sent.length;
  party.command('command',new Uint8Array(binary([3,1],23)));
  assert.equal(s.sent.length,before);
  party.command('command',new Uint8Array(binary([3,2],23)));
  assert.equal(s.sent.length,before+1);
  room(false);
  assert.equal(history.filter(([t])=>t==='clock').at(-1)[1],false);
});

test('a malformed room or checkpoint cannot start the playback clock', () => {
  for (const data of ['null','{"type":"room"}',binary([1,1],6),binary([1,0]),
    binary([1,1,0,0,0,1]),binary([1,1],32769)]) {
    const {party,history,sockets:[s]}=rig();
    party.ready();
    s.onmessage({data});
    assert.equal(party.live,false);
    assert.ok(!history.some(([k])=>k==='bytes'));
    assert.ok(!party.admitted);
  }
});

test('a dead connection freezes both clocks even without a socket close event', () => {
  const {party,sockets:[s],timers,history} = rig();
  party.ready();
  s.onmessage({data:binary([1,2])});
  assert.ok(party.live);
  for (let n=0;n<4 && timers.length;n++) timers.shift()();
  assert.ok(!party.live);
  assert.equal(history.filter(([k])=>k==='retry').length,1);
  assert.equal(party.state.status,'reconnecting');
});

test('waiting heartbeats keep the lobby, and stale checkpoints cannot unpause it', () => {
  const {party,sockets:[s],timers,history}=rig();
  party.ready();
  s.onmessage({data:binary([1,2])});
  party.pause();
  for (let i=0;i<8;i++) {
    s.onmessage({data:'{"type":"heartbeat"}'});
    timers.shift()?.();
  }
  assert.ok(party.admitted);
  party.ready();
  s.onmessage({data:binary([1,2])});
  assert.ok(!party.live);
  s.onmessage({data:binary([1,3])});
  assert.ok(party.live);
  s.onmessage({data:binary([2,3],45)});
  s.onmessage({data:binary([2,3],44)});
  assert.equal(history.filter(([k])=>k==='bytes').length,3);
  assert.ok(!party.live);
});
test('reconnect uses the private ticket, stale socket events do nothing, and leaving cancels retries', () => {
  const {party,history,sockets,seat}=rig();
  party.ready();
  sockets[0].onclose();
  history.find(([t])=>t==='retry')[1]();
  seat(sockets[1]);
  assert.deepEqual(JSON.parse(sockets[1].sent[0]),{type:'resume',ticket:key});
  assert.equal(sockets[1].sent.at(-1),'{"type":"ready"}');
  sockets[0].onmessage({data:JSON.stringify({type:'ended'})});
  assert.equal(party.active,true);
  party.leave();
  assert.equal(party.active,false);
  assert.deepEqual(history.filter(([k])=>k==='save').at(-1),['save',null]);
});

test('leaving clears local credentials immediately and waits for the room to close before navigating', async () => {
  const {party,history,sockets:[s],timers}=rig();
  let closed=0;
  s.close=()=>{ closed++; };
  const returned=party.leave();
  assert.equal(s.sent.at(-1),'{"type":"leave"}');
  assert.equal(party.active,false);
  assert.deepEqual(history.filter(([k])=>k==='save').at(-1),['save',null]);
  assert.equal(closed,0);
  s.onclose();
  await returned;
  for(const fn of timers) fn();
  assert.equal(history.filter(([k])=>k==='retry').length,0);
});

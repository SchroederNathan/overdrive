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
  const history = [], sockets = [];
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
  });
  party.connect({type:'create'});
  const seat = s => {
    s.onopen();
    s.onmessage({data:JSON.stringify({type:'seat',slot:0,ticket:key,invite:'i'.repeat(32)})});
  };
  seat(sockets[0]);
  return {party,history,sockets,seat};
}
test('the simulation stays held until the first checkpoint and pauses when the friend leaves', () => {
  const { party, history, sockets:[s] } = rig();
  party.ready();
  assert.equal(s.sent.at(-1),'{"type":"ready"}');
  const room = playing => s.onmessage({data:JSON.stringify({type:'room',playing,ready:[true,playing],connected:[true,true]})});
  room(true);
  assert.ok(!history.some(([t,v])=>t==='clock' && v));
  const packet = Uint8Array.from([1,2,0,0,0,0]);
  s.onmessage({data:packet.buffer});
  assert.deepEqual(history.filter(([t])=>t==='clock'||t==='bytes').slice(-2),[['bytes',1],['clock',true]]);
  const before = s.sent.length;
  party.command('command',[3,1,0,0,0]);
  assert.equal(s.sent.length,before);
  party.command('command',[3,2,0,0,0]);
  assert.equal(s.sent.length,before+1);
  room(false);
  assert.equal(history.filter(([t])=>t==='clock').at(-1)[1],false);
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

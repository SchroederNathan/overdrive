import { test } from 'node:test';
import assert from 'node:assert/strict';
import { arrival, Party, lobbyView } from './party.mjs';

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
  const room = playing => s.onmessage({data:JSON.stringify({type:'room',playing,locked:true,ready:[true,playing],connected:[true,true]})});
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
  roster(s,2,{locked:true,playing:true,ready:[true,true]});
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
  roster(s,2,{locked:true,playing:true,ready:[true,true]});
  s.onmessage({data:binary([1,2])});
  party.pause();
  for (let i=0;i<8;i++) {
    s.onmessage({data:'{"type":"heartbeat"}'});
    timers.shift()?.();
  }
  assert.ok(party.admitted);
  party.ready();
  roster(s,2,{locked:true,playing:true,ready:[true,true]});
  s.onmessage({data:binary([1,2])});
  assert.ok(!party.live);
  s.onmessage({data:binary([1,3])});
  assert.ok(party.live);
  s.onmessage({data:binary([2,3,0,0,0,1,0,0,0,2],49)});
  s.onmessage({data:binary([2,3,0,0,0,2,0,0,0,2],48)});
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

function roster(socket, n, fields={}) {
  socket.onmessage({ data: JSON.stringify({ type:'room', connected:Array(n).fill(true),
    ready:Array(n).fill(false), playing:false, locked:false, ...fields }) });
}

test('only the host sees a fresh invite and the first run closes every unused slot', () => {
  for (const count of [2,3,4]) {
    const {party,sockets:[s]}=rig();
    for (let n=1;n<=count;n++) {
      const invite=n<4?String(n).repeat(32):undefined;
      roster(s, n, {invite});
      assert.equal(party.state.invite,invite);
      assert.equal(party.state.connected.length,n);
    }
    party.ready();
    roster(s,count,{ready:Array(count).fill(true),playing:true,locked:true});
    assert.ok(!party.state.invite);
    s.onmessage({data:binary([1,1])});
    assert.equal(party.live,true);
    const size=13+18*count;
    s.onmessage({data:binary([2,1,0,0,0,1,0,0,0,count],size)});
    assert.equal(party.live,true);
    s.onmessage({data:binary([2,1,0,0,0,2,0,0,0,count-1],size)});
    assert.equal(party.live,false);
  }
});

test('a resume cannot swap the character or the roster of an existing run', () => {
  for (const change of ['slot','count','unlock']) {
    const {party,sockets,history}=rig();
    party.ready();
    roster(sockets[0],4,{ready:Array(4).fill(true),playing:true,locked:true});
    sockets[0].onmessage({data:binary([1,1])});
    assert.equal(party.live,true);
    sockets[0].onclose();
    history.find(([t])=>t==='retry')[1]();
    const s=sockets[1];
    s.onopen();
    s.onmessage({data:JSON.stringify({type:'seat',slot:change==='slot'?2:0,ticket:key})});
    roster(s,change==='count'?3:4,{locked:change!=='unlock'});
    assert.equal(party.admitted,false);
    assert.equal(party.live,false);
  }
});

test('unassigned, disconnected and invalid rosters never start a clock', () => {
  for (const [n,fields] of [[0,{}],[5,{}],[1,{locked:true}],[2,{ready:[true]}],[2,{playing:true}],
      [3,{ready:[true,true,true],connected:[true,false,true],locked:true,playing:true}],
      [4,{invite:key}]]) {
    const {party,sockets:[s]}=rig();
    party.ready();
    roster(s,n,fields);
    assert.equal(party.admitted,false);
    assert.equal(party.live,false);
  }
});


test('the host can invite up to three friends or launch with the current ready group', () => {
  const state = {status:'room', slot:0, connected:[true], ready:[false], invite:key, locked:false};
  const solo = lobbyView(state,false);
  assert.equal(solo.canStart,false);
  assert.equal(solo.invite,key);
  assert.deepEqual(solo.cards.map(c=>c.status), ['HOST','OPEN','OPEN','OPEN']);
  for (let n=2;n<=4;n++) {
    state.connected.push(true);
    state.ready.push(false);
    state.invite = n===4 ? undefined : String(n).repeat(32);
    assert.equal(lobbyView(state,false).canStart,false);
    state.ready[n-1] = true;
    const view = lobbyView(state,false);
    assert.equal(view.canStart,true);
    assert.equal(view.action,'Start with '+n);
    assert.equal(view.invite,state.invite);
    assert.equal(lobbyView(state,true).invite,undefined);
    assert.equal(lobbyView(state,true).canStart,false);
  }
});

test('a pending invitation never claims a courier and only the admitted slot shows YOU', () => {
  const join = lobbyView({status:'invite',connected:[],ready:[]},false);
  assert.ok(join.cards.every(c=>!c.you));
  assert.equal(join.action,'Join squad');
  assert.equal(join.canStart,true);
  for (let i=1;i<=3;i++) {
    const state = {status:'room',slot:i,connected:Array(i+1).fill(true),ready:Array(i+1).fill(false)};
    const guest = lobbyView(state,false);
    assert.deepEqual(guest.cards.filter(c=>c.you).map(c=>c.name),[['Sol','Tide','Gale','Ember'][i]]);
    assert.equal(guest.invite,undefined);
    assert.equal(guest.action,'Ready up');
    assert.equal(guest.canStart,true);
    state.locked=true;
    state.connected[0]=false;
    const paused = lobbyView(state,false);
    assert.equal(paused.cards[0].status,'AWAY');
    assert.ok(paused.cards.slice(i+1).every(c=>c.status==='CLOSED'));
    assert.equal(paused.canStart,false);
    state.connected[0]=true;
    assert.equal(lobbyView(state,false).action,'Resume');
    assert.equal(lobbyView(state,false).canStart,true);
  }
});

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

test('an interrupted renderer retires the socket while reload can still reclaim the seat', () => {
  const { party, history, sockets:[socket], timers } = rig();
  const before = history.slice();
  let closed = 0;
  socket.close = () => { closed++; socket.onclose(); };
  party.detach();
  for (const timer of timers) timer();
  socket.onmessage({data:'{"type":"ended","reason":"left"}'});
  assert.equal(party.active, false);
  assert.equal(closed, 1);
  assert.deepEqual(history, before);
  assert.equal(party.ticket, key);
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

test('Crosswind lobby colours follow the viewer across reassignment and mode changes', () => {
  const state = {status:'invite', connected:[], ready:[], mode:'teams'};
  const sides = () => lobbyView(state,false).cards.map(c=>c.ally);
  assert.deepEqual(sides(),Array(8).fill(undefined));
  Object.assign(state,{status:'room',slot:0,connected:Array(8).fill(true),ready:Array(8).fill(false)});
  assert.deepEqual(sides(),[true,false,true,false,true,false,true,false]);
  state.slot = 7;
  assert.deepEqual(sides(),[false,true,false,true,false,true,false,true]);
  state.mode = 'free';
  assert.deepEqual(sides(),[false,false,false,false,false,false,false,true]);
});

function arenaRig(mode='teams',slot=7,hello={type:'join',mode,invite:key}) {
  const events=[], sent=[];
  const socket={readyState:1,bufferedAmount:0,send:m=>sent.push(m),close:()=>{}};
  const party=new Party({
    open:()=>socket,timeout:()=>{},later:fn=>events.push(['retry',fn]),save:()=>{},update:()=>{},
    deliver:(bytes,topic)=>events.push([topic,bytes[0]]),clock:value=>events.push(['clock',value]),
  });
  party.connect(hello);
  socket.onopen();
  const post=data=>socket.onmessage({data: data instanceof ArrayBuffer?data:JSON.stringify(data)});
  post({type:'seat',mode,slot,ticket:key});
  const room=(props={})=>post({type:'room',mode,slot,connected:Array(8).fill(true),ready:Array(8).fill(true),
    playing:true,locked:true,complete:false,...props});
  return {party,events,sent,room,post};
}

const listing = {id:'0123456789ABCDEF',name:'Sea Glass'};
const waiting = {playing:false,locked:false,listing,connected:[true,true,false],ready:[false,false,false],vacant:[false,false,true]};
test('public guests use a listing ID, see open seats and keep their identity on reconnect',()=>{
  const {party,room,post,sent,events}=arenaRig('free',1,{type:'enter',mode:'free',id:listing.id});
  assert.deepEqual(JSON.parse(sent[0]),{type:'enter',id:listing.id});
  room(waiting);
  assert.deepEqual(party.state.listing,listing);
  assert.equal(lobbyView(party.state,false).cards[2].status,'OPEN');
  assert.equal(lobbyView(party.state,false).invite,undefined);
  party.socket.onclose();
  events.find(([t])=>t==='retry')[1]();
  party.socket.onopen();
  assert.deepEqual(JSON.parse(sent.at(-1)),{type:'resume',ticket:key});
  post({type:'seat',mode:'free',slot:1,ticket:key});
  room({...waiting,vacant:[false,false,false]});
  assert.equal(lobbyView(party.state,false).cards[2].status,'AWAY');
  assert.deepEqual(party.state.listing,listing);
});

test('public lobby status and failed joins offer the server browser without private invite copy',()=>{
  const hello={type:'host',mode:'teams',name:listing.name};
  const {party,room,post,sent}=arenaRig('teams',0,hello);
  assert.deepEqual(JSON.parse(sent[0]),hello);
  room({...waiting,connected:[true],ready:[false],vacant:[false]});
  assert.match(lobbyView(party.state,false).message,/server browser/i);
  post({type:'error',reason:'unavailable'});
  assert.match(lobbyView(party.state,false).message,/server browser/i);
});

test('a room cannot change visibility, listing identity or mark a connected guest vacant',()=>{
  for (const fields of [{listing:undefined},{listing:{...listing,id:'ABCD123456789000'}},
    {listing:{...listing,name:'Other'}},{vacant:[true,false,true]},{vacant:[false,false]},{invite:key}]) {
    const {party,room} = arenaRig('teams',0,{type:'host',mode:'teams',name:listing.name});
    room(waiting);
    assert(party.admitted);
    room({...waiting,...fields});
    assert(!party.admitted);
  }
  const {party,room}=arenaRig('teams',1);
  room(waiting);
  assert(!party.admitted);
});

test('an arena link identifies the mode before seating and only sends the invite to the host',()=>{
  let cleared;
  const invite=arrival(new URL('https://game.test/#free='+key), {replaceState:(_a,_b,path)=>{cleared=path;}}, 'old');
  assert.deepEqual(invite,{type:'join',mode:'free',invite:key});
  assert.equal(cleared,'/');
  const {party,sent}=arenaRig('free');
  assert.deepEqual(JSON.parse(sent[0]),{type:'join',invite:key});
  assert.equal(party.state.mode,'free');
  assert.equal(party.state.slot,7);
});

test('a competitive lobby can only start even teams and assigns the full roster',()=>{
  const state={status:'room',slot:0,mode:'teams',connected:[true,true,true],ready:[false,true,true],invite:key};
  const odd=lobbyView(state,false);
  assert.equal(odd.canStart,false);
  assert.equal(odd.cards.length,8);
  assert.equal(odd.invite,key);
  assert.equal(lobbyView({...state,mode:'free'},false).canStart,true);
  state.connected.push(true);state.ready.push(true);
  assert.equal(lobbyView(state,false).canStart,true);
  assert.equal(lobbyView(state,false).action,'Start 2v2');
  state.connected[1]=state.ready[1]=false;
  assert.equal(lobbyView(state,false).canStart,false);
  state.connected[2]=state.ready[2]=false;
  assert.equal(lobbyView(state,false).action,'Start 1v1');
});

test('arena packets run on their own channel while a teammate leaves and through a rematch',()=>{
  const {party,events,sent,room,post}=arenaRig();
  party.ready();room();
  post(binary([5,1,0,0,0,7],684));
  post(binary([6,1],703));
  const mask=Array(8).fill(true);mask[1]=false;
  room({connected:mask,ready:mask});
  assert.equal(party.live,true);
  party.pause();
  assert.equal(party.live,true,'opening the menu cannot stall other contestants');
  post(binary([6,1],703));
  room({playing:false,complete:true,ready:Array(8).fill(false)});
  assert.equal(party.state.complete,true);
  party.ready();
  assert.deepEqual(JSON.parse(sent.at(-1)),{type:'ready'});
  room();post(binary([5,2,0,0,0,7],684));post(binary([6,1],695));
  assert.deepEqual(events,[['arena',5],['clock',true],['arena',6],['arena',6],['arena',5]]);
});

test('the arena refuses an odd team match, an extra seat, wrong mode, or a replacement roster after lock',()=>{
  for(const change of [{connected:[true,true,true],ready:[true,true,true]}, {mode:'free'},
    {connected:Array(9).fill(true),ready:Array(9).fill(true)}, {slot:1}]){
    const {party,room}=arenaRig('teams',0);
    room();room(change);
    assert.equal(party.admitted,false);
  }
});

test('hiding a live arena drops buffered frames and returns with a fresh seat checkpoint',()=>{
  const {party,events,room,post,sent}=arenaRig();
  party.ready();room();post(binary([5,1,0,0,0,7],690));
  party.visibility(true);
  post(binary([6,1],694));
  assert.equal(party.live,false);
  assert.equal(events.filter(([id])=>id==='arena').length,1);
  party.visibility(false);
  party.socket.onopen();
  assert.deepEqual(JSON.parse(sent.at(-1)),{type:'resume',ticket:key});
  post({type:'seat',slot:7,ticket:key,mode:'teams'});
  room();
  post(binary([5,2,0,0,0,7],690));
  assert.equal(party.live,true);
  assert.equal(events.filter(([id])=>id==='arena').length,2);
});

test('only arena inputs carry a host snapshot receipt',()=>{
  const {party,sent,room,post}=arenaRig();
  party.ready(); room();
  post(binary([5,1,0,0,0,7],684));
  const n=sent.length;
  for(const length of [23,30,32,31]){
    party.command('command',new Uint8Array(binary([3,1],length)));
  }
  assert.equal(sent.length,n+1);
  assert.equal(sent.at(-1).length,31);
});

test('reconnecting across the finish never turns readiness into a rematch vote',()=>{
  const {party,room,post,sent}=arenaRig();
  party.ready();room();post(binary([5,1,0,0,0,7],690));
  party.visibility(true);
  party.visibility(false);
  party.socket.onopen();
  const resumed=sent.length;
  post({type:'seat',slot:7,ticket:key,mode:'teams'});
  room({playing:false,complete:true,ready:Array(8).fill(false)});
  assert.equal(sent.length,resumed);
  assert.equal(party.armed,false);
  party.ready();
  assert.deepEqual(JSON.parse(sent.at(-1)),{type:'ready'});
});

test('guests may move down only at arena lock, including across a lobby reconnect',()=>{
  for(const retry of [false,true]){
    const {party,events,room,post,sent}=arenaRig('teams',3);
    room({locked:false,playing:false,connected:[true,false,false,true],ready:[false,false,false,false]});
    party.ready();
    if(retry){
      party.socket.onclose();
      events.at(-1)[1]();
      party.socket.onopen();
      post({type:'seat',slot:1,ticket:key,mode:'teams'});
    }
    const previous=sent.length;
    room({slot:1,connected:[true,true],ready:[true,true]});
    post(binary([5,1,0,0,0,1],690));
    assert.equal(party.live,true);
    assert.equal(party.state.slot,1);
    assert.equal(sent.length,previous);
  }
  for(const [slot,next] of [[1,0],[0,1],[1,2]]){
    const {party,room}=arenaRig('teams',slot);
    room({slot:next});
    assert.equal(party.admitted,false);
  }
});

test('another ready vote crossing a guest click cannot undo that click',()=>{
  const {party,room,sent}=arenaRig('teams',1);
  const lobby={locked:false,playing:false,connected:[true,true,true,true]};
  room({...lobby,ready:[false,false,false,false]});
  party.ready();
  for(const own of [false,true]) {
    room({...lobby,ready:[false,own,true,false]});
    const view=lobbyView(party.state,party.armed);
    assert.match(view.message,/Waiting for the host/);
    assert.equal(view.canStart,false);
  }
  assert.equal(sent.filter(m=>JSON.parse(m).type==='ready').length,1);
  party.pause();
  room({...lobby,ready:[false,false,true,false]});
  assert.equal(party.armed,false);
  assert.equal(lobbyView(party.state,party.armed).canStart,true);
});

test('a recovered guest resends readiness only after confirming an open lobby',()=>{
  const {party,events,room,post,sent}=arenaRig();
  const lobby={locked:false,playing:false,ready:Array(8).fill(false)};
  room(lobby);
  party.ready();
  party.socket.onclose();
  events.at(-1)[1]();
  party.socket.onopen();
  const before=sent.length;
  post({type:'seat',slot:7,ticket:key,mode:'teams'});
  assert.equal(sent.length,before);
  room(lobby);
  assert.equal(sent.length,before+1);
  assert.deepEqual(JSON.parse(sent.at(-1)),{type:'ready'});
});

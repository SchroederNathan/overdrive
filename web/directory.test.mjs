import assert from 'node:assert/strict';
import { test } from 'node:test';
import { listings, search, watch } from './directory.mjs';
import { lobbyName } from './party.mjs';

const team = {id:'0000000000A3BC89',name:'Pier League',mode:'teams',players:3,open:4};
const free = {id:'019A000000AB3C98',name:"Rita's Pier",mode:'free',players:1,open:7};

test('search by public name, short code and game mode, busiest first',()=>{
  const rooms = listings([free, team]);
  assert.deepEqual(search(rooms,' pier ',''),[team,free]);
  assert.deepEqual(search(rooms,'#a3bc89',''),[team]);
  assert.deepEqual(search(rooms,'PIER','free'),[free]);
  assert.deepEqual(search(rooms,'','teams'),[team]);
  assert.deepEqual(search(rooms,'Pier','duo'),[]);
  assert.deepEqual(search(rooms,'TDM',''),[team]);
  assert.deepEqual(search(rooms,'free for all',''),[free]);
  assert.deepEqual(search(rooms,'market',''),[]);
});

test('only public identities and possible seat counts reach the browser',()=>{
  assert(lobbyName("Rita's Pier_2-A"));
  for(const name of ['',' ',' A','A\n','-','Unusually long lobby name number two','<b>','room\n2']) assert(!lobbyName(name));
  for(const bad of [null,{},[team,team],Array(4097).fill(free),
    ...[{mode:'coop'},{open:0},{players:0},{open:6},{open:2.5},{name:'\n'},{id:'?'},
      {ticket:'private'},{invite:'private'}].map(extra=>[{...team,...extra}])]) {
    assert.throws(()=>listings(bad),/fix:/);
  }
});

test('the browser retires an old refresh and stops polling when closed', async()=>{
  const updates = [], requests = [];
  const browser = watch(rows=>updates.push(rows), (url,opts)=>new Promise(resolve=>requests.push({url,...opts,resolve})));
  browser.show(true);
  browser.show(true);
  assert.equal(requests.length,1);
  assert.equal(requests[0].url,'/lobbies');
  assert.equal(requests[0].cache,'no-store');
  browser.show(false);
  assert(requests[0].signal.aborted);
  browser.show(true);
  requests[1].resolve(Response.json([team]));
  requests[0].resolve(Response.json([free]));
  await new Promise(resolve=>setImmediate(resolve));
  assert.deepEqual(updates.at(-1),[team]);
  assert.equal(updates.filter(Array.isArray).length,1);
  browser.refresh();
  requests[2].resolve(new Response('offline',{status:503}));
  await new Promise(resolve=>setImmediate(resolve));
  assert.equal(updates.at(-1),null);
  browser.show(false);
  browser.refresh();
  assert.equal(requests.length,3);
});

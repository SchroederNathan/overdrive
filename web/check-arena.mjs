// Exercise the actual game server, browser controls, WebGPU and recovery.
// Invite links are transient. Mask the clipboard row in every capture.
import { strict as assert } from 'node:assert';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdirSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
import { chromium, chromiumSandboxArgs } from '../engine/tools/browser/launch.mjs';
import { delayedLink, gameSound, record, sampleFrames, sleep } from './duo-lab.mjs';

const mode = process.argv[2] ?? 'teams';
const n = Number(process.env.OVERSLOP_PLAYERS || 2);
const output = resolve(process.env.CAPTURE ?? 'target/crosswind/' + mode + n);
const film = process.env.OVERSLOP_RECORD === '1';
const touch = process.env.OVERSLOP_TOUCH === '1';
const delay = Number(process.env.OVERSLOP_DELAY || 0);
const practice = process.env.OVERSLOP_PRACTICE === '1';
const sample = Number(process.env.OVERSLOP_SAMPLE || 4200);
assert(['teams','free'].includes(mode) && Number.isInteger(n) && n >= 2 && n <= 8 && (mode==='free'||n%2===0),
  'fix: choose teams with an even roster or free with two to eight players');
assert(sample >= 3000 && sample <= 60000 && delay >= 0 && delay <= 180, 'fix: select a 3–60 second sample and a 0–180 ms delay');
const {executable,unavailable} = chromium({needs:['gpu']});
assert(!unavailable,String(unavailable)+'. fix: set CHROME to a recent Chromium');
const playwright = createRequire(new URL('../engine/package.json', import.meta.url))('playwright-core');
mkdirSync(output,{recursive:true});
const server = spawn(process.env.OVERSLOP_SERVER ?? 'server/target/release/overslop-server',[],{
  env:{...process.env,OVERSLOP_ADDR:'127.0.0.1:0',OVERSLOP_DIST:resolve('web/dist')},stdio:['ignore','pipe','inherit'],
});
const clients=[],browsers=[],errors=[],packets=new Map();
let origin;
const capture = (p,name) => p.screenshot({path:resolve(output,name+'.png'),mask:[p.locator('#inviteLink:visible')],maskColor:'#112337'});
const all = fn => Promise.all(clients.map(({p},i)=>fn(p,i)));
const wait = async (fn,why,ms=15000) => {
  const start=performance.now();
  while(!fn()){
    if(performance.now()-start>ms) throw Error(why+'; fix: check the captured state and the host log');
    await sleep(40);
  }
};
const quantile=(xs,p)=>+xs.sort((a,b)=>a-b)[Math.floor((xs.length-1)*p)].toFixed(2);
async function player(i) {
  const browser = await playwright.chromium.launch({executablePath:executable,chromiumSandbox:!chromiumSandboxArgs().length,
    args:['--enable-unsafe-webgpu','--autoplay-policy=no-user-gesture-required','--disable-backgrounding-occluded-windows']});
  browsers.push(browser);
  const mobile=touch && i===1;
  const viewport=mobile?{width:393,height:852}: n>4?{width:800,height:450}:{width:1280,height:720};
  const ctx=await browser.newContext({viewport,hasTouch:mobile,isMobile:mobile,reducedMotion:'reduce'});
  if(delay) await ctx.addInitScript(delayedLink,{slot:i,delay});
  if(film && !i) await ctx.addInitScript(gameSound);
  await ctx.addInitScript(()=>{
    window.WebSocket=class extends WebSocket{
      constructor(...args){super(...args); window.dropArena=()=>this.close();}
    };
  });
  const p=await ctx.newPage();
  p.setDefaultTimeout(30000);
  p.on('pageerror',e=>errors.push(e.message));
  p.on('console',m=>{if(m.type()==='error') errors.push(m.text());});
  const stats={slot:i,viewport,checkpoints:0,tick:0,snapshots:0,inputs:0,rx:0,tx:0,latencies:[],received:new Set()};
  p.on('websocket',ws=>{
    const pending=new Map();
    assert.equal(ws.url(),origin.replace('http://','ws://')+'/coop');
    ws.on('framesent',({payload:b})=>{
      if (typeof b==='string') return;
      assert.equal(b.length,31);
      assert.equal(b[0],3);
      stats.inputs++;
      stats.tx+=b.length;
      pending.set(b.readUInt32LE(5),performance.now());
    });
    ws.on('framereceived',({payload:b})=>{
      if(typeof b==='string') return;
      stats.rx+=b.length;
      if (b[0]===5) {
        stats.checkpoints++; pending.clear();
        assert.equal(b[5],i);
        assert.equal(b[10],n);
        return;
      }
      assert.equal(b[0],6);
      assert.equal(b[41],n);
      const tick=b.readUInt32LE(42);
      const ack=b.readUInt32LE(5+i*4);
      const now=performance.now();
      for(const [seq,at] of pending)if(seq<=ack){stats.latencies.push(now-at);pending.delete(seq);}
      if(packets.has(tick)) assert(b.subarray(5).equals(packets.get(tick)),'different state at tick '+tick);
      else packets.set(tick,b.subarray(5));
      stats.tick=tick;
      stats.snapshots++;
      stats.received.add(tick);
    });
  });
  clients[i]={p,stats};
}
async function load(p,url) {
  await p.goto(url);
  await p.waitForFunction(()=>!document.querySelector('#arena').disabled);
}
async function ready(p,i) {
  const start=p.locator('#ready');
  await start.waitFor({state:'visible'});
  if(touch && i===1) await start.tap();
  else await start.click();
  await p.waitForFunction(()=>document.querySelector('#menu').hidden);
}
async function playable(p) {
  await p.waitForFunction(()=>document.querySelector('#menu').hidden && document.querySelector('#standby').hidden &&
    document.querySelector('#touch').dataset.arena==='true');
}
async function pick(p) {
  await p.locator('#arena').click();
  await p.locator('#'+mode).click();
  assert.equal(await p.locator('#'+mode).getAttribute('aria-pressed'),'true');
}
async function routes(p,i) {
  if(touch && i===1) return;
  await p.keyboard.down('Shift');
  await p.keyboard.down('KeyW');
  await sleep(770);
  await p.keyboard.press('KeyQ');
  await sleep(350);
  await p.keyboard.press('Space');
  await p.keyboard.down('ArrowUp');
  await sleep(215);
  await p.keyboard.up('ArrowUp');
  await p.keyboard.down('KeyE');
  await sleep(510);
  await p.keyboard.up('KeyE');
  await p.keyboard.down('ArrowDown');
  await sleep(170);
  await p.keyboard.up('ArrowDown');
  await p.keyboard.down('KeyJ');
  await sleep(800);
  await p.keyboard.up('KeyJ');
  await p.keyboard.up('KeyW');
  await p.keyboard.up('Shift');
}
try{
  const [line]=await once(server.stdout,'data');
  origin=String(line).match(/http:\/\/127\.0\.0\.1:\d+/)?.[0];
  assert(origin,'fix: unset OVERSLOP_ORIGIN for the local test');
  await Promise.all(Array.from({length:n},(_,i)=>player(i)));
  const a=clients[0].p, b=clients[1].p;
  await load(a,origin);
  await capture(a,'title');
  await pick(a);
  await capture(a,'picker');
  if (practice) {
    await a.locator('#practice').click();
    await playable(a);
    await a.keyboard.down('KeyN');
    await sleep(5650);
    await capture(a,'practice');
    await a.keyboard.press('KeyP');
    await a.locator('#arenaHome').waitFor({state:'visible'});
    await a.locator('#arenaHome').click();
    await a.waitForFunction(()=>!document.querySelector('#arena').disabled && !document.querySelector('#arena').hidden);
    await pick(a);
  }
  await a.locator('#createArena').click();
  await a.locator('#inviteLink').waitFor({state:'visible'});
  await capture(a,'lobby');
  const used=new Set();
  for (let i=1;i<n;i++) {
    const p=clients[i].p;
    const link=await a.locator('#inviteLink').inputValue();
    assert(link.startsWith(origin+'/#'+mode+'=')&&!used.has(link),'invite did not rotate');
    used.add(link);
    await load(p,link);
    assert.equal(new URL(p.url()).hash,'');
    await p.locator('#ready').waitFor({state:'visible'});
    if(i===1)await capture(p,'invitation');
    await p.locator('#ready').click();
    await p.waitForFunction(j=>document.querySelector('#you'+j).hidden===false,i);
    assert.equal(await p.locator('#inviteLink').inputValue(),'');
    await a.waitForFunction(j=>document.querySelector('#state'+j).textContent==='IN LOBBY',i);
    if(i<n-1) await a.waitForFunction(previous=>document.querySelector('#inviteLink').value!==previous,link);
  }
  await capture(a,'seats');
  await all(async(p,i)=>{if(i) await ready(p,i);});
  await a.waitForFunction(()=>!document.querySelector('#ready').disabled);
  await capture(a,'ready');
  await ready(a,0);
  await all(playable);
  await capture(a,'start');
  await wait(()=>clients.every(c=>c.stats.tick>180),'countdown stalled');
  const stop=film?await Promise.all(clients.slice(0,2).map(({p},i)=>record(p,output,i))):[];
  const end=await all(sampleFrames);
  await Promise.all([sleep(sample),all(routes),sleep(1730).then(()=>capture(a,'flight'))]);
  const frames=await Promise.all(end.map(f=>f()));
  if(film) await Promise.all(stop.map(f=>f()));
  await capture(b,'guest');
  await a.keyboard.down('KeyM');
  await sleep(270);
  await capture(a,'standings');
  await a.keyboard.up('KeyM');
  await a.keyboard.press('KeyP');
  await a.locator('#lobby').waitFor({state:'visible'});
  const paused=clients[0].stats.tick;
  await wait(()=>clients[0].stats.tick>paused+30,'opening the host menu froze the clock');
  await ready(a,0);
  const last=clients.at(-1);
  await last.p.evaluate(()=>window.dropArena());
  await wait(()=>last.stats.checkpoints===2,'lost seat failed to rejoin');
  await wait(()=>last.stats.tick>paused+95,'recovered game stalled');
  await all(playable);
  await capture(a,'recovery');
  const common=Array.from(clients[0].stats.received).filter(t=>clients.every(c=>c.stats.received.has(t)));
  assert.ok(common.length>130);
  assert.deepEqual(errors,[]);
  const results=[];
  for(const {p,stats} of clients){
    const {latencies,received,...data}=stats;
    const times=delay?await p.evaluate(()=>window.duoLatency):latencies;
    assert.ok(times.length>150);
    assert.equal(stats.checkpoints,p===last.p?2:1);
    results.push({...data,frames:frames[data.slot],acks:times.length,medianMS:quantile(times,.5),p95MS:quantile(times,.95)});
  }
  const result={mode,count:n,oneWayDelayMS:delay?[delay,delay+30]:[0,0],commonSnapshots:common.length,clients:results};
  writeFileSync(resolve(output,'browser.json'),JSON.stringify(result,null,2)+'\n');
  console.log(JSON.stringify(result));
} catch(error) {
  console.error(errors.slice(0,8));
  for(const {p,stats} of clients.filter(Boolean)) {
    console.error(stats.slot,stats.checkpoints,stats.inputs,stats.snapshots,await p.locator('body').innerText({timeout:2000}).catch(()=>'').then(t=>t.slice(0,340)));
    await capture(p,'failure-'+stats.slot).catch(()=>{});
  }
  throw error;
} finally {
  await Promise.all(browsers.map(b=>b.close()));
  server.kill('SIGINT');
}

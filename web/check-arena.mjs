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
import { moved, scene } from './arena-image.mjs';

const mode = process.argv[2] ?? 'teams';
const n = Number(process.env.OVERSLOP_PLAYERS || 2);
const output = resolve(process.env.CAPTURE ?? 'target/crosswind/' + mode + n);
const film = process.env.OVERSLOP_RECORD === '1';
const direct = process.env.OVERSLOP_DIRECT === '1';
const touch = process.env.OVERSLOP_TOUCH === '1';
const delay = Number(process.env.OVERSLOP_DELAY || 0);
const practice = process.env.OVERSLOP_PRACTICE === '1';
const full = process.env.OVERSLOP_FULL === '1';
const listed = process.env.OVERSLOP_PUBLIC === '1';
assert(!listed || !full,'fix: use browser players for public server search');
const tls = process.argv[3] === '--loopback-tls';
if(tls) assert(!full && /^\d{1,5}$/.test(process.argv[4]) && /^[A-Za-z0-9+/]{43}=$/.test(process.argv[5]),
  'fix: run node server/check-https.mjs --arena teams or free without OVERSLOP_FULL');
const windows = full ? 2 : n;
assert(!full || n===8, 'fix: use OVERSLOP_PLAYERS=8 for a full match with six socket pilots');
const sample = Number(process.env.OVERSLOP_SAMPLE || 4200);
assert(['teams','free'].includes(mode) && Number.isInteger(n) && n >= 2 && n <= 8 && (mode==='free'||n%2===0),
  'fix: choose teams with an even roster or free with two to eight players');
assert(sample >= 3000 && sample <= 60000 && delay >= 0 && delay <= 180, 'fix: select a 3–60 second sample and a 0–180 ms delay');
const {executable,unavailable} = chromium({needs:['gpu']});
assert(!unavailable,String(unavailable)+'. fix: set CHROME to a recent Chromium');
const playwright = createRequire(new URL('../engine/package.json', import.meta.url))('playwright-core');
mkdirSync(output,{recursive:true});
const server = tls ? null : spawn(process.env.OVERSLOP_SERVER ?? 'server/target/release/overslop-server',[],{
  env:{...process.env,OVERSLOP_ADDR:'127.0.0.1:0',OVERSLOP_DIST:resolve('web/dist')},stdio:['ignore','pipe','inherit'],
});
const clients=[],browsers=[],errors=[],packets=new Map(),pilots=[];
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
    args:['--enable-unsafe-webgpu','--autoplay-policy=no-user-gesture-required','--disable-backgrounding-occluded-windows',
      ...(tls ? ['--ignore-certificate-errors-spki-list='+process.argv[5]] : [])]});
  browsers.push(browser);
  const mobile=touch && i===1;
  const viewport=mobile?{width:393,height:852}: windows>4?{width:800,height:450}:{width:1280,height:720};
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
  const stats={slot:i,viewport,checkpoints:0,round:0,tick:0,snapshots:0,inputs:0,rx:0,tx:0,latencies:[],received:new Set()};
  p.on('websocket',ws=>{
    const pending=new Map();
    assert.equal(ws.url(),origin.replace(/^http/,'ws')+'/coop');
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
        stats.tick=b.readUInt32LE(11);
        if(stats.tick===0)stats.round++;
        return;
      }
      assert.equal(b[0],6);
      assert.equal(b[41],n);
      const tick=b.readUInt32LE(42);
      const ack=b.readUInt32LE(5+i*4);
      const now=performance.now();
      for(const [seq,at] of pending)if(seq<=ack){stats.latencies.push(now-at);pending.delete(seq);}
      const key=stats.round+'-'+tick;
      if(packets.has(key)) assert(b.subarray(5).equals(packets.get(key)),'different state at tick '+tick);
      else packets.set(key,b.subarray(5));
      stats.tick=tick;
      stats.snapshots++;
      stats.received.add(key);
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
  if(!await p.locator('#arenaChoice').isVisible()) await p.locator('#arena').click();
  if(await p.locator('#hostTab').isVisible()) await p.locator('#hostTab').click();
  await p.locator('#'+mode).click();
  assert.equal(await p.locator('#'+mode).getAttribute('aria-pressed'),'true');
}
async function publicLobby(a) {
  const name = 'Harbor League';
  await a.locator('#lobbyName').fill(name);
  await a.locator('#hostPublic').click();
  await a.locator('#listedName').waitFor({state:'visible'});
  assert.match(await a.locator('#listedName').textContent(), /Harbor League/);
  assert.equal(await a.locator('#inviteLink').inputValue(),'');
  await capture(a,'lobby');
  for(let i=1;i<n;i++) {
    const p=clients[i].p;
    await load(p,origin+'/?arena');
    await p.locator('.matchRow').waitFor({state:'visible'});
    await p.locator('#serverSearch').pressSequentially('pier');
    assert.equal(await p.locator('#serverSearch').inputValue(),'pier');
    assert.equal(await p.locator('.matchRow').count(),0);
    await p.locator('#resetServers').click();
    await p.locator('#serverMode').selectOption(mode==='free'?'teams':'free');
    assert.equal(await p.locator('.matchRow').count(),0);
    await p.locator('#serverMode').selectOption(mode);
    await p.locator('#serverSearch').fill('harbor');
    const match = p.getByRole('button',{name:/Join Harbor League/});
    assert.match(await match.textContent(),new RegExp((8-i)+' open'));
    if(i===1) await capture(p,'search');
    await match.click();
    await p.waitForFunction(j=>document.querySelector('#you'+j).hidden===false,i);
    await a.waitForFunction(j=>document.querySelector('#state'+j).textContent==='IN LOBBY',i);
    assert.equal(await p.locator('#inviteLink').inputValue(),'');
  }
}
async function guide(p, name) {
  const modal=p.locator('#routeGuide');
  await modal.waitFor({state:'visible'});
  await p.waitForFunction(()=>document.querySelector('#chart img').naturalWidth===900);
  assert(await modal.evaluate(el=>el.scrollWidth<=el.clientWidth),'route map too wide');
  await capture(p,name);
  await p.locator('#bridge').click();
  assert.equal(await modal.getAttribute('data-lane'),'bridge');
  await p.locator('#closeMap').click();
  await modal.waitFor({state:'hidden'});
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
// A second pass through the plaza for recorded sessions. Both players use
// standard keyboard input. No in-game spectator or camera overrides.
async function crossing(p,i) {
  await routes(p,i);
  if(!film || i>1 || touch) return;
  const key=p.keyboard;
  const hold=async(code,ms)=>{
    await key.down(code);
    await sleep(ms);
    await key.up(code);
  };
  await key.down('Shift');
  await key.press('Space');
  await Promise.all([hold(i?'KeyA':'KeyD',780),hold('ArrowDown',140),hold('KeyJ',630)]);
  await key.down('KeyW');
  await key.press('KeyC');
  await sleep(350);
  await key.press('KeyQ');
  await hold(i?'ArrowRight':'ArrowLeft',630);
  await hold('ArrowUp',246);
  await key.press('Space');
  await hold('KeyE',674);
  await hold('ArrowDown',304);
  await Promise.all([hold('KeyJ',870),hold(i?'ArrowRight':'ArrowLeft',670)]);
  await key.press('KeyX');
  await sleep(340);
  await key.press('KeyQ');
  await hold('ArrowUp',380);
  await hold('KeyE',550);
  await hold('ArrowDown',280);
  await Promise.all([hold('KeyJ',1900),hold(i?'ArrowRight':'ArrowLeft',1150)]);
  await key.up('KeyW');
  await key.up('Shift');
  await hold('KeyM',1250);
}
function pilot(link,slot) {
  const proc=spawn(process.env.OVERSLOP_LOAD ?? 'server/target/release/examples/load',
    ['--join-arena',new URL(origin).port,String(slot)],{stdio:['pipe','pipe','inherit']});
  pilots.push(proc);
  proc.stdin.end(new URLSearchParams(new URL(link).hash.slice(1)).get(mode)+'\n');
  proc.once('error',()=>errors.push('cannot launch the load example'));
  proc.once('exit',()=>errors.push('lost pilot '+slot));
  let log='';
  proc.stdout.on('data',chunk=>{
    log+=chunk;
    if(log.includes('\n'))proc.summary=JSON.parse(log.trim());
  });
}
async function playOut(a,b) {
  const start=performance.now();
  let pass=0;
  while(!await a.locator('#results').isVisible()){
    assert.deepEqual(errors,[]);
    if(pass%8===0){
      console.error('Active match ticks',clients.map(({stats})=>stats.tick));
      await capture(a,'match-progress');
    }
    if(pilots[0].summary){
      console.error('Host result',pilots[0].summary);
      await a.locator('#results').waitFor({state:'visible',timeout:7000});
      break;
    }
    assert(performance.now()-start<505000,'fix: check the six-minute clock and overtime');
    await all(async(p,i)=>{
      const turn=(pass+i)%2?'ArrowLeft':'ArrowRight';
      await p.keyboard.down(turn);
      await sleep(190+75*(pass%5));
      await p.keyboard.up(turn);
      await routes(p,i);
    });
    pass++;
  }
  await b.locator('#results').waitFor({state:'visible'});
  await wait(()=>pilots.every(p=>p.summary),'missing final result');
  const summary=pilots[0].summary;
  for(const p of pilots)assert.deepEqual(p.summary,summary);
  for(const {stats} of clients)assert.equal(stats.tick,summary.tick);
  await a.waitForFunction(()=>document.querySelector('#rematch').textContent.endsWith('6/8'));
  await all(async p=>{
    await p.keyboard.press('Space');
    assert.equal(await p.locator('#results').isVisible(),true,'jump input voted for a rematch');
  });
  await capture(a,'result');
  await b.locator('#rematch').click();
  await a.waitForFunction(()=>document.querySelector('#rematch').textContent.endsWith('7/8'));
  await capture(a,'vote');
  await a.locator('#rematch').click();
  await wait(()=>clients.every(({stats:s})=>s.round===2 && s.tick>30 && s.tick<180),'no fresh countdown');
  await all(playable);
  await capture(a,'rematch');
  await wait(()=>clients.every(({stats:s})=>s.tick>210),'second match stalled');
  return summary;
}
try{
  if(tls) origin='https://127.0.0.1:'+process.argv[4];
  else {
    const [line]=await once(server.stdout,'data');
    origin=String(line).match(/http:\/\/127\.0\.0\.1:\d+/)?.[0];
  }
  assert(origin,'fix: unset OVERSLOP_ORIGIN for the local test');
  await Promise.all(Array.from({length:windows},(_,i)=>player(i)));
  const a=clients[0].p, b=clients[1].p;
  await load(a,direct?origin+'/?arena':origin);
  if(direct) assert(await a.locator('#arenaChoice').isVisible());
  await capture(a,'title');
  await pick(a);
  await capture(a,'picker');
  await a.locator('#arenaMap').click();
  await guide(a,'guide');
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
  if(listed) await publicLobby(a);
  else {
    await a.locator('#createArena').click();
    await a.locator('#inviteLink').waitFor({state:'visible'});
    await capture(a,'lobby');
  }
  const used=new Set();
  for (let i=1;!listed && i<n;i++) {
    const link=await a.locator('#inviteLink').inputValue();
    assert(link.startsWith(origin+'/#'+mode+'=')&&!used.has(link),'invite did not rotate');
    used.add(link);
    if(i>=windows){
      pilot(link,i);
      await a.waitForFunction(j=>document.querySelector('#state'+j).textContent==='READY',i);
      continue;
    }
    const p=clients[i].p;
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
  await b.locator('#lobbyMap:visible,#mapStrip:visible').click();
  await guide(b,'guest-map');
  await all(async(p,i)=>{if(i) await ready(p,i);});
  await a.waitForFunction(()=>!document.querySelector('#ready').disabled);
  await all(async(p,i)=>{
    if(!i) return;
    assert(await p.locator('#standby').isVisible());
    assert.match(await p.locator('#waitingFor').textContent(),/Waiting for the host to start/);
  });
  await capture(a,'ready');
  await ready(a,0);
  await all(playable);
  await capture(a,'start');
  await wait(()=>clients.every(c=>c.stats.tick>180),'countdown stalled');
  const startImage = await scene(a);
  await scene(b);
  const stop=film?await Promise.all(clients.slice(0,2).map(({p},i)=>record(p,output,i))):[];
  const end=await all(sampleFrames);
  await Promise.all([sleep(sample),all(crossing),sleep(1730).then(()=>capture(a,'flight'))]);
  const frames=await Promise.all(end.map(f=>f()));
  if(film) await Promise.all(stop.map(f=>f()));
  const changed = moved(startImage,await scene(a));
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
  await scene(last.p);
  await capture(a,'recovery');
  const finish=full ? await playOut(a,b) : undefined;
  const common=Array.from(clients[0].stats.received).filter(t=>clients.every(c=>c.stats.received.has(t)));
  assert.ok(common.length>130);
  assert.deepEqual(errors,[]);
  const results=[];
  for(const {p,stats} of clients){
    const {latencies,received,...data}=stats;
    const times=delay?await p.evaluate(()=>window.duoLatency):latencies;
    assert.ok(times.length>150);
    if(delay) assert.ok(quantile(times,.5)>=2*delay,'delay missing on a link. fix: install the queue in both directions');
    assert.equal(stats.checkpoints,(p===last.p?2:1)+Number(full));
    results.push({...data,frames:frames[data.slot],acks:times.length,medianMS:quantile(times,.5),p95MS:quantile(times,.95)});
  }
  const result={mode,count:n,tls,listed,sceneChangedPercent:changed,browsers:windows,pilots:pilots.length,finish,oneWayDelayMS:delay?[delay,delay+30]:[0,0],commonSnapshots:common.length,clients:results};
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
  for(const proc of pilots)proc.kill();
  await Promise.all(browsers.map(b=>b.close()));
  server?.kill('SIGINT');
}

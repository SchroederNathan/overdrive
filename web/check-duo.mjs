// Exercise two isolated copies of the generated page on a real authority.
import { strict as assert } from 'node:assert';
import { createRequire } from 'node:module';
import { once } from 'node:events';
import { mkdirSync, writeFileSync } from 'node:fs';
import { spawn } from 'node:child_process';
import { resolve } from 'node:path';
import { chromium, chromiumSandboxArgs } from '../engine/tools/browser/launch.mjs';

const output = resolve(process.env.CAPTURE ?? 'target/duo');
mkdirSync(output, {recursive:true});
const { executable, unavailable } = chromium({needs:['gpu']});
assert(!unavailable, String(unavailable) + '. fix: set CHROME to a current Chromium binary');
const playwright = createRequire(new URL('../engine/package.json', import.meta.url))('playwright-core');
const server = spawn(process.env.OVERSLOP_SERVER ?? 'server/target/release/overslop-server', [], {
  env:{ ...process.env, OVERSLOP_ADDR:'127.0.0.1:0', OVERSLOP_DIST:resolve(process.argv[2] ?? 'web/dist') },
  stdio:['ignore','pipe','inherit'],
});
const errors=[], players=[], browsers=[];
let url;
const sleep = ms => new Promise(resolve => setTimeout(resolve,ms));
const capture = (page,name) => page.screenshot({path:resolve(output, name+'.png'), mask:[page.locator('#inviteLink:visible')],maskColor:'#0b1521'});
async function player(slot) {
  const browser=await playwright.chromium.launch({executablePath:executable,chromiumSandbox:!chromiumSandboxArgs().length,
    args:['--enable-unsafe-webgpu','--autoplay-policy=no-user-gesture-required','--disable-backgrounding-occluded-windows']});
  browsers.push(browser);
  const context = await browser.newContext({viewport:{width:1280,height:720},reducedMotion:'reduce'});
  const p=await context.newPage();
  p.setDefaultTimeout(15000);
  p.on('pageerror',e=>errors.push(e.message));
  p.on('console',m=>{if(m.type()==='error') errors.push(m.text());});
  const stats={slot,snapshots:0,commands:0,frames:0,resyncs:0,acks:[],pending:new Map(),ticks:[],rx:0,tx:0};
  p.on('websocket',ws=>{
    ws.on('framesent',({payload:b})=>{
      if(typeof b==='string') return;
      stats.tx+=b.length;
      if(b[0]===3) {
        stats.commands++;
        stats.pending.set(b.readUInt32LE(5),performance.now());
      }
      if(b[0]===4) stats.resyncs++;
    });
    ws.on('framereceived',({payload:b})=>{
      if(typeof b==='string') return;
      stats.rx+=b.length;
      if(b[0]===1){ stats.snapshots++; stats.pending.clear(); assert.equal(b[5],slot); }
      if(b[0]===2){
        stats.frames++;
        stats.ticks.push(b.readUInt32LE(5));
        const ack=b.readUInt32LE(9+slot*18), now=performance.now();
        for (const [seq,at] of stats.pending) if(seq<=ack) {stats.acks.push(now-at);stats.pending.delete(seq);}
      }
    });
  });
  const client={p,stats};
  players.push(client);
  return client;
}
async function load(p,link) {
  await p.goto(link);
  await p.waitForFunction(()=>!document.querySelector('#play').disabled);
}
const lobbyReady = p=>p.waitForFunction(()=>document.querySelector('#ready:not(:disabled):not([hidden])') && document.querySelector('#inviteRow').hidden);
const inGame = p=>p.waitForFunction(()=>document.querySelector('#menu').hidden && document.querySelector('#standby').hidden);
async function start(p) {
  await p.locator('#ready').click();
  await p.waitForFunction(()=>document.pointerLockElement!==null);
}
try {
  const [line]=await once(server.stdout,'data');
  url=String(line).match(/http:\/\/127\.0\.0\.1:\d+/)?.[0];
  assert(url,'no listener address. fix: unset OVERSLOP_ORIGIN for the local test');
  const [{p:a,stats:sa},{p:b,stats:sb}]=await Promise.all([player(0),player(1)]);
  await load(a,url);
  await capture(a,'title');
  await a.locator('#duo').click();
  await a.locator('#inviteLink').waitFor({state:'visible'});
  const invite=await a.locator('#inviteLink').inputValue();
  assert.ok(invite.startsWith(url+'/#join='));
  await capture(a,'invite');
  await load(b,invite);
  assert.equal(new URL(b.url()).hash,'');
  await b.locator('#ready').click();
  await Promise.all([lobbyReady(a),lobbyReady(b)]);
  await capture(a,'together');
  await Promise.all([start(a),start(b)]);
  await Promise.all([inGame(a),inGame(b)]);
  await Promise.all([a.keyboard.down('ArrowRight'),b.keyboard.down('ArrowLeft')]);
  await sleep(1000);
  await Promise.all([a.keyboard.up('ArrowRight'),b.keyboard.up('ArrowLeft')]);
  await Promise.all([capture(a,'sol'),capture(b,'tide')]);
  await a.keyboard.press('b');
  await b.keyboard.down('w');
  await sleep(800);
  await b.keyboard.up('w');
  await capture(a,'build');
  await a.keyboard.press('b');
  await a.keyboard.press('p');
  await a.locator('#lobby').waitFor({state:'visible'});
  await b.locator('#standby').waitFor({state:'visible'});
  console.log('Both pages paused after',sa.frames,sb.frames,'host frames.');
  await start(a);
  await Promise.all([inGame(a),inGame(b)]);
  await sleep(700);
  await b.reload();
  await b.waitForFunction(()=>!document.querySelector('#play').disabled);
  await lobbyReady(b);
  await start(b);
  await Promise.all([inGame(a),inGame(b)]);
  await sleep(2300);
  await Promise.all([capture(a,'resumed-sol'),capture(b,'resumed-tide')]);
  const report=[sa,sb].map(({pending,ticks,acks,...row})=>{
    acks.sort((a,b)=>a-b);
    const quantile=q=>Math.round(acks[Math.floor(q*(acks.length-1))]*100)/100;
    return {...row,acks:acks.length,medianMS:quantile(.5),p95MS:quantile(.95),gaps:ticks.slice(1).filter((t,i)=>t!==ticks[i]+1).length};
  });
  console.log(JSON.stringify(report));
  writeFileSync(resolve(output,'clients.json'),JSON.stringify(report,null,2)+'\n');
  assert.equal(sa.resyncs+sb.resyncs,0);
  for(const r of report) {
    assert.ok(r.frames>120 && r.commands>80 && r.acks>80,'no steady exchange. fix: inspect command delivery');
    assert.equal(r.snapshots,3,'expected the initial checkpoint, a resume and a reconnect');
    assert.equal(r.gaps,0,'host ticks must stay contiguous');
  }
  assert.deepEqual(errors,[]);
  await a.keyboard.press('p');
  await a.locator('#leave').click();
  await b.locator('#lobby').waitFor({state:'visible'});
  console.log('Two WebGPU clients shared one room through Build, pause and a page reload.');
} catch(error) {
  console.error(errors.slice(0,12));
  for(const {p,stats:s} of players){
    console.error(s.slot,s.snapshots,s.commands,s.frames,await p.locator('body').innerText().catch(()=>'' ).then(t=>t.slice(0,440)));
    await capture(p,'failure-'+s.slot).catch(()=>{});
  }
  throw error;
} finally {
  await Promise.all(browsers.map(b=>b.close()));
  server.kill('SIGINT');
}

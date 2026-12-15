// Exercise two isolated copies of the generated page on a real authority.
import { strict as assert } from 'node:assert';
import { createRequire } from 'node:module';
import { once } from 'node:events';
import { mkdirSync, writeFileSync } from 'node:fs';
import { execFile, spawn } from 'node:child_process';
import { dirname, resolve } from 'node:path';
import { chromium, chromiumSandboxArgs } from '../engine/tools/browser/launch.mjs';
import { delayedLink, facing, gameSound, record, sampleFrames, sleep, turn, verifyLoad } from './duo-lab.mjs';

const output = resolve(process.env.CAPTURE ?? 'target/duo');
const film = process.env.OVERSLOP_RECORD === '1';
const touch = process.env.OVERSLOP_TOUCH === '1';
const drop = process.env.OVERSLOP_DROP === '1';
const delay = Number(process.env.OVERSLOP_DELAY ?? 0);
const sample = Number(process.env.OVERSLOP_SAMPLE ?? 0);
const rooms = Number(process.env.OVERSLOP_LOAD ?? 1);
const tls = process.argv[2] === '--loopback-tls';
if (tls) {
  assert.ok(rooms === 1 && /^\d{1,5}$/.test(process.argv[3]) && /^[A-Za-z0-9+/]{43}=$/.test(process.argv[4]),
    'fix: run node server/check-https.mjs --browsers without OVERSLOP_LOAD');
}
assert.ok(Number.isInteger(rooms) && rooms >= 1 && rooms <= 512 && (rooms === 1 || sample >= 1000),
  'fix: choose 1–512 total rooms and sample for at least one second under load');
assert.ok(!film || (!touch && !delay && !sample && !drop), 'fix: record a separate direct run');
assert.ok(delay >= 0 && delay <= 200 && sample >= 0 && sample <= 60000);
mkdirSync(output, {recursive:true});
const { executable, unavailable } = chromium({needs:['gpu']});
assert(!unavailable, String(unavailable) + '. fix: set CHROME to a current Chromium binary');
const playwright = createRequire(new URL('../engine/package.json', import.meta.url))('playwright-core');
const binary = process.env.OVERSLOP_SERVER ?? 'server/target/release/overslop-server';
const server = tls ? null : spawn(binary, [], {
  env:{ ...process.env, OVERSLOP_ADDR:'127.0.0.1:0', OVERSLOP_DIST:resolve(process.argv[2] ?? 'web/dist'),
    ...(rooms > 1 ? { OVERSLOP_ROOMS: String(rooms) } : {}) },
  stdio:['ignore','pipe','inherit'],
});
const errors=[], players=[], browsers=[];
let url, pilots, loadResult, interval;
const angles = [];
const marks = [];
const mark = label => marks.push([Date.now()/1000, label]);
function quantiles(values) {
  values.sort((a,b)=>a-b);
  const q = p => Math.round(values[Math.floor(p*(values.length-1))]*100)/100;
  return {acks:values.length,medianMS:q(.5),p95MS:q(.95)};
}
const capture = (page,name) => page.screenshot({path:resolve(output, name+'.png'), mask:[page.locator('#inviteLink:visible')],maskColor:'#0b1521'});
async function player(slot) {
  const browser=await playwright.chromium.launch({executablePath:executable,chromiumSandbox:!chromiumSandboxArgs().length,
    args:['--enable-unsafe-webgpu','--autoplay-policy=no-user-gesture-required','--disable-backgrounding-occluded-windows',
      ...(tls ? ['--ignore-certificate-errors-spki-list=' + process.argv[4]] : [])]});
  browsers.push(browser);
  const phone = touch && slot === 1;
  const context = await browser.newContext({viewport:phone ? {width:393,height:852} : {width:1280,height:720},
    hasTouch:phone, isMobile:phone, reducedMotion:'reduce'});
  if (delay) await context.addInitScript(delayedLink,{delay,slot});
  if (film && !slot) await context.addInitScript(gameSound);
  if (drop && slot === 1) await context.addInitScript(() => {
    window.WebSocket = class extends WebSocket {
      constructor(...args) {
        super(...args);
        window.dropDuo = () => this.close();
      }
    };
  });
  const p=await context.newPage();
  p.setDefaultTimeout(15000);
  p.on('pageerror',e=>errors.push(e.message));
  p.on('console',m=>{if(m.type()==='error') errors.push(m.text());});
  const stats={slot,snapshots:0,commands:0,frames:0,resyncs:0,acks:[],pending:new Map(),
    checkpoints:[],gaps:0,recovered:0,rx:0,tx:0};
  let tick=0;
  p.on('websocket',ws=>{
    assert.equal(ws.url(), url.replace(/^http/, 'ws') + '/coop', 'fix: use the game page origin for co-op');
    let fresh=true;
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
      if(b[0]===1){
        if(film && !stats.snapshots) angles[slot]=facing(b,slot);
        const checkpoint=b.readUInt32LE(6);
        // A reload can close the old socket just before the host freezes.
        // Record those ticks separately, and require identical checkpoints.
        if(fresh && stats.snapshots && checkpoint>=tick) stats.recovered+=checkpoint-tick;
        else if(checkpoint!==tick) stats.gaps++;
        fresh=false;
        tick=checkpoint;
        stats.checkpoints.push([b.readUInt32LE(1),tick,b.subarray(10,18).toString('hex')]);
        stats.snapshots++; stats.pending.clear(); assert.equal(b[5],slot);
      }
      if(b[0]===2){
        stats.frames++;
        if(b.readUInt32LE(5)!==tick+1) stats.gaps++;
        tick=b.readUInt32LE(5);
        const ack=b.readUInt32LE(9+slot*18), now=performance.now();
        for (const [seq,at] of stats.pending) if(seq<=ack) {stats.acks.push(now-at);stats.pending.delete(seq);}
      }
    });
  });
  const client={p,stats};
  // The guest browser can finish launching first. Its touch context must
  // still belong to the second seat when starting and resuming play.
  players[slot] = client;
  return client;
}
async function load(p,link) {
  await p.goto(link);
  await p.waitForFunction(()=>!document.querySelector('#play').disabled);
}
const lobbyReady = p=>p.waitForFunction(()=>document.querySelector('#ready:not(:disabled):not([hidden])') && document.querySelector('#inviteRow').hidden);
const inGame = p=>p.waitForFunction(()=>document.querySelector('#menu').hidden && document.querySelector('#standby').hidden);
async function start(p) {
  if (touch && p===players[1].p) {
    await p.locator('#ready').tap();
    await p.locator('#touch').waitFor({state:'visible'});
    return;
  }
  await p.locator('#ready').click();
  await p.waitForFunction(()=>document.pointerLockElement!==null);
}
try {
  if (server) {
    const [line]=await once(server.stdout,'data');
    url=String(line).match(/http:\/\/127\.0\.0\.1:\d+/)?.[0];
  } else {
    url='https://127.0.0.1:' + process.argv[3];
  }
  assert(url,'no listener address. fix: unset OVERSLOP_ORIGIN for the local test');
  if (rooms > 1) {
    const ticks = 60 * (Math.ceil(sample / 1000) + 18);
    const args = [new URL(url).port, String(rooms - 1), '120', String(ticks)];
    loadResult = new Promise(done => {
      pilots = execFile(resolve(dirname(binary),'examples/load'), args, {timeout:sample + 60000},
        (error, stdout) => done({error, stdout}));
    });
  }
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
  if (touch) {
    await capture(b,'portrait');
    await b.locator('#ready').tap();
  } else await b.locator('#ready').click();
  await Promise.all([lobbyReady(a),lobbyReady(b)]);
  await capture(a,'together');
  if (touch) {
    await b.setViewportSize({width:844,height:390});
    await capture(b,'landscape');
  }
  const stop = film ? await Promise.all([record(a,output,0),record(b,output,1)]) : [];
  if(film) { mark('PRIVATE LOBBY'); await sleep(1550); }
  await Promise.all([start(a),start(b)]);
  await Promise.all([inGame(a),inGame(b)]);
  if (film) {
    mark('MEET IN THE BASIN');
    await Promise.all([turn(a,angles[0]),turn(b,angles[1])]);
    await sleep(1000);
  } else if (touch) {
    await b.locator('#survey').tap();
    await b.waitForFunction(()=>document.querySelector('#survey').textContent==='Close');
    await capture(b,'touch-map');
    await b.locator('#survey').tap();
    await b.locator('[data-key=Space]').tap();
    await sleep(500);
  } else {
    await Promise.all([a.keyboard.down('ArrowRight'),b.keyboard.down('ArrowLeft')]);
    await sleep(1000);
    await Promise.all([a.keyboard.up('ArrowRight'),b.keyboard.up('ArrowLeft')]);
  }
  await Promise.all([capture(a,'sol'),capture(b,'tide')]);
  if (sample) {
    const began = Date.now();
    const offsets = [sa.acks.length,sb.acks.length];
    const end = await Promise.all([sampleFrames(a),sampleFrames(b)]);
    await Promise.all([a.keyboard.down('j'),b.keyboard.down('j')]);
    await sleep(sample);
    await Promise.all([a.keyboard.up('j'),b.keyboard.up('j')]);
    [sa.renderer,sb.renderer] = await Promise.all(end.map(done => done()));
    interval = [began, Date.now()];
    for (const s of [sa,sb]) s.sampleAck = quantiles(s.acks.slice(offsets[s.slot]));
  }
  if (film) {
    await b.keyboard.press('Space');
    await sleep(950);
    await a.keyboard.press('t');
    await sleep(1000);
    mark('SOL OPENS BUILD   /   TIDE KEEPS MOVING');
  }
  await a.keyboard.press('b');
  const move = film ? 's' : 'w';
  await b.keyboard.down(move);
  await sleep(800);
  await b.keyboard.up(move);
  await capture(a,'build');
  if (film) { await a.keyboard.press('1'); await sleep(750); }
  await a.keyboard.press('b');
  if (film) { await sleep(1000); mark('PAUSE   /   BOTH CLOCKS HELD'); }
  await a.keyboard.press('p');
  await a.locator('#lobby').waitFor({state:'visible'});
  await b.locator('#standby').waitFor({state:'visible'});
  if(touch) {
    await b.locator('#waitPause').tap();
    await lobbyReady(b);
    await b.locator('#lobby').waitFor({state:'visible'});
    await start(b);
  }
  console.log('Both pages paused after',sa.frames,sb.frames,'host frames.');
  if (delay) for (const {p,stats} of players) {
    stats.delayed = {oneWayMS:[delay,delay+30], ...quantiles(await p.evaluate(()=>window.duoLatency))};
    assert.ok(stats.delayed.acks > 30 && stats.delayed.medianMS >= delay*2, 'delay was not applied');
  }
  if(film) { await sleep(1600); mark('RESUME TOGETHER'); }
  await start(a);
  await Promise.all([inGame(a),inGame(b)]);
  await sleep(film?1450:700);
  if (drop) {
    const checkpoint = sb.snapshots;
    const waiting = a.locator('#standby').waitFor({state:'visible'});
    await b.evaluate(() => window.dropDuo());
    await waiting;
    await Promise.all([inGame(a),inGame(b)]);
    assert.equal(sb.snapshots, checkpoint + 1, 'guest should reconnect without reloading');
    assert.deepEqual(sa.checkpoints, sb.checkpoints);
    await capture(b, 'auto-return');
  }
  if(film) mark('TIDE RELOADS   /   SOL WAITS');
  await b.reload();
  await b.waitForFunction(()=>!document.querySelector('#play').disabled);
  await lobbyReady(b);
  if(film) { await sleep(900); mark('TIDE REJOINS THE SAME RUN'); }
  await start(b);
  await Promise.all([inGame(a),inGame(b)]);
  await sleep(2300);
  await Promise.all([capture(a,'resumed-sol'),capture(b,'resumed-tide')]);
  if(film) {
    await Promise.all(stop.map(f=>f()));
    mark('END');
    writeFileSync(resolve(output,'film','marks.json'),JSON.stringify(marks));
  }
  const report=[sa,sb].map(({pending,acks,...row})=>({...row, ...quantiles(acks)}));
  console.log(JSON.stringify(report));
  writeFileSync(resolve(output,'clients.json'),JSON.stringify(report,null,2)+'\n');
  assert.equal(sa.resyncs+sb.resyncs,0);
  assert.deepEqual(sa.checkpoints,sb.checkpoints,'both seats must resume on the same tick and digest');
  assert.equal(sa.recovered,0,'the host stayed connected through the page reload');
  for(const r of report) {
    assert.ok(r.frames>120 && r.commands>80 && r.acks>80,'no steady exchange. fix: inspect command delivery');
    assert.equal(r.snapshots,drop ? 4 : 3,'expected one checkpoint per start, resume or reconnect');
    assert.equal(r.gaps,0,'host ticks must stay contiguous');
  }
  assert.deepEqual(errors,[]);
  await a.keyboard.press('p');
  await a.locator('#leave').click();
  await b.locator('#lobby').waitFor({state:'visible'});
  console.log('Two WebGPU clients shared one room through Build, pause and a page reload.');
  if (loadResult) {
    const {error, stdout} = await loadResult;
    if (error) throw error;
    const row = verifyLoad(JSON.parse(stdout), rooms, interval, sample);
    writeFileSync(resolve(output,'background.json'),JSON.stringify(row,null,2)+'\n');
    console.log(rooms,'simultaneous rooms for the full browser sample.');
  }
} catch(error) {
  console.error(errors.slice(0,12));
  for(const {p,stats:s} of players.filter(Boolean)){
    console.error(s.slot,s.snapshots,s.commands,s.frames,await p.locator('body').innerText().catch(()=>'' ).then(t=>t.slice(0,440)));
    await capture(p,'failure-'+s.slot).catch(()=>{});
  }
  throw error;
} finally {
  if (pilots?.exitCode === null && !pilots.signalCode) pilots.kill();
  await Promise.all(browsers.map(b=>b.close()));
  server?.kill('SIGINT');
}

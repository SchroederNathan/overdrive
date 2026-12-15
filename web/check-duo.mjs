// Exercise two to four isolated copies of the generated page on a real authority.
import { strict as assert } from 'node:assert';
import { createRequire } from 'node:module';
import { once } from 'node:events';
import { mkdirSync, writeFileSync } from 'node:fs';
import { execFile, spawn } from 'node:child_process';
import { dirname, resolve } from 'node:path';
import { chromium, chromiumSandboxArgs } from '../engine/tools/browser/launch.mjs';
import { compareBroadcasts, delayedLink, facing, gameSound, offlineOverlap, record, sampleFrames, sleep, turn, verifyLoad } from './duo-lab.mjs';

const output = resolve(process.env.CAPTURE ?? 'target/squad');
const count = Number(process.env.OVERSLOP_PLAYERS ?? 4);
assert.ok([2,3,4].includes(count),'fix: set OVERSLOP_PLAYERS to 2, 3 or 4');
const couriers = ['sol','tide','gale','ember'].slice(0,count);
const film = process.env.OVERSLOP_RECORD === '1';
const touch = process.env.OVERSLOP_TOUCH === '1';
const dropAll = process.env.OVERSLOP_DROP === 'all';
const drop = dropAll || process.env.OVERSLOP_DROP === '1';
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
  assert.ok(values.length, 'no acknowledgments. fix: check the connection and the roster');
  return {acks:values.length,medianMS:q(.5),p95MS:q(.95),p99MS:q(.99)};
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
  if (dropAll || (drop && slot === count-1)) await context.addInitScript(() => {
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
  const track=[], sockets=[];
  p.on('websocket',ws=>{
    assert.equal(ws.url(), url.replace(/^http/, 'ws') + '/coop', 'fix: use the game page origin for co-op');
    const interval={opened:performance.now()};
    sockets.push(interval);
    ws.on('close',()=>{interval.closed=performance.now();});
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
      track.push(b);
      stats.rx+=b.length;
      if(b[0]===1){
        if(film && !stats.snapshots) angles[slot]=facing(b,slot,count);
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
        assert.equal(b.readUInt32LE(9),count);
        assert.equal(b.length,13+18*count+(tick%120===0?8:0));
        const ack=b.readUInt32LE(13+slot*18), now=performance.now();
        for (const [seq,at] of stats.pending) if(seq<=ack) {stats.acks.push(now-at);stats.pending.delete(seq);}
      }
    });
  });
  const client={p,stats,track,sockets};
  // Process launch order is independent of room admission order.
  players[slot] = client;
  return client;
}
async function load(p,link) {
  await p.goto(link);
  await p.waitForFunction(()=>!document.querySelector('#play').disabled);
}
const lobbyReady = p=>p.waitForFunction(()=>!!document.querySelector('#ready:not(:disabled):not([hidden])'));
async function assigned(p, slot) {
  await p.locator('#you'+slot).waitFor({state:'visible'});
  assert.deepEqual(await p.locator('.courier[data-you=true]').evaluateAll(cards=>cards.map(c=>c.id)),[couriers[slot]]);
  assert.equal(await p.locator('.courier button,.courier input,.courier select,.courier[tabindex]').count(),0);
  if(slot) assert.equal(await p.locator('#inviteLink').inputValue(),'');
}
const all = fn => Promise.all(players.map(({p,stats},i)=>fn(p,i,stats)));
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
    const ticks = 60 * (Math.ceil(sample / 1000) + 24);
    const args = [new URL(url).port, String(rooms - 1), '120', String(ticks), String(count)];
    loadResult = new Promise(done => {
      pilots = execFile(resolve(dirname(binary),'examples/load'), args, {timeout:sample + 60000},
        (error, stdout) => done({error, stdout}));
    });
  }
  await Promise.all(couriers.map((_,i) => player(i)));
  const [{p:a,stats:sa},{p:b}] = players;
  await load(a,url);
  await capture(a,'title');
  await a.locator('#duo').click();
  await a.locator('#inviteLink').waitFor({state:'visible'});
  await assigned(a,0);
  await capture(a,'invite');
  const spent = new Set();
  for (let i=1;i<count;i++) {
    const guest = players[i].p;
    const invite = await a.locator('#inviteLink').inputValue();
    assert.ok(invite.startsWith(url+'/#join=') && !spent.has(invite),'expected a new host-only invitation');
    spent.add(invite);
    await load(guest,invite);
    assert.equal(new URL(guest.url()).hash,'');
    assert.equal(await guest.locator('.courier[data-you=true]').count(),0);
    assert.equal(await guest.locator('#ready').textContent(),'Join squad');
    if (touch && i===1) {
      await capture(guest,'portrait');
      await guest.locator('#ready').tap();
    } else await guest.locator('#ready').click();
    await assigned(guest,i);
    await lobbyReady(guest);
    await a.waitForFunction(n=>document.querySelectorAll('.courier[data-waiting=false]').length===n,i+1);
    assert.equal(await a.locator('#ready').textContent(),'Start with '+(i+1));
    assert.equal(await a.locator('#ready').isDisabled(),true);
    const next = await a.locator('#inviteLink').inputValue();
    assert.ok(i===3 ? !next : next && !spent.has(next));
    if (touch && i===1) {
      await capture(guest,'assigned-portrait');
      await guest.setViewportSize({width:844,height:390});
    }
  }
  await all(p=>p.waitForFunction(n=>document.querySelectorAll('.courier[data-waiting=false]').length===n,count));
  await capture(a,'together');
  if (touch) await capture(b,'landscape');
  const stop = film && count===4 ? await all((p,i)=>record(p,output,i)) : [];
  if(stop.length) { mark('PRIVATE LOBBY'); await sleep(1550); }
  await Promise.all(players.slice(1).map(({p})=>start(p)));
  await lobbyReady(a);
  await capture(a,'ready');
  await start(a);
  await all(inGame);
  await all(async p=>assert.equal(await p.locator('#inviteLink').inputValue(),''));
  if (film) {
    if (!stop.length) stop.push(...await all((p,i)=>record(p,output,i)));
    mark('MEET IN THE BASIN');
    await all((p,i)=>turn(p,angles[i]));
    await sleep(1000);
  } else if (touch) {
    await b.locator('#survey').tap();
    await b.waitForFunction(()=>document.querySelector('#survey').textContent==='Close');
    await capture(b,'touch-map');
    await b.locator('#survey').tap();
    await b.locator('[data-key=Space]').tap();
    await sleep(500);
  } else {
    await all((p,i)=>p.keyboard.down(i%2?'ArrowLeft':'ArrowRight'));
    await sleep(1000);
    await all((p,i)=>p.keyboard.up(i%2?'ArrowLeft':'ArrowRight'));
  }
  await all((p,i)=>capture(p,couriers[i]));
  if (sample) {
    const began = Date.now();
    const offsets = players.map(({stats})=>stats.acks.length);
    const end = await all(sampleFrames);
    await all(p=>p.keyboard.down('j'));
    await sleep(sample);
    await all(p=>p.keyboard.up('j'));
    await all(async (_,i,s)=>{s.renderer = await end[i]();});
    interval = [began, Date.now()];
    for (const {stats:s} of players) s.sampleAck = quantiles(s.acks.slice(offsets[s.slot]));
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
  if (film) { await sleep(1000); mark('PAUSE   /   SQUAD ON HOLD'); }
  await a.keyboard.press('p');
  await a.locator('#lobby').waitFor({state:'visible'});
  await Promise.all(players.slice(1).map(({p})=>p.locator('#standby').waitFor({state:'visible'})));
  await a.waitForFunction(()=>document.querySelector('#ready').textContent==='Resume');
  await assigned(a,0);
  await capture(a,'paused');
  if(touch) {
    await b.locator('#waitPause').tap();
    await lobbyReady(b);
    await b.locator('#lobby').waitFor({state:'visible'});
    await start(b);
  }
  console.log('Squad paused after',players.map(({stats:s})=>s.frames),'host frames.');
  if (delay) for (const {p,stats} of players) {
    stats.delayed = {oneWayMS:[delay,delay+30], ...quantiles(await p.evaluate(()=>window.duoLatency))};
    assert.ok(stats.delayed.acks > 30 && stats.delayed.medianMS >= delay*2, 'delay was not applied');
  }
  if(film) { await sleep(1600); mark('RESUME TOGETHER'); }
  await start(a);
  await all(inGame);
  await sleep(film?1450:700);
  if (drop) {
    const dropped = dropAll ? players : players.slice(-1);
    const checkpoint = sa.snapshots;
    const waiting = a.locator('#standby').waitFor({state:'visible'});
    await Promise.all(dropped.map(({p})=>p.evaluate(() => window.dropDuo())));
    await waiting;
    await all(inGame);
    for(const {stats} of players) {
      assert.equal(stats.snapshots, checkpoint + 1, 'squad should reconnect without reloading');
      assert.deepEqual(sa.checkpoints, stats.checkpoints);
    }
    await capture(dropped.at(-1).p, 'auto-return');
  }
  if(film) mark('TIDE RELOADS   /   SQUAD WAITS');
  await b.reload();
  await b.waitForFunction(()=>!document.querySelector('#play').disabled);
  await lobbyReady(b);
  await assigned(b,1);
  assert.equal(await b.locator('#ready').textContent(), 'Resume');
  await capture(b,'rejoin');
  if(film) { await sleep(900); mark('TIDE REJOINS THE SAME RUN'); }
  await start(b);
  await all(inGame);
  await sleep(2300);
  await all((p,i)=>capture(p,'resumed-'+couriers[i]));
  if(film) {
    await Promise.all(stop.map(f=>f()));
    mark('END');
    writeFileSync(resolve(output,'film','marks.json'),JSON.stringify(marks));
  }
  const report=players.map(({stats:{pending,acks,...row}},i)=>({...row,courier:couriers[i],...quantiles(acks)}));
  console.log(JSON.stringify(report));
  writeFileSync(resolve(output,'clients.json'),JSON.stringify(report,null,2)+'\n');
  for (const {stats:s} of players) {
    assert.equal(s.resyncs,0);
    assert.deepEqual(sa.checkpoints,s.checkpoints,'each player must resume on the same tick and digest');
  }
  if (!dropAll) assert.equal(sa.recovered,0,'the host stayed connected through the page reload');
  const proof=compareBroadcasts(players.map(({track}) => track));
  if(dropAll) proof.allOfflineMS=offlineOverlap(players.map(({sockets}) => sockets));
  assert.ok(proof.sharedFrames > 120, 'too few shared frames. fix: check browser connectivity');
  writeFileSync(resolve(output,'broadcasts.json'), JSON.stringify(proof,null,2)+'\n');
  for(const r of report) {
    assert.ok(r.frames>120 && r.commands>80 && r.acks>80,'no steady exchange. fix: inspect command delivery');
    assert.equal(r.snapshots,drop ? 4 : 3,'expected one checkpoint per start, resume or reconnect');
    assert.equal(r.gaps,0,'host ticks must stay contiguous');
  }
  assert.deepEqual(errors,[]);
  await a.keyboard.press('p');
  await a.locator('#leave').click();
  for(const {p} of players.slice(1)) {
    await p.locator('#lobby').waitFor({state:'visible'});
    await p.waitForFunction(()=>document.querySelector('#matchText').textContent.includes('run ended'));
  }
  console.log(count,'WebGPU clients shared one room through Build, pause and a page reload.');
  if (loadResult) {
    const {error, stdout} = await loadResult;
    if (error) throw error;
    const row = verifyLoad(JSON.parse(stdout), rooms, count, interval, sample);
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

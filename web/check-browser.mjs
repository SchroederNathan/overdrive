// Verify a public search and a private invitation in opposite directions
// between WebKit and Chromium. Include the first composite after a reload.
import assert from 'node:assert/strict';
import { mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { launch, local } from './arena-browser.mjs';
import { scene, moved } from './arena-image.mjs';

const dir = resolve(process.env.CAPTURE ?? 'target/crosswind/browser');
mkdirSync(dir, {recursive:true});
const { origin, stop } = await local();
const browsers = {}, errors = [];
const capture = (p,name) => p.screenshot({path:resolve(dir,name+'.png'), scale:'css',
  mask:[p.locator('#inviteLink:visible')], maskColor:'#132b41'});
async function client(engine) {
  const page = await browsers[engine].newPage({viewport:{width:1280,height:800}, deviceScaleFactor:2});
  page.setDefaultTimeout(15000);
  page.on('pageerror', e => errors.push(e.message));
  return page;
}
async function playable(page) {
  await page.waitForFunction(() => document.querySelector('#menu').hidden &&
    document.querySelector('#standby').hidden && document.querySelector('#touch').dataset.arena === 'true');
}
async function turn(page, before) {
  await page.keyboard.down('ArrowRight');
  await sleep(550);
  await page.keyboard.up('ArrowRight');
  return moved(before,await scene(page));
}
// Keep the mixer pending through the first camera turn. Neither the host
// nor the guest should need a response from the browser to enter the map.
async function blockDevices(page, engine, audio) {
  let pending = false;
  await page.route('**/sound.mjs', async route => {
    pending = true;
    await audio;
    pending = false;
    await route.continue();
  });
  await page.addInitScript(engine => {
    window.mouseRequested = false;
    HTMLCanvasElement.prototype.requestPointerLock = () => {
      window.mouseRequested = true;
      if (engine === 'webkit') return Promise.reject(Error('denied'));
    };
    localStorage.setItem('overslop.preferences', JSON.stringify({adaptive:0,resolution:85}));
  }, engine);
  return async () => {
    assert(pending, 'sound request missing. fix: check the mixer import path');
    assert(await page.evaluate(() => window.mouseRequested), 'fix: request capture on a desktop click');
    assert(await page.locator('#aimHelp').isVisible(), 'fix: offer keyboard controls while capture is unavailable');
  };
}
async function match(listed, fallback) {
  const host = listed ? 'webkit' : 'chromium', guest = listed ? 'chromium' : 'webkit';
  const a = await client(host), b = await client(guest);
  const pair = [a,b], label = (listed ? 'public' : 'private') + (fallback ? '-fallback' : '');
  const audio = Promise.withResolvers();
  const navigation = {waitUntil:'domcontentloaded'};
  try {
    const checks = fallback ? await Promise.all(pair.map((p,i) => blockDevices(p,[host,guest][i],audio.promise))) : [];
    await a.goto(origin+'/?arena',navigation);
    if (listed) {
      await a.locator('#lobbyName').fill('Wind & Water');
      await a.locator('#hostPublic').click();
      assert(await a.locator('#nameError').isVisible());
      await a.locator('#lobbyName').fill('Pier Club');
      await a.locator('#lobbyName').press('Enter');
      await a.locator('#listedName').waitFor({state:'visible'});
      await b.goto(origin+'/?arena',navigation);
      const name = await a.locator('#listedName').textContent();
      const code = name.match(/#[A-F0-9]{6}$/)[0];
      await b.locator('#serverSearch').fill(code.toLowerCase());
      await b.getByRole('button',{name:/Join Pier Club/}).click();
    } else {
      await a.locator('#free').click();
      await a.locator('#createArena').click();
      await a.locator('#inviteLink').waitFor({state:'visible'});
      await b.goto(await a.locator('#inviteLink').inputValue(),navigation);
      await b.locator('#ready').click();
      assert.equal(new URL(b.url()).hash,'');
    }
    await b.locator('#you1').waitFor({state:'attached'});
    await b.waitForFunction(()=>!document.querySelector('#you1').hidden);
    for (const [slot,p] of pair.entries()) {
      const colors = await p.locator('#duoCards .courier').evaluateAll(cards =>
        cards.map(el=>getComputedStyle(el).getPropertyValue('--team').trim()));
      assert.deepEqual(colors,Array.from({length:8},(_,i)=>
        (listed ? i % 2 === slot : i === slot) ? '#43f4ef' : '#ff4056'),
        'fix: match the lobby colours to the local player and mode');
    }
    await b.locator('#ready').click();
    await a.waitForFunction(()=>!document.querySelector('#ready').disabled);
    await capture(a,label+'-ready');
    const start = performance.now();
    await a.locator('#ready').click();
    await Promise.all(pair.map(playable));
    const time = Math.round(performance.now()-start);
    assert.deepEqual(await (await fetch(origin+'/lobbies')).json(),[]);
    await sleep(700);
    await Promise.all(pair.map(async(p,i)=>scene(p,await capture(p,label+'-'+[host,guest][i]))));
    await sleep(2600);
    const changes = await Promise.all(pair.map(async p=>turn(p,await scene(p))));
    await Promise.all(checks.map(check=>check()));
    audio.resolve();
    await b.reload();
    await b.waitForFunction(()=>document.querySelector('#ready').textContent==='Return to match');
    await b.locator('#ready').click();
    await playable(b);
    await sleep(700);
    const after = await scene(b,await capture(b,label+'-rejoin'));
    const recovered = await turn(b,after);
    assert.deepEqual(errors,[]);
    console.log({label,host,guest,msToMap:time,changedPercent:changes,rejoinedPercent:recovered});
  } catch (e) {
    console.error(label,errors);
    for (const [i,p] of pair.entries()) {
      await capture(p,label+'-failed-'+i).catch(()=>{});
      console.error(await p.locator('body').innerText({timeout:1500}).catch(()=>''));
    }
    throw e;
  } finally {
    audio.resolve();
    await Promise.all(pair.map(p=>p.close()));
  }
}
try {
  for (const name of ['webkit','chromium']) browsers[name] = await launch(name);
  for (const fallback of [false,true]) {
    await match(true,fallback);
    await match(false,fallback);
  }
} finally {
  await Promise.all(Object.values(browsers).map(b=>b.close()));
  stop();
}

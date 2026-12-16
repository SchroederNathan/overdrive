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
async function match(listed) {
  const host = listed ? 'webkit' : 'chromium', guest = listed ? 'chromium' : 'webkit';
  const a = await client(host), b = await client(guest);
  const pair = [a,b], label = listed ? 'public' : 'private';
  try {
    await a.goto(origin+'/?arena');
    if (listed) {
      await a.locator('#lobbyName').fill('Wind & Water');
      await a.locator('#hostPublic').click();
      assert(await a.locator('#nameError').isVisible());
      await a.locator('#lobbyName').fill('Pier Club');
      await a.locator('#lobbyName').press('Enter');
      await a.locator('#listedName').waitFor({state:'visible'});
      await b.goto(origin+'/?arena');
      const name = await a.locator('#listedName').textContent();
      const code = name.match(/#[A-F0-9]{6}$/)[0];
      await b.locator('#serverSearch').fill(code.toLowerCase());
      await b.getByRole('button',{name:/Join Pier Club/}).click();
    } else {
      await a.locator('#free').click();
      await a.locator('#createArena').click();
      await a.locator('#inviteLink').waitFor({state:'visible'});
      await b.goto(await a.locator('#inviteLink').inputValue());
      await b.locator('#ready').click();
      assert.equal(new URL(b.url()).hash,'');
    }
    await b.locator('#you1').waitFor({state:'attached'});
    await b.waitForFunction(()=>!document.querySelector('#you1').hidden);
    await b.locator('#ready').click();
    await a.waitForFunction(()=>!document.querySelector('#ready').disabled);
    await capture(a,label+'-ready');
    const start = performance.now();
    await a.locator('#ready').click();
    await Promise.all(pair.map(playable));
    const time = Math.round(performance.now()-start);
    assert.deepEqual(await (await fetch(origin+'/lobbies')).json(),[]);
    await sleep(700);
    const initial = await Promise.all(pair.map(async(p,i)=>scene(p,await capture(p,label+'-'+[host,guest][i]))));
    await sleep(2600);
    const changes = await Promise.all(pair.map((p,i)=>turn(p,initial[i])));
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
    await Promise.all(pair.map(p=>p.close()));
  }
}
try {
  for (const name of ['webkit','chromium']) browsers[name] = await launch(name);
  await match(true);
  await match(false);
} finally {
  await Promise.all(Object.values(browsers).map(b=>b.close()));
  stop();
}

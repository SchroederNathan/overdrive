// Run against a built page and a loopback server on a Mac. Exercise the
// browser's default GPU settings, including WebKit without pointer lock.
import assert from 'node:assert/strict';
import { mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { launch, local } from './arena-browser.mjs';
import { scene, moved } from './arena-image.mjs';

const dir = resolve(process.env.CAPTURE ?? 'target/crosswind/entry');
mkdirSync(dir, {recursive:true});
const engine = process.argv[2] ?? 'chromium';
const { origin, stop } = await local();
const cases = process.argv.length > 3 ? process.argv.slice(3) :
  ['desktop', 'denied', 'silent', 'audio', 'clock', 'stall', 'renderer', 'module'];
let browser;
try {
  browser = await launch(engine);
  for (const test of cases) {
    const page = await browser.newPage({viewport:{width:1280,height:800}, deviceScaleFactor:test === 'desktop' ? 2 : 1});
    page.setDefaultTimeout(15000);
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    const capture = name => page.screenshot({path:resolve(dir,engine+'-'+test+'-'+name+'.png'),
      mask:[page.locator('#inviteLink:visible')], scale:'css'});
    try {
      await page.addInitScript(test => {
        const element = HTMLCanvasElement.prototype;
        if (test === 'denied') element.requestPointerLock = () => Promise.reject(Error('denied'));
        if (test === 'silent') element.requestPointerLock = () => {};
        if (test === 'stall') {
          localStorage.setItem('overslop.preferences',JSON.stringify({adaptive:0,resolution:85}));
          if (sessionStorage.getItem('retry')) return;
        }
        if (test === 'clock' || test === 'stall' || test === 'renderer') {
          window.missed = 0;
          const post = Worker.prototype.postMessage;
          Worker.prototype.postMessage = function (packet, ...args) {
            if (packet.type === 'start') window.stopRenderer = () => this.dispatchEvent(new ErrorEvent('error', {message:'test renderer stopped'}));
            if (packet.type === 'clock' && packet.value === 'live' &&
                (test === 'stall' || (test === 'clock' && !window.missed))) {
              window.missed++;
              return;
            }
            return post.call(this,packet,...args);
          };
        }
      }, test);
      if (test === 'module') await page.route('**/web/party.mjs', route => route.abort());
      if (test === 'audio') await page.route('**/sound.mjs', async route => {
        await sleep(6500);
        await route.continue().catch(() => {});
      });
      await page.goto(origin+'/?arena', {waitUntil:'domcontentloaded'});
      if (test === 'module') {
        await page.locator('#retryLoad').waitFor({state:'visible'});
        await page.unroute('**/web/party.mjs');
        await page.locator('#retryLoad').click();
      }
      await page.locator('#practice').waitFor({state:'visible'});
      if (test === 'renderer') {
        await page.locator('#createArena').click();
        await page.locator('#inviteLink').waitFor({state:'visible'});
        await page.evaluate(() => window.stopRenderer());
        await page.locator('#status').waitFor({state:'visible',timeout:2500});
        assert.equal(await page.locator('#play span').textContent(), 'Reload');
        assert.equal(await page.locator('#lobby').isVisible(), false);
        await capture('recovery');
        await page.locator('#play').click();
        await page.locator('#inviteLink').waitFor({state:'visible'});
        await page.locator('#leave').click();
        console.log(engine, test, 'restored lobby');
        continue;
      }
      await page.locator(test === 'silent' ? '#free' : '#teams').click();
      if (test === 'stall') {
        await page.locator('#practice').click();
        await page.getByText('Restarting the game clock…').waitFor({state:'visible',timeout:5000});
        await page.locator('#status').waitFor({state:'visible',timeout:9000});
        assert.equal(await page.evaluate(()=>window.missed),2);
        assert.equal(await page.locator('#play span').textContent(),'Reload');
        await capture('recovery');
        await page.evaluate(()=>sessionStorage.setItem('retry','1'));
        await page.locator('#play').click();
        await page.locator('#practice').waitFor({state:'visible'});
      }
      const start = performance.now();
      await page.locator('#practice').click();
      await page.waitForFunction(() => document.querySelector('#menu').hidden &&
        document.querySelector('#standby').hidden && document.querySelector('#touch').dataset.arena === 'true',
        null, {timeout:test === 'clock' ? 8000 : 4500});
      const ms = Math.round(performance.now()-start);
      if (test === 'clock') assert.equal(await page.evaluate(() => window.missed),1);
      if (['silent','denied'].includes(test)) assert(await page.locator('#aimHelp').isVisible());
      await sleep(3500);
      const before = await scene(page, await capture('practice'));
      assert.throws(() => moved(before,before), /frozen/);
      await page.keyboard.down('ArrowRight');
      await sleep(550);
      await page.keyboard.up('ArrowRight');
      const changed = moved(before, await scene(page));
      await page.keyboard.press('p');
      await page.locator('#arenaHome').waitFor({state:'visible'});
      await page.locator('#play').click();
      await page.locator('#menu').waitFor({state:'hidden'});
      assert.deepEqual(errors,[]);
      console.log(engine,test,ms+' ms to map',changed+'% changed after turn');
    } catch (error) {
      await capture('failure').catch(() => {});
      console.error(engine,test,errors);
      throw error;
    } finally { await page.close(); }
  }
} finally {
  await browser?.close();
  stop();
}

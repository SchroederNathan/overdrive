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
  ['loading', 'solo', 'solo-fixed', 'desktop', 'denied', 'silent', 'audio', 'clock', 'stall', 'renderer', 'module', 'graphics'];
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
      if (test === 'solo' || test === 'solo-fixed') {
        // A second screenshot can itself bring a blank worker canvas to life.
        // Check the first composite, with no prior preview of the title.
        await page.addInitScript(fixed => {
          if (fixed) localStorage.setItem('overslop.preferences', JSON.stringify({adaptive:0, resolution:80}));
          HTMLCanvasElement.prototype.requestPointerLock = () => Promise.reject(Error('keyboard run'));
        }, test === 'solo-fixed');
        await page.goto(origin + '/?entry=0', { waitUntil:'domcontentloaded' });
        await page.locator('#play').click();
        await page.locator('#keyboard').click();
        await page.locator('#menu').waitFor({ state:'hidden' });
        await sleep(1250);
        const first = await scene(page, await capture('first'));
        await page.keyboard.down('ArrowRight');
        await sleep(550);
        await page.keyboard.up('ArrowRight');
        const changed = moved(first, await scene(page));
        assert.deepEqual(errors, []);
        console.log(engine, test, changed + '% changed from first picture');
        continue;
      }
      if (test === 'loading') {
        // Hold the module graph, then the renderer. Neither wait should
        // expose the menu or let a click start a run.
        const {promise,resolve:release} = Promise.withResolvers();
        await page.route('**/web/party.mjs', async route => { await promise; await route.continue(); });
        await page.addInitScript(() => {
          const post = Worker.prototype.postMessage;
          Worker.prototype.postMessage = function(packet, ...args) {
            if (packet.type === 'start') window.startRenderer = () => post.call(this,packet,...args);
            else return post.call(this,packet,...args);
          };
        });
        const loading = page.locator('#loading');
        try {
          await page.goto(origin, {waitUntil:'commit'});
          await page.locator('#play').waitFor({state:'attached'});
          assert.equal(await page.locator('#menu').isVisible(),false,'menu exposed before game files arrived');
          assert(await loading.isVisible());
          assert.equal(await page.locator('button:visible').count(),0);
          await page.mouse.click(640,565);
        } finally { release(); }
        await page.waitForFunction(() => !!window.startRenderer);
        assert(await loading.isVisible());
        assert.equal(await page.locator('#menu').isVisible(),false);
        // A hosting provider can add its own module. The page policy blocks
        // cross-origin scripts, and that must not report a game failure.
        await page.evaluate(() => new Promise((resolve,reject) => {
          const extra = document.createElement('script');
          extra.type = 'module';
          extra.src = 'https://analytics.invalid/optional.mjs';
          extra.onerror = () => resolve();
          extra.onload = () => reject(Error('expected the extra module to be blocked'));
          document.head.append(extra);
        }));
        assert.equal(await page.locator('#retryLoad').isVisible(),false,'unrelated module triggered game retry');
        assert(await page.locator('#loadTrack').isVisible());
        assert.equal(await page.locator('#loadMessage').textContent(),'Loading game');
        await capture('first');
        await page.locator('#retryLoad').waitFor({state:'visible'});
        await capture('slow');
        await page.evaluate(() => window.startRenderer());
        await page.locator('#play:enabled').waitFor({state:'visible'});
        assert.equal(await loading.isVisible(),false);
        assert.equal(await page.locator('#retryLoad').isVisible(),false);
        assert(await page.locator('#play:focus').count());
        assert.deepEqual(errors,[]);
        // WebKit's first snapshot can omit the composited GPU surface.
        if (engine === 'webkit') await page.screenshot({scale:'css'});
        await scene(page, await capture('ready'));
        console.log(engine,test,'first paint, slow start and recovery passed');
        continue;
      }
      await page.addInitScript(test => {
        const element = HTMLCanvasElement.prototype;
        if (test === 'graphics' && !sessionStorage.getItem('retry')) {
          element.transferControlToOffscreen = () => { throw Error('test surface unavailable'); };
        }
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
      if (test === 'graphics') {
        await page.emulateMedia({reducedMotion:'reduce'});
        await page.setViewportSize({width:320,height:568});
      }
      if (test === 'audio') await page.route('**/sound.mjs', async route => {
        await sleep(6500);
        await route.continue().catch(() => {});
      });
      await page.goto(origin+'/?arena', {waitUntil:'domcontentloaded'});
      if (test === 'module' || test === 'graphics') {
        await page.locator('#retryLoad').waitFor({state:'visible',timeout:5000});
        assert(await page.locator('#loading').isVisible());
        assert.equal(await page.locator('#menu').isVisible(),false);
        assert.equal(await page.locator('#loadTrack').isVisible(),false);
        assert.match(await page.locator('#loadMessage').innerText(), test === 'module' ? /file failed/ : /graphics|WebGPU/);
        if (test === 'graphics') {
          assert.equal(await page.locator('#airship').evaluate(el => getComputedStyle(el).animationName),'none');
          const box = await page.locator('#retryLoad').boundingBox();
          assert(box.x >= 0 && box.x + box.width <= 320 && box.y >= 0 && box.y + box.height <= 568);
        }
        await capture('retry');
        if (test === 'graphics') await page.setViewportSize({width:1280,height:800});
        await page.unroute('**/web/party.mjs');
        await page.evaluate(()=>sessionStorage.setItem('retry','1'));
        await page.locator('#retryLoad').click();
      }
      await page.locator('#practice').waitFor({state:'visible'});
      assert.equal(await page.locator('#loading').isVisible(),false);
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

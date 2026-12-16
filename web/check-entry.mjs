// Run against a built page and a loopback server on a Mac. Exercise the
// browser's default GPU settings, including WebKit without pointer lock.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdirSync } from 'node:fs';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium, chromiumSandboxArgs } from '../engine/tools/browser/launch.mjs';
import { scene, moved } from './arena-image.mjs';

const pw = createRequire(new URL('../engine/package.json', import.meta.url))('playwright-core');
const dir = resolve(process.env.CAPTURE ?? 'target/crosswind/entry');
mkdirSync(dir, {recursive:true});
const server = spawn(process.env.OVERSLOP_SERVER ?? 'server/target/release/overslop-server', [], {
  env: {...process.env, OVERSLOP_ADDR:'127.0.0.1:0', OVERSLOP_DIST:resolve(process.env.OVERSLOP_DIST ?? 'web/dist')},
  stdio:['ignore','pipe','inherit'],
});
const engine = process.argv[2] ?? 'chromium';
assert(['chromium','webkit'].includes(engine), 'fix: select chromium or webkit');
const cases = process.argv.length > 3 ? process.argv.slice(3) :
  ['desktop', 'denied', 'silent', 'audio', 'clock', 'renderer', 'module'];
let browser;
try {
  const [line] = await once(server.stdout,'data');
  const origin = String(line).match(/http:\/\/127\.0\.0\.1:\d+/)[0];
  browser = await pw[engine].launch(engine === 'chromium' ? {
    executablePath:chromium({needs:['gpu']}).executable, chromiumSandbox:!chromiumSandboxArgs().length,
  } : {});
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
        if (test === 'clock' || test === 'renderer') {
          const post = Worker.prototype.postMessage;
          Worker.prototype.postMessage = function (packet, ...args) {
            if (packet.type === 'start') window.stopRenderer = () => this.dispatchEvent(new ErrorEvent('error', {message:'test renderer stopped'}));
            if (test === 'clock' && packet.type === 'clock' && packet.value === 'live' && !window.clockMissed) {
              window.clockMissed = true;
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
      const start = performance.now();
      await page.locator('#practice').click();
      await page.waitForFunction(() => document.querySelector('#menu').hidden &&
        document.querySelector('#standby').hidden && document.querySelector('#touch').dataset.arena === 'true',
        null, {timeout:test === 'clock' ? 8000 : 4500});
      const ms = Math.round(performance.now()-start);
      if (test === 'clock') assert(await page.evaluate(() => window.clockMissed));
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
  server.kill('SIGINT');
}

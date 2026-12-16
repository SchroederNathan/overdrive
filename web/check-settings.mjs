// Exercise the built settings dialog, a real Practice match and the bridge
// between them. Use a fresh browser profile and a loopback game host.
import assert from 'node:assert/strict';
import { mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, local } from './arena-browser.mjs';

const engine = process.argv[2] ?? 'chromium';
const folder = resolve(process.env.CAPTURE ?? 'target/crosswind/settings');
mkdirSync(folder, { recursive:true });
const { origin, stop } = await local();
let browser;
try {
  browser = await launch(engine);
  const page = await browser.newPage({ viewport:{width:1440,height:900}, deviceScaleFactor:2 });
  page.setDefaultTimeout(15000);
  const errors = [];
  page.on('pageerror', e => errors.push(e.message));
  const capture = name => page.screenshot({ path:resolve(folder, engine + '-' + name + '.png'), scale:'css' });
  const click = id => page.locator('#' + id).click();
  const focus = () => page.evaluate(() => document.activeElement.id);
  const saved = () => page.evaluate(() => JSON.parse(localStorage.getItem('overslop.preferences')));
  // The arena schema carries a length-prefixed byte sequence.
  const bots = () => packets('arena').then(list => list.map(packet => {
    assert.deepEqual(packet.slice(0,4), [2,0,0,0]);
    return packet.slice(4);
  }));
  const packets = name => page.evaluate(topic => window.sent.filter(m => m.topic === topic).map(m => m.payload), name);
  await page.addInitScript(() => {
    window.sent = [];
    const post = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function(data, ...args) {
      if (data?.kind?.name === 'Message') window.sent.push(data.kind[0]);
      return post.call(this, data, ...args);
    };
  });
  await page.goto(origin + '/?arena&entry=0');
  await page.locator('#practice').waitFor();
  await page.locator('#quickBots').selectOption('0');
  await capture('crosswind');
  await click('arenaSettings');
  assert.equal(await focus(), 'graphicsTab');
  await capture('graphics');
  await page.keyboard.press('ArrowRight');
  assert.equal(await focus(), 'gameplayTab');
  assert.equal(await page.locator('#botSkill').inputValue(), '0');
  await capture('gameplay');
  await page.keyboard.press('End');
  assert.equal(await focus(), 'audioTab');
  await capture('audio');
  await page.keyboard.press('Home');
  await page.keyboard.press('Shift+Tab');
  assert.equal(await focus(), 'apply');
  await page.keyboard.press('Tab');
  assert.equal(await focus(), 'graphicsTab');
  for (const name of ['Performance','High','Balanced','Ultra']) {
    await click(name);
    assert.equal(await page.locator('#presetStatus').textContent(), name);
    assert.equal(await page.locator('#' + name).getAttribute('aria-pressed'), 'true');
    assert.equal(await page.locator('#minimum').isDisabled(), name === 'Ultra');
    assert.equal(await page.locator('#botSkill').inputValue(), '0');
  }
  await page.locator('#lighting').selectOption('1');
  assert.equal(await page.locator('#presetStatus').textContent(), 'Custom');
  await page.keyboard.press('Escape');
  assert.equal(await focus(), 'arenaSettings');
  assert.equal((await saved()).lighting, 1);
  assert.equal((await saved()).resolution, 100);
  await click('arenaSettings');
  await click('Performance');
  await page.locator('#adaptive').uncheck();
  await page.locator('#meter').check();
  await click('apply');
  assert.equal((await saved()).resolution, 85);
  await page.reload();
  await page.locator('#practice').waitFor();
  assert.equal(await page.locator('#quickBots').inputValue(), '0');
  await click('practice');
  const meter = page.locator('#rateMeter');
  await meter.waitFor();
  assert.match(await meter.textContent(), /[0-9]+ FPS · 85%/);
  assert.deepEqual(await bots(), [[0,0]]);
  assert.deepEqual(await packets('picture'), [[85,0,0,0,0,0,1]]);
  await page.keyboard.down('ArrowRight');
  await page.waitForTimeout(2900);
  await page.keyboard.up('ArrowRight');
  await capture('practice');
  await page.keyboard.press('p');
  await click('settings');
  assert(await meter.isHidden());
  await click('gameplayTab');
  await page.locator('#botSkill').selectOption('1');
  await click('graphicsTab');
  await click('Balanced');
  await click('apply');
  assert.deepEqual(await bots(), [[0,0]], 'no live edits while paused');
  await click('play');
  await meter.waitFor();
  assert.deepEqual(await bots(), [[0,0],[0,1]], 'change difficulty on resume');
  assert.deepEqual((await packets('picture'))[1], [100,1,1,1,1,1,1]);
  await page.keyboard.press('p');
  await click('settings');
  for (const [width,height] of [[1440,900],[800,450],[761,450],[760,450],[568,320],[390,844],[320,568]]) {
    await page.setViewportSize({width,height});
    for (const tab of ['graphics','gameplay','audio']) {
      await click(tab + 'Tab');
      const issues = await page.evaluate(() => {
        const root = document.querySelector('#preferences');
        const elements = [root, ...root.querySelectorAll('button, label, select, input, output, #settingScroll')];
        const overflow = elements.filter(el => el.clientWidth && el.scrollWidth > el.clientWidth+1)
          .map(el => [el.id || el.tagName, el.clientWidth, el.scrollWidth]);
        const footer = root.querySelector('footer').getBoundingClientRect();
        if (footer.bottom > innerHeight || footer.top < 0) overflow.push('footer');
        return overflow;
      });
      assert.deepEqual(issues, [], tab + ' overflows at ' + width + '×' + height + ' ' + JSON.stringify(issues));
      if (tab === 'graphics') await capture(String(width));
    }
  }
  assert.deepEqual(errors, []);
  console.log(engine, 'passed presets, keyboard, bot settings, resume, FPS and all viewport checks');
} finally {
  await browser?.close();
  stop();
}

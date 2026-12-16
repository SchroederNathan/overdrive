// Exercise the built page, including pointer capture, the audio thread and
// WebGPU. No HTTP server or test entry point is needed in the shipped game.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { extname, resolve, sep } from 'node:path';
import { chromium, chromiumSandboxArgs } from '../engine/tools/browser/launch.mjs';

const root = resolve(process.argv[2] ?? 'web/dist');
const origin = 'https://overslop.test';
const mime = { '.html': 'text/html', '.mjs': 'text/javascript', '.wasm': 'application/wasm',
  '.json': 'application/json', '.svg': 'image/svg+xml', '.png': 'image/png', '.ico': 'image/x-icon' };

// Runs inside the real game worker. Limit the animation callbacks, not
// the 60 Hz simulation. Watch the actual render passes across resizes.
function watchFrames() {
  const q = self.probe = { limit: false, scenes: [], hud: [], rates: [] };
  const post = self.postMessage.bind(self);
  self.postMessage = (data, ...args) => {
    if (data.type === 'frameStats') q.rates.push(data.value.fps);
    return post(data, ...args);
  };
  const raf = self.requestAnimationFrame.bind(self);
  let previous = -Infinity;
  self.requestAnimationFrame = callback => raf(function step(t) {
    if (q.limit && t - previous < 32) return raf(step);
    previous = t;
    callback(t);
  });
  const images = new WeakMap();
  const view = GPUTexture.prototype.createView;
  GPUTexture.prototype.createView = function (...args) {
    const handle = view.apply(this, args);
    images.set(handle, [this.width, this.height, this.sampleCount]);
    return handle;
  };
  const begin = GPUCommandEncoder.prototype.beginRenderPass;
  GPUCommandEncoder.prototype.beginRenderPass = function (descriptor) {
    const depth = images.get(descriptor.depthStencilAttachment?.view);
    const color = images.get(descriptor.colorAttachments[0]?.view);
    const log = depth ? q.scenes : q.hud;
    if (log.at(-1)?.[0]?.[0] !== color?.[0]) log.push([color, depth]);
    return begin.call(this, descriptor);
  };
}

// Keep samples from the instant the AudioContext resumes. A late analyser
// read can miss a queued impulse that leaked into the first output block.
function watchAudio(worklet) {
  const add = Worklet.prototype.addModule;
  Worklet.prototype.addModule = function (url, ...args) {
    if (new URL(url, document.baseURI).pathname !== '/worklet.mjs') return add.call(this, url, ...args);
    const observe = `const registerProcessor = (name, Processor) =>
      globalThis.registerProcessor(name, class extends Processor {
        process(...args) {
          const active = super.process(...args);
          const [[l, r]] = args[1];
          let peak = 0;
          for (let i = 0; i < l.length; i++) peak = Math.max(peak, Math.abs(l[i]), Math.abs(r[i]));
          this.port.postMessage({ peak });
          return active;
        }
      });\n`;
    const blob = URL.createObjectURL(new Blob([observe, worklet], { type: 'text/javascript' }));
    return add.call(this, blob, ...args).finally(() => URL.revokeObjectURL(blob));
  };
  const connect = AudioNode.prototype.connect;
  AudioNode.prototype.connect = function (node, ...args) {
    if (this instanceof AudioWorkletNode && node === this.context.destination) {
      const sound = self.sound = { context: this.context, blocks: 0, peak: 0 };
      this.port.addEventListener('message', ({ data }) => {
        if (data.peak === undefined) return;
        sound.peak = Math.max(sound.peak, data.peak);
        sound.blocks++;
      });
    }
    return connect.call(this, node, ...args);
  };
}

const playwright = createRequire(new URL('../engine/package.json', import.meta.url))('playwright-core');
const { executable, unavailable } = chromium({ needs: ['gpu'] });
assert(!unavailable, `${unavailable}. fix: set CHROME to a current Chromium binary`);
const browser = await playwright.chromium.launch({
  executablePath: executable, chromiumSandbox: !chromiumSandboxArgs().length,
  args: ['--enable-unsafe-webgpu', '--autoplay-policy=no-user-gesture-required'] });
try {
  const context = await browser.newContext({ reducedMotion: 'reduce', viewport: { width: 1280, height: 720 }, deviceScaleFactor: 2 });
  await context.route('**/*', route => {
    const url = new URL(route.request().url());
    const file = resolve(root, '.' + (url.pathname === '/' ? '/index.html' : url.pathname));
    if (url.origin !== origin || !file.startsWith(root + sep)) return route.abort();
    let body = readFileSync(file);
    if (url.pathname === '/worker.mjs') body = `(${watchFrames})();\n${body}`;
    return route.fulfill({ body, contentType: mime[extname(file)] ?? 'application/octet-stream' });
  });
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  page.on('console', msg => { if (msg.type() === 'error') errors.push(msg.text()); });
  await page.addInitScript(watchAudio, readFileSync(resolve(root, 'worklet.mjs'), 'utf8'));
  const ready = () => page.waitForFunction(() => !document.querySelector('#play').disabled);
  async function play() {
    await page.locator('#play').click();
    await page.waitForFunction(() => document.pointerLockElement && self.sound?.context.state === 'running');
    await page.mouse.down();
  }
  async function pause() {
    await page.keyboard.press('p');
    await page.waitForFunction(() => !document.pointerLockElement && sound.context.state === 'suspended');
    await page.mouse.up();
    await page.locator('#settings').click();
    await page.evaluate(() => { sound.blocks = sound.peak = 0; });
  }
  async function audible(expected) {
    await page.waitForFunction(() => sound.blocks >= 192);
    const peak = await page.evaluate(() => sound.peak);
    if (expected) assert(peak > .01, 'unexpected silence. fix: check the mixer after resume');
    else assert.equal(peak, 0, 'muted output. fix: set the listener volume before resuming');
  }
  async function slider(id, value) {
    await page.locator(id).evaluate((el, v) => { el.value = v; el.dispatchEvent(new Event('input')); }, value);
  }

  await page.goto(origin);
  await ready();
  const worker = page.workers().find(w => w.url() === origin + '/worker.mjs');
  await worker.evaluate(() => { self.probe.limit = true; });
  await play();
  await audible(true);
  await worker.evaluate(() => new Promise((done, fail) => {
    const start = performance.now();
    function check() {
      if (self.probe.scenes.some(([scene]) => scene[0] <= 2048)) return done();
      if (performance.now() - start > 5000) return fail(Error('3D size unchanged. fix: check the frame listener'));
      setTimeout(check, 50);
    }
    check();
  }));
  await pause();
  const { scenes, hud, rates } = await worker.evaluate(() => self.probe);
  assert(rates.length >= 2 && rates.some(fps => fps > 0 && fps < 46), 'expected slow worker frames');
  for (const [color, depth] of scenes) {
    assert.equal(color[2], 4);
    assert.deepEqual(color, depth);
  }
  assert.deepEqual(hud, [[[2560, 1440, 1], undefined]]);
  assert.equal(await page.locator('#renderSize').textContent(), scenes.at(-1)[0].slice(0, 2).join(' × '));

  await page.locator('#gameplayTab').click();
  assert.equal(await page.locator('#motion').inputValue(), '0', 'honor reduced motion on first play');
  await slider('#motion', 100);
  await page.locator('#graphicsTab').click();
  await page.locator('#adaptive').uncheck();
  await slider('#resolution', 75);
  await page.locator('#audioTab').click();
  await slider('#master', 35);
  await page.locator('#muted').check();
  await page.locator('#apply').click();
  await play();
  await audible(false);
  await page.waitForFunction(() => sound.blocks * 128 >= sound.context.sampleRate * 1.6);
  await pause();
  const fixed = await worker.evaluate(() => self.probe.scenes.at(-1));
  assert.deepEqual(fixed, [[1920, 1080, 4], [1920, 1080, 4]]);
  assert.equal(await worker.evaluate(() => self.probe.rates.length), rates.length, 'fixed mode stops sampling');

  await worker.evaluate(() => { self.probe.limit = false; });
  for (const volume of [35, 0, 100]) {
    await page.locator('#audioTab').click();
    await page.locator('#muted').uncheck();
    await slider('#master', volume);
    await page.locator('#apply').click();
    await play();
    await audible(volume !== 0);
    await pause();
  }
  await page.locator('#audioTab').click();
  await slider('#master', 65);
  await page.locator('#muted').check();
  await page.locator('#apply').click();
  await page.reload();
  await ready();
  await page.locator('#settings').click();
  assert.equal(await page.locator('#motion').inputValue(), '100', 'preserve an explicit camera setting');
  assert.equal(await page.locator('#master').inputValue(), '65');
  assert(await page.locator('#muted').isChecked());
  await page.locator('#cancel').click();
  await play();
  await audible(false);
  await pause();
  await page.setViewportSize({ width: 568, height: 320 });
  await page.keyboard.press('Escape');
  await page.locator('#settings').click();
  for (const tab of ['graphics', 'gameplay', 'audio']) {
    const choice = page.locator('#' + tab + 'Tab');
    await choice.click();
    await choice.focus();
    const fields = page.locator('#' + tab + 'Panel :is(input, select, button):enabled');
    for (const field of await fields.all()) {
      await page.keyboard.press('Tab');
      assert(await field.evaluate(el => {
        const r = el.getBoundingClientRect();
        const port = document.querySelector('#settingScroll').getBoundingClientRect();
        return el === document.activeElement && r.top >= port.top && r.bottom <= port.bottom;
      }), `Obscured ${await field.getAttribute('id')}. fix: keep focused settings above Apply`);
    }
  }
  await page.keyboard.press('Escape');
  await page.setViewportSize({ width: 480, height: 270 });
  await page.evaluate(() => {
    Element.prototype.requestPointerLock = () => Promise.reject(new DOMException('Blocked', 'NotAllowedError'));
  });
  await page.locator('#play').click();
  await page.locator('#keyboard').waitFor({ state: 'visible' });
  assert(await page.locator('#keyboard').evaluate(el => el.getBoundingClientRect().bottom <= innerHeight),
    'Keyboard fallback clipped. fix: fit both the capture notice and the button on short screens');
  assert.deepEqual(errors, []);
  console.log('Chromium passed pointer capture, adaptive and fixed 3D, full-size HUD, mute, resume and reload.');
} finally {
  await browser.close();
}

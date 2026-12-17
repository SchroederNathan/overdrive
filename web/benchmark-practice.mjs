// Run a local Practice match on a Retina-sized viewport. Record texture
// acquisition intervals in the game worker and sample queue completion
// every thirteenth frame. Neither observation measures display scanout.
import assert from 'node:assert/strict';
import { setTimeout as wait } from 'node:timers/promises';
import { launch, local } from './arena-browser.mjs';
import { presets } from './quality.mjs';

const [engine = 'chromium', ...modes] = process.argv.slice(2);
const { PRESET, WIDTH = 1512, HEIGHT = 982, DPR = 2, LOOPS = 5 } = process.env;
const viewport = { width:Number(WIDTH), height:Number(HEIGHT) };
assert(!PRESET || Object.hasOwn(presets, PRESET), 'unknown PRESET. fix: choose a quality preset or unset PRESET');
assert(Object.values(viewport).every(n => Number.isInteger(n) && n > 0) && Number.isFinite(+DPR) && +DPR > 0,
  'invalid viewport. fix: set positive WIDTH, HEIGHT and DPR');
assert(Number.isInteger(+LOOPS) && +LOOPS > 0, 'invalid run length. fix: choose a positive number of LOOPS');

function distribution(values) {
  const sorted = values.slice().sort((a,b) => a-b);
  const at = p => +sorted[Math.floor(p * sorted.length)].toFixed(3);
  return { count:values.length, median:at(.5), p95:at(.95), p99:at(.99) };
}

// Keep observers and preferences local to this disposable browser context.
function observe() {
  self.presentations = [];
  self.completions = [];
  // Exact requests the next callback when the current turn has finished.
  // This separates time in a turn from time waiting for another callback.
  self.turns = [];
  const request = self.requestAnimationFrame.bind(self);
  let active;
  self.requestAnimationFrame = callback => {
    const queued = performance.now();
    if (active) active.end = queued;
    return request(time => {
      active = { queued, begin:performance.now() };
      self.turns.push(active);
      callback(time);
    });
  };
  const current = GPUCanvasContext.prototype.getCurrentTexture;
  GPUCanvasContext.prototype.getCurrentTexture = function() {
    const texture = current.call(this);
    self.presentations.push(performance.now());
    return texture;
  };
  const submit = GPUQueue.prototype.submit;
  GPUQueue.prototype.submit = function(...args) {
    const start = performance.now();
    const result = submit.apply(this, args);
    if (self.presentations.length % 13 === 0) {
      this.onSubmittedWorkDone().then(() => self.completions.push([start, performance.now() - start]));
    }
    return result;
  };
}

async function measure(page, origin, mode) {
  const errors = [];
  page.on('pageerror', e => errors.push(e.message));
  await page.addInitScript(settings => {
    if (settings) localStorage.setItem('overslop.preferences', JSON.stringify(settings));
    window.scales = [];
    const post = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function(message, ...args) {
      const packet = message?.kind?.[0];
      if (packet?.topic === 'picture') window.scales.push(packet.payload[0]);
      return post.call(this, message, ...args);
    };
  }, presets[PRESET]);
  await page.goto(origin + '/?entry=0&arena', { waitUntil:'domcontentloaded' });
  await page.locator('#practice').waitFor();
  const worker = page.workers().find(w => w.url().endsWith('/worker.mjs'));
  assert(worker, 'game worker missing. fix: build the page and verify startup');
  await worker.evaluate(observe);
  await page.locator('#' + mode).click();
  await page.locator('#practice').click();
  await page.waitForFunction(() => document.querySelector('#menu').hidden && document.querySelector('#standby').hidden);
  await wait(2500);
  const start = await worker.evaluate(() => performance.now());
  await page.keyboard.down('ArrowRight');
  for (let i = 0; i < Number(LOOPS); i++) {
    await page.keyboard.down('w');
    await wait(850);
    await page.keyboard.up('w');
    await page.keyboard.press('Space');
    await wait(450);
    await page.keyboard.down('a');
    await wait(700);
    await page.keyboard.up('a');
  }
  const {times, waits, turns, end} = await worker.evaluate(start => ({
    times:self.presentations.filter(t => t >= start),
    waits:self.completions.filter(([t]) => t >= start).map(([, ms]) => ms),
    turns:self.turns.filter(t => t.queued >= start && t.end !== undefined),
    end:performance.now(),
  }), start);
  await page.keyboard.up('ArrowRight');
  const canvas = await page.locator('canvas').first().evaluate(c => [c.width,c.height]);
  const sceneScales = await page.evaluate(() => window.scales);
  const gaps = times.slice(1).map((t,i) => t-times[i]).filter(ms => ms > .1);
  assert.deepEqual(errors, []);
  assert(gaps.length && waits.length && turns.length && sceneScales.length,
    'no frame measurements. fix: confirm WebGPU and worker animation frames are running');
  if (PRESET) assert.equal(sceneScales[0], Math.min(100, presets[PRESET].resolution),
    'wrong starting scale. fix: check the selected preset and page version');
  return { engine, mode, preset:PRESET || 'default', viewport, dpr:Number(DPR), canvas, sceneScales,
    fps:+(1000*gaps.length/(end-start)).toFixed(2), intervalMS:distribution(gaps),
    over25MS:gaps.filter(t => t > 25).length, over40MS:gaps.filter(t => t > 40).length,
    workerTurnMS:distribution(turns.map(t => t.end - t.begin)),
    callbackWaitMS:distribution(turns.map(t => t.begin - t.queued)),
    queueCallbackMS:distribution(waits) };
}

const { origin, stop } = await local();
let browser;
try {
  browser = await launch(engine);
  for (const mode of modes.length ? modes : ['teams','free']) {
    assert(['teams','free'].includes(mode), 'unknown mode. fix: choose teams or free');
    const page = await browser.newPage({ viewport, deviceScaleFactor:Number(DPR) });
    page.setDefaultTimeout(15000);
    try { console.log(JSON.stringify(await measure(page, origin, mode))); }
    finally { await page.close(); }
  }
} finally {
  await browser?.close();
  stop();
}

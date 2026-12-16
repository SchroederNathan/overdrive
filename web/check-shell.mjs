// Run with Bun after a development build. Exercise the page, generated host
// and worker together using Exact's test GPU. check-inputs.mjs covers real
// WebAssembly separately without depending on a browser or a local server.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { compile, gameWorker, turns } from '../engine/game/web/tests/lifecycle-cases.mjs';
import page from '../page.mjs';
import { Party, arrival, lobbyView, lobbyName } from './party.mjs';
import * as quality from './quality.mjs';

assert.deepEqual(page.start({}), { paused: false, entry: 0 });
assert.deepEqual(page.start({ paused: true, entry: 0xffffffff }), { paused: true, entry: 0xffffffff });

const read = name => readFileSync(new URL(name, import.meta.url), 'utf8');
const html = read('dist/index.html');
assert.equal(page.title, 'OVERSLOP — Endless Arena');
assert.ok(html.includes(`<title>${page.title}</title>`));
assert.match(html, /<section id="loading" aria-label="OVERSLOP">/);
assert.match(html, /<div id="menu" hidden>/);
assert.match(html, /<svg id="logo"[^>]+aria-label="OVERSLOP"/);
assert.match(html, /<canvas[^>]+aria-label="OVERSLOP\./);
assert.doesNotMatch(html, /open cache|near a cache|deploy field/i);
assert.match(html, /data-key="KeyB">Build</);
assert.match(html, /data-key="KeyT">Power</);
// Social crawlers read the original head without executing the game.
const site = 'https://overslop.nathanschroeder.dev/';
const social = tag => html.match(new RegExp(`(?:name|property)="${tag}" content="([^"]+)"`))?.[1];
assert.equal(social('og:url'), site);
assert.equal(social('og:title'), page.title);
assert.equal(social('og:image'), site + 'web/overslop.jpg');
assert.equal(social('twitter:image'), social('og:image'));
assert.equal(social('twitter:card'), 'summary_large_image');
assert.deepEqual([social('og:image:width'), social('og:image:height')], ['1200', '630']);
for (const path of ['favicon.ico', 'web/icon.svg', 'web/apple-touch-icon.png', 'web/overslop.jpg']) {
  assert.ok(page.files.includes(path) && html.includes('/' + path));
  assert.deepEqual(readFileSync(new URL('dist/' + path, import.meta.url)), readFileSync(new URL('../' + path, import.meta.url)));
}
const { encode, decode, encodedSize } = await import('./dist/wire.mjs');
const { actions, publications, messagesIn } = await import('./dist/schema.mjs');
assert.deepEqual(messagesIn.arena, { seq:'U8', max:4096 });
assert.ok(page.files.includes('web/crosswind.webp'));
for (const id of ['arena', 'teams', 'free', 'practice', 'createArena', 'rematch', 'arenaHome',
  'servers', 'hostPublic', 'lobbyName', 'serverSearch', 'serverMode', 'serverList', 'refreshServers']) {
  assert.ok(html.includes('id="' + id + '"'), 'missing ' + id);
}
for (let i=4;i<8;i++) {
  assert.ok(html.includes('id="you' + i + '" hidden'));
  assert.ok(html.includes('id="state' + i + '"'));
}
assert.equal(page.frameRate, true, 'include the frame listener in delivery builds');
assert.equal(publications.panel, 'U8');
assert.equal(publications.tab, 'U8', 'touch browsing needs the current shop tab');
assert(!Object.hasOwn(publications, 'pulse'), 'a picture no longer needs a game publication');
assert.deepEqual(read('dist/web/quality.mjs'), read('quality.mjs'));
assert.deepEqual(read('dist/web/party.mjs'), read('party.mjs'));
assert.deepEqual(read('dist/web/directory.mjs'), read('directory.mjs'));
for (const [i, name] of ['sol','tide','gale','ember'].entries()) {
  assert.ok(html.includes('<div class="courier" id="' + name + '">'));
  assert.ok(html.includes('id="you' + i + '" hidden'));
  assert.ok(html.includes('id="state' + i + '"'));
}
assert.doesNotMatch(html.match(/<div id="duoCards">([\s\S]*?)<p id="matchText"/)[1], /<button|<input|<select|tabindex|onclick/);
const script = html.match(/<script type="module" id="gameModule">([\s\S]*?)<\/script>/)[1];
const sent = [];
let worker;
class Worker {
  constructor() {
    worker = gameWorker(read('dist/worker.mjs'), {
      env: { messagesIn, decode, frameMeter: compile(read('dist/frames.mjs'), env, 'frameMeter') },
      refusalSource: read('dist/refusal.mjs'),
      modules: { './sound-worker.mjs': read('dist/sound-worker.mjs') },
      wasm: () => ({ devices_wants: () => 1 }),
      receive: data => {
        if (data.result?.sound) data.result.sound = false; // No audio device in this harness.
        this.onmessage({ data });
      },
    });
  }
  postMessage(data) { sent.push(data); worker.env.onmessage({ data }); }
  terminate() {}
}

// Only the DOM operations used by the menu and the device host.
class PageEvent extends Event {
  constructor(type, { cancelable, ...data } = {}) {
    super(type, { cancelable });
    Object.assign(this, data);
  }
}
const window = new EventTarget(), document = new EventTarget();
const elements = new Map();
function create(name, key) {
  const target = Object.assign(new EventTarget(), {
    dataset: { key }, style: {}, classList: { add() {}, remove() {} },
    setAttribute(name, value) { this[name] = value; },
    focus() {
      if (document.activeElement === this) return;
      document.activeElement?.blur();
      document.activeElement = this;
      this.dispatchEvent(new Event('focusin'));
    },
    blur() {
      if (document.activeElement !== this) return;
      document.activeElement = null;
      this.dispatchEvent(new Event('focusout'));
    },
    contains: other => other === target,
    closest(selector) {
      if (selector === 'button' && (key || name === '#touchPause')) return target;
      return selector.split(', ').includes(name) ? target : null;
    },
    setPointerCapture() {},
    getClientRects: () => [],
    getBoundingClientRect: () => ({ left: 0, top: 0, width: 1280, height: 720 }),
  });
  elements.set(name, target);
  return target;
}
for (const [, id] of html.matchAll(/\bid="([^"]+)"/g)) create('#' + id);
for (const [input, id] of html.matchAll(/<input id="([^"]+)" type="range"[^>]*>/g)) {
  for (const [, key, value] of input.matchAll(/(min|max|step)="([^"]+)"/g)) {
    elements.get('#' + id)[key] = value;
  }
}
for (const [, key] of html.matchAll(/\bdata-key="([^"]+)"/g)) create(key, key);
for (const name of ['#play span', '#help span', '#stick i']) create(name);
const $ = document.querySelector = name => elements.get(name);
for (const id of ['#menu', '#preferences', '#guide', '#touch', '#lobby', '#arenaChoice', '#results']) $(id).hidden = true;
const canvas = create('canvas');
const coarse = Object.assign(new EventTarget(), { matches: false });
canvas.getBoundingClientRect = () => ({ left: 0, top: 0, width: env.innerWidth, height: env.innerHeight });
canvas.transferControlToOffscreen = () => ({});
const lock = element => {
  document.pointerLockElement = element;
  document.dispatchEvent(new Event('pointerlockchange'));
};
const grant = () => lock(canvas);
canvas.requestPointerLock = grant;
document.exitPointerLock = () => lock(null);
const store = new Map([['overdrive.preferences', JSON.stringify({ fov: 82 })]]);
let now = 0;
const env = {
  Party, arrival, lobbyView, lobbyName, ...quality, location: { search: '?entry=7' }, performance: { now: () => now, mark() {}, measure() {} },
  localStorage: { getItem: k => store.get(k), setItem: (k,v) => store.set(k,v) },
  actions, messagesIn, encode, encodedSize, Worker, window, document, navigator: {}, innerWidth: 1280, innerHeight: 720,
  Math: Object.assign(Object.create(Math), { random: () => 0xffffffff / 2 ** 32 }),
  devicePixelRatio: 2, KeyboardEvent: PageEvent, PointerEvent: PageEvent,
  record: (type, fields) => ({ type, ...fields }),
  ResizeObserver: class { observe() {} disconnect() {} },
  matchMedia: query => query === '(pointer: coarse)' ? coarse : new EventTarget(),
};
// The GPU fixture has no audio device. Give the generated host an asynchronous
// output so an early resume, even one microtask early, is visible here.
const output = [];
const open = compile(read('dist/host.mjs'), env, 'open');
env.open = async (...args) => {
  const host = await open(...args);
  const clock = host.clock;
  host.clock = value => {
    output.push(value);
    return clock(value);
  };
  host.volume = async (bus, level) => {
    assert.equal(bus, 'master');
    await Promise.resolve();
    output.push(level);
  };
  return host;
};
const { screenChanged, opening, showResults } = compile(script, env, '({ screenChanged, opening, showResults })');
assert.equal($('#menu').hidden, true, 'keep the menu hidden while opening the renderer');
await turns();
const game = await window.game;
const dispatch = (receiver, type, target, props) => {
  const e = new PageEvent(type, props);
  Object.defineProperty(e, 'target', { value: target });
  receiver.dispatchEvent(e);
};
const click = (name, pointerType = 'mouse') => dispatch($('#menu'), 'click', $(name), { pointerType });
const key = code => window.dispatchEvent(new PageEvent('keydown', { code }));
const devices = () => sent.filter(m => m.type === 'device').map(m => m.event);
const clocks = () => sent.filter(m => m.type === 'clock').map(m => m.value);
const pictures = () => sent.filter(m => m.kind?.[0]?.topic === 'picture').map(m => m.kind[0].payload);
const watches = () => sent.filter(m => m.type === 'watchFrames').map(m => m.value);
const reports = () => worker.messages.filter(m => m.type === 'frameStats');
const batch = [];
let submission = 0n;
worker.device.pending = () => batch.length > 0;
worker.device.poll = () => batch.splice(0);
async function slowFrames(n) {
  await turns();
  for (let i = 0; i < n; i++) {
    now += 1000 / 30;
    batch.push({ submission: ++submission, body: { name: 'Presentation' } });
    worker.frame();
    await turns();
  }
}

assert.equal(sent[0].options.held, true);
assert.equal(sent[0].options.entry, 7, 'a shared opening reaches the worker');
for (const entry of [0, 8, 2147483648, 4294967295]) {
  assert.equal(opening('?other=9&entry=' + entry), entry);
}
for (const query of ['', '?entry=', '?entry=-1', '?entry=1.5', '?entry=0x10', '?entry=4294967296']) {
  assert.equal(opening(query), 0xffffffff, 'use the full random range for ' + query);
}
assert.equal(sent[0].facts.ratio, 2, 'use native 2560 × 1440 on a double-density 720p canvas');
assert.equal(worker.submits(), 1, 'show the world before play');
assert.equal($('#loading').hidden, true);
assert.equal($('#menu').hidden, false);
assert.equal(worker.frames.size, 0, 'wait for capture before advancing');
screenChanged('panel', 0);
assert.deepEqual(watches(), []);
assert.equal($('#play span').textContent, 'Play');
$('#arena').onclick();
assert.equal($('#arenaChoice').hidden,false);
$('#arenaSettings').onclick();
assert.equal($('#arenaChoice').hidden, true);
assert.equal($('#preferences').hidden, false);
assert.equal(document.activeElement, $('#graphicsTab'));
assert.equal($('#Balanced')['aria-pressed'], 'true');
$('#gameplayTab').onclick();
assert.equal($('#gameplayPanel').hidden, false);
$('#botSkill').value = '0';
$('#graphicsTab').onclick();
$('#Performance').onclick();
assert.equal($('#Performance')['aria-pressed'], 'true');
assert.equal($('#fov').value, '82');
assert.equal($('#botSkill').value, '0');
assert.equal($('#ink').value, '0');
assert.equal($('#textures').checked, false);
$('#lighting').value = '1';
$('#lighting').onchange();
assert.equal($('#presetStatus').textContent, 'Custom');
key('Escape');
assert.equal($('#arenaChoice').hidden, false);
assert.equal(document.activeElement, $('#arenaSettings'));
const routes = $('#routeGuide');
routes.showModal = () => { routes.open = true; };
routes.close = () => { routes.open = false; };
$('#arenaMap').onclick();
assert.equal(routes.open,true);
for(const lane of ['glasshouse','bridge','market']){
  $('#'+lane).onclick();
  assert.equal(routes.dataset.lane,lane);
  assert.equal($('#'+lane)['aria-pressed'],'true');
}
$('#market').onclick();
assert.equal(routes.dataset.lane,undefined);
assert.equal($('#bridge')['aria-pressed'],'false');
key('Escape');
assert.equal(routes.open,false);
assert.equal($('#arenaChoice').hidden,false, 'closing the map returns to the match picker');
key('Escape');
assert.equal($('#arenaChoice').hidden,true);
assert.equal(document.activeElement, $('#arena'));
assert.equal(worker.frames.size,0);
$('#help').onclick();
assert.equal($('#guide').hidden, false);
assert.equal(document.activeElement, $('#guide'));
$('#guide').scrollTop = 240;
key('Escape');
assert.equal($('#guide').hidden, true);
assert.equal(document.activeElement, $('#help'));
$('#help').onclick();
assert.equal($('#guide').scrollTop, 0);
$('#back').onclick();
assert.equal(document.activeElement, $('#help'));
click('#play');
assert.equal(document.pointerLockElement, canvas);
assert.equal($('#menu').hidden, true);
assert(!devices().some(e => e.name === 'Button'), 'the opening click cannot fire');
await turns();
assert.deepEqual(output, [1000, 'live']);
await game.barrier();
assert.equal(worker.frames.size, 1, 'the live clock schedules the next frame');
const defaultPicture = [100,1,1,1,1,1,1];
assert.deepEqual(pictures(), [defaultPicture]);
assert.deepEqual(watches(), [true]);
await slowFrames(18);
assert.equal(reports().length, 1);
screenChanged('panel', 2);
await slowFrames(70);
assert.equal(reports().length, 1, 'the shop stops measuring');
screenChanged('panel', 0);
await slowFrames(18);
assert.deepEqual(watches(), [true, false, true]);
assert.equal(pictures().length, 1, 'a new sample starts after shopping');
await slowFrames(16);
assert.deepEqual(pictures(), [defaultPicture, [80,1,1,1,1,1,1]]);
canvas.dispatchEvent(new PageEvent('keydown', { code: 'KeyW' }));
key('KeyP');
assert.equal(document.pointerLockElement, null);
assert.equal($('#menu').hidden, false);
assert(devices().some(e => e.name === 'Focus' && !e[0]), 'release held keys');
await game.barrier();
assert.equal(worker.frames.size, 0, 'pause must stop frame scheduling');
$('#settings').onclick();
assert.equal($('#preferences').hidden, false);
assert.equal($('#renderSize').textContent, '2048 × 1152', 'show the active scene dimensions');
assert.equal($('#adaptive').checked, true);
assert.equal(+$('#resolution').value, 100, 'automatic changes preserve the selected limit');
assert.deepEqual(watches(), [true, false, true, false]);
for (let i = 0; i < 2; i++) worker.env.postMessage({ type: 'frameStats', value: { frames: 15, fps: 30 } });
assert.equal(pictures().length, 2, 'paused frames cannot lower quality');
assert.equal($('#start').hidden, true);
assert.equal(+$('#fov').value, 82, 'restore preferences saved before the rename');
assert.equal(+$('#master').value, 100);
assert.equal($('#muted').checked, false);
$('#master').value = '55';
$('#master').oninput();
assert.equal($('#masterValue').textContent, '55%');
$('#muted').checked = true;
$('#music').value = '35';
$('#fov').value = '86';
$('#detail').value = '2';
$('#sensitivity').value = '145';
$('#invert').checked = true;
$('#hookKey').value = '2';
$('#adaptive').checked = false;
$('#adaptive').onchange();
assert.equal($('#renderSize').textContent, '2560 × 1440');
$('#resolution').value = '80';
$('#fov').oninput();
assert.equal($('#renderSize').textContent, '2048 × 1152');
assert.equal((await game.renderScale()).ratio, 2, 'preview slider changes before applying');
click('#fov');
assert.equal(document.pointerLockElement, null, 'changing the lens cannot resume');
$('#apply').onclick();
assert.equal((await game.renderScale()).ratio, 2, 'the HUD retains the display density');
assert.equal($('#preferences').hidden, true);
assert.equal(JSON.parse(store.get('overslop.preferences')).fov, 86);
assert.equal(worker.frames.size, 0);
$('#settings').onclick();
$('#defaults').onclick();
assert.equal(+$('#fov').value, 78);
assert.equal(+$('#master').value, 100);
assert.equal($('#muted').checked, false);
assert.equal($('#adaptive').checked, true);
key('Escape');
$('#settings').onclick();
assert.equal(+$('#fov').value, 86, 'escape cancels unconfirmed edits');
assert.equal(+$('#master').value, 55);
assert.equal(+$('#music').value, 35);
assert.equal($('#muted').checked, true);
assert.equal($('#adaptive').checked, false);
assert.equal(JSON.parse(store.get('overslop.preferences')).master, 55);
key('Escape');
click('#play');
await turns();
assert.deepEqual(output.slice(-3), ['held', 0, 'live'], 'mute queued samples before resuming');
await game.barrier();
const config = sent.filter(m => m.kind?.name === 'Message').at(-1);
assert.equal(config.kind[0].topic, 'preferences');
assert.deepEqual(config.kind[0].payload, [86, 2, 1, 100, 145, 1, 35, 2, 55, 1]);
await slowFrames(75);
assert.deepEqual(watches(), [true, false, true, false], 'manual scaling leaves the listener off');
assert.deepEqual(pictures(), [defaultPicture, [80,1,1,1,1,1,1], [80,0,1,1,1,1,1]]);
document.exitPointerLock();
assert.deepEqual(clocks(), ['live', 'held', 'live', 'held']);
$('#settings').onclick();
$('#muted').checked = false;
$('#apply').onclick();
let denied = 0;
canvas.requestPointerLock = () => { denied++; return Promise.reject(Error('denied')); };
click('#play');
await turns();
assert.equal($('#status').hidden, false);
assert.equal($('#keyboard').hidden, false);
click('#keyboard');
assert.equal(document.pointerLockElement, null);
assert.equal($('#menu').hidden, true);
await turns();
assert.deepEqual(output.slice(-3), ['held', 550, 'live'], 'restore the selected volume');
for (const resume of [() => key('KeyP'), () => click('#play', '')]) {
  key('KeyP');
  assert.equal($('#menu').hidden, false);
  resume();
  await turns();
  assert.equal(denied, 1, 'keyboard resume must not ask for pointer capture again');
  assert.equal($('#menu').hidden, true);
}
key('KeyP');
canvas.requestPointerLock = grant;
click('#play');
assert.equal(document.pointerLockElement, canvas, 'a mouse click can still opt back in');
window.dispatchEvent(new Event('blur'));
assert.equal($('#menu').hidden, false);
window.dispatchEvent(new Event('resize'));
await turns();
assert(sent.some(m => m.type === 'draw'), 'redraw when the held canvas changes size');

async function display(width, height, density, percent, expected, phone = false) {
  Object.assign(env, { innerWidth: width, innerHeight: height, devicePixelRatio: density });
  coarse.matches = phone;
  window.dispatchEvent(new Event('resize'));
  await turns();
  $('#settings').onclick();
  $('#resolution').value = String(percent);
  $('#resolution').oninput();
  const preview = $('#renderSize').textContent;
  $('#apply').onclick();
  const { ratio, renderScale } = await game.renderScale();
  assert.equal(renderScale, Math.max(1, percent / 100));
  const size = [width, height].map(points => Math.floor(Math.round(points * ratio) * Math.min(100, percent) / 100));
  assert.deepEqual(size, expected);
  assert.equal(preview, expected.join(' × '));
}
await display(1920, 1080, 1, 100, [1920, 1080]);
await display(3440, 1440, 1, 100, [2968, 1242]);
await display(3840, 2160, 1, 60, [1536, 864]);
await display(3840, 2160, 1, 150, [3840, 2160]);
await display(12000, 320, 1, 150, [8192, 218]);
await display(390, 844, 3, 100, [979, 2118], true);
await display(844, 390, 3, 100, [2118, 979], true);
await display(320, 180, 4, 100, [960, 540]);
await display(1280, 720, 2, 80, [2048, 1152]);
await display(1033, 613, 1, 75, [774, 459]);
await display(1280, 720, 2, 80, [2048, 1152]);

sent.length = 0;
click('#play', 'touch');
assert.equal(document.pointerLockElement, null);
const touch = $('#touch');
assert.equal(touch.hidden, false);
const point = (type, id, x, y, target = touch) =>
  dispatch(touch, type, target, { pointerType: 'touch', pointerId: id, clientX: x, clientY: y });
$('#stick').getBoundingClientRect = () => ({ width: 110, height: 110, left: 80, top: 350 });
point('pointerdown', 1, 135, 405);
point('pointermove', 1, 135, 326);
point('pointerdown', 2, 702, 350);
point('pointermove', 2, 724, 369);
assert(!devices().some(e => e.name === 'Button'), 'a look gesture cannot fire');
const contacts = devices().filter(e => e.name === 'Pointer').map(e => e[0]);
assert.deepEqual(contacts.map(p => p[4]), [0, 1, 2]);
assert.deepEqual(contacts[1].slice(0, 2), [662, 379]);
const edges = key => devices().filter(e => e.name === 'Key' && e[0] === key).map(e => e[1]);
for (const code of ['KeyW', 'KeyV', 'KeyL']) assert.deepEqual(edges(code), [true]);
for (const code of [
  'Space', 'KeyJ', 'KeyK', 'KeyQ', 'KeyC', 'KeyR', 'KeyX', 'KeyT',
  'KeyG', 'KeyF', 'KeyY',
]) {
  point('pointerdown', 3, 0, 0, $(code));
  point('pointerup', 3);
  assert.deepEqual(edges(code), [true, false], code);
}
point('pointercancel', 1);
point('pointerup', 2);
for (const code of ['KeyW', 'KeyV', 'KeyL']) assert.deepEqual(edges(code), [true, false]);
const actionEdges = action => devices().filter(e => e.name === 'Action' && e[0] === action).map(e => e[1]);
const panel = mode => {
  screenChanged('panel', mode);
  assert.equal($('#actions').hidden, mode !== 0);
  assert.equal($('#gear').hidden, mode !== 0);
  assert.equal($('#stick').hidden, mode !== 0);
  assert.equal($('#survey').hidden, mode > 1);
  assert.equal($('#retry').hidden, mode !== 3);
  assert.equal($('#runKeys').hidden, mode === 2);
};
panel(0);
for (const mode of [1, 0]) {
  point('pointerdown', 6, 0, 0, $('KeyM'));
  panel(mode);
  point('pointerup', 6);
}
assert.deepEqual(actionEdges('map'), [true, false, true, false]);
panel(3);
point('pointerdown', 7, 0, 0, $('Enter'));
point('pointerup', 7);
assert.deepEqual(actionEdges('retry'), [true, false]);
panel(0);

// Opening the shop releases all combat inputs, even a held look + fire.
sent.length = 0;
point('pointerdown', 1, 135, 405);
point('pointermove', 1, 135, 326);
point('pointerdown', 2, 0, 0, $('KeyJ'));
point('pointerdown', 3, 0, 0, $('KeyB'));
panel(2);
for (const code of ['KeyW', 'KeyV', 'KeyL', 'KeyJ', 'KeyB']) {
  assert.deepEqual(edges(code), [true, false], code);
}
const tap = (x, y) => {
  point('pointerdown', 8, x, y);
  point('pointerup', 8);
};
for (const [width, height, narrow] of [[812,375,false], [393,852,true], [1024,768,false]]) {
  sent.length = 0;
  env.innerWidth = width;
  env.innerHeight = height;
  const [w, h] = narrow ? [790,1340] : [1280,900];
  const k = Math.min(width/w, height/h);
  const hit = (x, y) => tap(width/2 + (x-w/2)*k, height/2 + (y-h/2)*k);
  tap(2, 2);
  hit(w/2, 120);
  screenChanged('tab', 0);
  hit(narrow ? 165 : 245, 185); // Already selected.
  assert.equal(devices().length, 0, 'dead space and current tab must be inert');
  const tab = i => hit(narrow ? 155 + i*234 : 240 + i*399, 185);
  const actions = ['one','two','three','four','five','six','seven','eight','nine'];
  for (const [i, action] of actions.entries()) {
    if (narrow) hit(220 + (i%2)*351, 345 + Math.floor(i/2)*155);
    else hit(242 + (i%3)*399, 341 + Math.floor(i/3)*147);
    assert.deepEqual(actionEdges(action), [true,false], 'Mods ' + action);
  }
  hit(narrow ? 574 : 220, narrow ? 885 : 711);
  hit(narrow ? 574 : 610, narrow ? 962 : 711);
  assert.deepEqual(edges('KeyF'), [true,false]);
  assert.deepEqual(edges('KeyG'), [true,false]);
  hit(narrow ? 595 : 1080, narrow ? 1050 : 715);
  assert.deepEqual(edges('KeyR'), [true, false]);
  tab(1);
  screenChanged('tab', 1);
  for (const [i, action] of actions.slice(0,8).entries()) {
    if (narrow) hit(214 + (i%2)*351, 380 + Math.floor(i/2)*194);
    else hit(183 + (i%4)*298, 410 + Math.floor(i/4)*238);
    assert.deepEqual(actionEdges(action), [true,false,true,false], 'Arsenal ' + action);
  }
  tab(2);
  screenChanged('tab', 2);
  tab(2);
  for (const [i, action] of actions.slice(0,3).entries()) {
    if (narrow) hit(395, 361 + i*255);
    else hit(241 + i*399, 467);
    assert.deepEqual(actionEdges(action), [true, false, true, false, true, false], action);
  }
  tab(0);
  screenChanged('tab', 0);
  tab(2);
  screenChanged('tab', 2);
  tab(1);
  screenChanged('tab', 1);
  tab(0);
  screenChanged('tab', 0);
  assert.deepEqual(edges('KeyE'), [true,false,true,false,true,false]);
  assert.deepEqual(edges('KeyQ'), [true,false,true,false,true,false]);
  assert.deepEqual(edges('KeyX'), []);
  hit(narrow ? 650 : 1140, 80);
  assert.deepEqual(edges('KeyB'), [true, false]);
  assert.equal(devices().length, 60, 'shop taps must not move, aim or fire');
}
// Closing before finger-up cannot leave a held key or a moving contact.
point('pointerdown', 8, 912, 64);
panel(2);
assert.equal(edges('KeyB').at(-1), true);
panel(0);
assert.equal(edges('KeyB').at(-1), false);
const count = devices().length;
point('pointermove', 8, 670, 380);
point('pointerup', 8);
assert.equal(devices().length, count);
sent.length = 0;
point('pointerdown', 4, 0, 0, $('KeyJ'));
point('pointerdown', 5, 0, 0, $('#touchPause'));
assert.equal(touch.hidden, true);
assert.deepEqual(edges('KeyJ'), [true, false]);
await turns();
showResults();
assert.equal(document.activeElement,$('#results'),'a jump at the finish must not activate a rematch');
await game.barrier();
await game.close();
assert(!worker.messages.some(m => m.type === 'failure' || m.error));
console.log('Passed held startup, mouse capture and retry, pause and resize, independent touch actions and both shop layouts.');

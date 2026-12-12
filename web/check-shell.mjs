// Run with Bun after a development build. Exercise the page, generated host
// and worker together using Exact's test GPU. check-inputs.mjs covers real
// WebAssembly separately without depending on a browser or a local server.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { compile, gameWorker, turns } from '../engine/game/web/tests/lifecycle-cases.mjs';
import page from '../page.mjs';

assert.deepEqual(page.start({}), { paused: false, entry: 0 });
assert.deepEqual(page.start({ paused: true, entry: 0xffffffff }), { paused: true, entry: 0xffffffff });

const read = name => readFileSync(new URL(name, import.meta.url), 'utf8');
const html = read('dist/index.html');
const { actions } = await import('./dist/schema.mjs');
const script = html.match(/<script type="module">([\s\S]*?)<\/script>/)[1];
const sent = [];
let worker;
class Worker {
  constructor() {
    worker = gameWorker(read('dist/worker.mjs'), {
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
    getBoundingClientRect: () => ({ left: 0, top: 0, width: 1280, height: 720 }),
  });
  elements.set(name, target);
  return target;
}
for (const [, id] of html.matchAll(/\bid="([^"]+)"/g)) create('#' + id);
for (const [, key] of html.matchAll(/\bdata-key="([^"]+)"/g)) create(key, key);
for (const name of ['#play span', '#help span', '#stick i']) create(name);
const $ = document.querySelector = name => elements.get(name);
const canvas = create('canvas');
canvas.transferControlToOffscreen = () => ({});
const lock = element => {
  document.pointerLockElement = element;
  document.dispatchEvent(new Event('pointerlockchange'));
};
const grant = () => lock(canvas);
canvas.requestPointerLock = grant;
document.exitPointerLock = () => lock(null);
const env = {
  actions, Worker, window, document, navigator: {}, innerWidth: 1280, innerHeight: 720,
  Math: Object.assign(Object.create(Math), { random: () => 0xffffffff / 2 ** 32 }),
  devicePixelRatio: 2, KeyboardEvent: PageEvent, PointerEvent: PageEvent,
  record: (type, fields) => ({ type, ...fields }),
  ResizeObserver: class { observe() {} disconnect() {} },
  matchMedia: () => new EventTarget(),
};
env.open = compile(read('dist/host.mjs'), env, 'open');
const screenChanged = compile(script, env, 'screenChanged');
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

assert.equal(sent[0].options.held, true);
assert.equal(sent[0].options.entry, 0xffffffff, 'send the full unsigned entry to the worker');
assert.equal(worker.submits(), 1, 'show the world before play');
assert.equal(worker.frames.size, 0, 'wait for capture before advancing');
assert.equal($('#play span').textContent, 'Play');
$('#help').onclick();
assert.equal($('#guide').hidden, false);
key('Escape');
assert.equal($('#guide').hidden, true);
click('#play');
assert.equal(document.pointerLockElement, canvas);
assert.equal($('#menu').hidden, true);
assert(!devices().some(e => e.name === 'Button'), 'the opening click cannot fire');
await game.barrier();
assert.equal(worker.frames.size, 1, 'the live clock schedules the next frame');
canvas.dispatchEvent(new PageEvent('keydown', { code: 'KeyW' }));
key('KeyP');
assert.equal(document.pointerLockElement, null);
assert.equal($('#menu').hidden, false);
assert(devices().some(e => e.name === 'Focus' && !e[0]), 'release held keys');
await game.barrier();
assert.equal(worker.frames.size, 0, 'pause must stop frame scheduling');
click('#play');
document.exitPointerLock();
assert.deepEqual(clocks(), ['live', 'held', 'live', 'held']);
canvas.requestPointerLock = () => Promise.reject(Error('denied'));
click('#play');
await turns();
assert.equal($('#status').hidden, false);
assert.equal($('#keyboard').hidden, false);
click('#keyboard');
assert.equal(document.pointerLockElement, null);
assert.equal($('#menu').hidden, true);
key('KeyP');
canvas.requestPointerLock = grant;
click('#play');
window.dispatchEvent(new Event('blur'));
assert.equal($('#menu').hidden, false);
window.dispatchEvent(new Event('resize'));
await turns();
assert(sent.some(m => m.type === 'draw'), 'redraw when the held canvas changes size');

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
  'Space', 'KeyJ', 'KeyK', 'KeyQ', 'KeyE', 'KeyC', 'KeyR', 'KeyX', 'KeyT',
  'KeyG', 'KeyF',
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
  assert.equal($('#stick').hidden, mode !== 0);
  assert.equal($('#survey').hidden, mode > 1);
  assert.equal($('#retry').hidden, mode !== 3);
  for (const n of [1,2,3]) assert.equal($('#pick' + n).hidden, mode !== 2);
};
panel(0);
for (const mode of [1, 0]) {
  point('pointerdown', 6, 0, 0, $('KeyM'));
  panel(mode);
  point('pointerup', 6);
}
assert.deepEqual(actionEdges('map'), [true, false, true, false]);
for (const [code, action] of [['Digit1','one'],['Digit2','two'],['Digit3','three'],['Enter','retry']]) {
  panel(code === 'Enter' ? 3 : 2);
  point('pointerdown', 7, 0, 0, $(code));
  point('pointerup', 7);
  assert.deepEqual(actionEdges(action), [true, false]);
  panel(0);
}
point('pointerdown', 4, 0, 0, $('KeyJ'));
point('pointerdown', 5, 0, 0, $('#touchPause'));
assert.equal(touch.hidden, true);
assert.deepEqual(edges('KeyJ'), [true, false, true, false]);
await turns();
await game.barrier();
await game.close();
assert(!worker.messages.some(m => m.type === 'failure' || m.error));
console.log('Passed held startup, mouse capture and retry, pause and resize, and independent touch actions.');

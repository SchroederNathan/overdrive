import assert from 'node:assert/strict';
import test from 'node:test';
import { SceneBudget } from './quality.mjs';

function play(max = 100, area = 2560 * 1440) {
  const budget = new SceneBudget(max, area);
  const changes = [];
  const run = (fps, seconds) => {
    // Exact reports whole frame intervals over at least half a second.
    const frames = Math.ceil(fps / 2);
    for (let i = 0; i < Math.floor(fps * seconds / frames); i++) {
      const next = budget.sample({ frames, fps });
      if (next !== undefined) changes.push(next);
    }
  };
  return { budget, changes, run };
}

test('unequal frame reports are weighted by the time spent drawing each one', () => {
  const { budget } = play();
  assert.equal(budget.sample({ frames: 30, fps: 60 }), undefined);
  // 50 frames in 1.125 s is below 46 fps. Averaging the rates would miss it.
  assert.equal(budget.sample({ frames: 20, fps: 32 }), 85);
});

test('a steady window and isolated long frames leave the scene at full resolution', () => {
  const { budget, changes, run } = play();
  run(60, 1);
  run(40, .5);
  run(60, 8);
  run(2, .5);
  run(60, 10);
  assert.equal(budget.percent, 100);
  assert.deepEqual(changes, []);
});

test('pressure cuts resolution quickly and the ceiling returns gradually', () => {
  const { budget, changes, run } = play(90);
  run(30, 1);
  assert(budget.percent <= 75);
  run(30, 2.5);
  assert(budget.percent >= 45 && budget.percent <= 60);
  const low = budget.percent;
  run(60, 3);
  assert.equal(budget.percent, low);
  run(60, 7);
  assert(budget.percent > low && budget.percent < 90);
  run(60, 60);
  assert.equal(budget.percent, 90);
  assert(changes.length <= 14);
});

test('small canvases retain a readable scene, and mild pressure must persist', () => {
  const { budget, changes, run } = play(100, 1280 * 720);
  run(52, 1);
  assert.equal(budget.percent, 100);
  run(52, 1);
  assert(budget.percent < 100);
  run(18, 15);
  assert.equal(budget.percent, 75);
  assert(changes.length <= 4);
  const small = play(60, 800 * 600);
  small.run(25, 30);
  assert.deepEqual(small.changes, []);
});

test('pause and tab switches discard partial windows and a failed recovery backs off', () => {
  const { budget, changes, run } = play();
  run(30, .5);
  budget.reset();
  run(30, .5);
  assert.deepEqual(changes, []);
  run(30, .5);
  const low = budget.percent;
  run(60, 7);
  assert.equal(budget.percent, low + 5);
  run(43, 2);
  assert(budget.percent <= low);
  const length = changes.length;
  run(60, 10);
  assert.equal(changes.length, length);
});

test('a menu or stalled frame cannot shorten the delay after a failed recovery', () => {
  for (const gap of [false, true]) {
    const { budget, run } = play();
    run(30, 1);
    run(60, 7);
    run(43, 2);
    const low = budget.percent;
    if (gap) run(2, .5);
    else budget.reset();
    run(60, 10);
    assert.equal(budget.percent, low);
    run(60, 11);
    assert(budget.percent > low);
  }
});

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

test('changing the preset never touches input, playback, the meter or bot skill', async () => {
  const { options, presets, presetName, pictureSettings, runnerSettings } = await import('./quality.mjs');
  const custom = options({ motion:0, fov:90, sensitivity:140, muted:1, master:55, music:40,
    hook:2, invert:1, meter:1, botSkill:2, smoothing:0 });
  assert.equal(presetName(custom), 'Balanced');
  assert.deepEqual(Object.keys(presets), ['Performance', 'Balanced', 'High', 'Ultra']);
  for (const [name, changes] of Object.entries(presets)) {
    const selected = { ...custom, ...changes };
    assert.equal(presetName(selected), name);
    for (const key of ['motion','fov','sensitivity','muted','master','music','hook','invert','meter','botSkill','smoothing']) {
      assert.equal(selected[key], custom[key], key);
    }
    assert.deepEqual(Object.values(runnerSettings(selected)), [90,changes.detail,changes.shadows,0,140,1,40,2,55,1]);
    assert.deepEqual(Object.values(pictureSettings(selected, 85)), [85,changes.adaptive,changes.lighting,changes.sky,changes.ink,changes.textures,0]);
    assert.equal(presetName({ ...selected, textures:1-selected.textures }), 'Custom');
    assert.deepEqual(options(selected), selected);
  }
});

test('legacy manual scales, reduced motion and invalid saved values migrate independently', async () => {
  const { options } = await import('./quality.mjs');
  assert.equal(options({resolution:85}).adaptive, 0);
  assert.equal(options({resolution:85, adaptive:1}).adaptive, 1);
  assert.equal(options(null, true).motion, 0);
  assert.equal(options({motion:100}, true).motion, 100);
  assert.equal(options().botSkill, 1);
  assert.deepEqual(options({ adaptive:'1', lighting:-1, master:53, sky:3, shadows:2, textures:false,
    resolution:102, minimum:44, refresh:99, botSkill:6, meter:'1', fov:null, unknown:2 }), options());
});

test('high refresh adapts only after observing it and recovers on a 60 Hz display', () => {
  const budget = new SceneBudget(100, 2560*1440, 70, true);
  const run = (fps, seconds) => {
    for (let i = 0; i < 2*seconds; i++) budget.sample({frames:fps/2, fps});
  };
  run(60, 10);
  assert.equal(budget.percent, 100);
  run(120, 2);
  run(90, 3);
  assert(budget.percent < 100, 'sustained slowdown should lower resolution on a fast panel');
  run(30, 4);
  assert.equal(budget.percent, 70);
  run(60, 42);
  assert.equal(budget.percent, 100);
  run(120, 2);
  const before = budget.percent;
  run(60, 10);
  assert.equal(budget.percent, before, 'a refresh cap should not trigger downscaling');
  budget.reset();
  run(60, 10);
  assert.equal(budget.percent, 100);
});

test('auto restores detail when a fast display settles at a lower refresh rate', () => {
  const budget = new SceneBudget(100, 2560 * 1440, 65, true);
  const run = (rate, seconds) => {
    for (let i = 0; i < 2 * seconds; i++) budget.sample({ frames:rate / 2, fps:rate });
  };
  for (const cap of [90, 80]) {
    run(120, 5);
    run(cap, 1);
    assert.equal(budget.target, 120, 'one slow window cannot lower the target');
    assert(budget.percent < 100);
    run(cap + 2, 1);
    assert.equal(budget.target, cap);
    assert(budget.percent > budget.floor);
    run(cap - 2, 30);
    assert.equal(budget.percent, 100);
  }
  run(120, 5);
  run(90, 1);
  run(102, 1);
  run(90, 1);
  assert.equal(budget.target, 120, 'irregular frame times are not a refresh limit');
  run(60, 1);
  assert.equal(budget.target, 60);
});

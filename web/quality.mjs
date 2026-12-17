// Quality changes never touch gameplay, controls, accessibility or sound.
// Match the current values so undoing a manual edit restores the preset.
export const presets = {
  Performance: { resolution:85, adaptive:1, minimum:55, refresh:1, detail:0, lighting:0, sky:0, ink:0, textures:0, shadows:0 },
  Balanced:    { resolution:100, adaptive:1, minimum:65, refresh:1, detail:1, lighting:1, sky:1, ink:1, textures:1, shadows:1 },
  High:        { resolution:100, adaptive:1, minimum:80, refresh:0, detail:2, lighting:2, sky:2, ink:2, textures:1, shadows:1 },
  Ultra:       { resolution:125, adaptive:0, minimum:80, refresh:0, detail:2, lighting:2, sky:2, ink:2, textures:1, shadows:1 },
};

export function presetName(values) {
  return Object.keys(presets).find(name =>
    Object.entries(presets[name]).every(([key, n]) => n === values[key] ||
      (!values.adaptive && (key === 'minimum' || key === 'refresh')))) ?? 'Custom';
}

const limits = {
  resolution:[60,150,5], minimum:[45,100,5], sensitivity:[25,200,5], motion:[0,100,10],
  fov:[60,96,2], music:[0,100,5], master:[0,100,5],
  detail:[0,2], hook:[0,2], lighting:[0,2], sky:[0,2], ink:[0,2], botSkill:[0,2],
};

export function options(saved, reducedMotion = false) {
  const values = { ...presets.Balanced, fov:78, motion:reducedMotion ? 0 : 100, sensitivity:100,
    invert:0, music:100, hook:0, master:100, muted:0, botSkill:1, smoothing:1, meter:0 };
  for (const key of Object.keys(values)) {
    const n = saved?.[key];
    const [min, max, step = 1] = limits[key] ?? [0,1];
    if (Number.isInteger(n) && n >= min && n <= max && (n - min) % step === 0) values[key] = n;
  }
  if (saved?.adaptive == null && values.resolution !== 100) values.adaptive = 0;
  return values;
}

// The two Exact messages have different lifetimes. Automatic scaling must
// never resend the player's controls or reconfigure a Practice match.
export function runnerSettings({ fov, detail, shadows, motion, sensitivity, invert, music, hook, master, muted }) {
  return { fov, detail, shadows, motion, sensitivity, invert, music, hook, master, muted };
}
export function pictureSettings({ adaptive, lighting, sky, ink, textures, smoothing }, scale) {
  return { scale, adaptive, lighting, sky, ink, textures, smoothing };
}

// Exact's worker counts submitted pictures. Only the 3D pass changes size,
// in five-point increments.
export class SceneBudget {
  constructor(ceiling, pixels, minimum = 45, highRefresh = false) {
    this.highRefresh = highRefresh;
    this.ceiling = this.percent = ceiling;
    // Avoid making a small window smaller. A manual limit always wins.
    this.floor = Math.min(ceiling, Math.max(45, minimum, 5 * Math.ceil(20 * Math.sqrt(960 * 540 / pixels))));
    this.raised = -Infinity;
    this.retry = 0;
    this.played = 0;
    this.reset();
  }

  reset() {
    this.target = 60;
    this.previousCap = 0;
    this.elapsed = this.frames = this.slow = this.steady = 0;
  }

  sample({ frames, fps }) {
    // Each report spans at least 500 ms. Discard a window stretched by a
    // long stall, and count only active play towards the recovery delay.
    const span = frames * 1000 / fps;
    if (!(fps >= 2.5 && span > 0 && span <= 900)) {
      this.reset();
      return;
    }
    this.played += span;
    this.elapsed += span;
    this.frames += frames;
    if (this.elapsed < 990) return;
    const rate = this.frames * 1000 / this.elapsed;
    this.elapsed = this.frames = 0;
    // A fast display can change cadence. Respond to an initial dip with
    // fewer pixels. If the rate stays close to the same lower refresh
    // after that, let detail recover instead of chasing the old target.
    if (this.highRefresh) {
      const cap = Math.abs(rate - 90) <= 2.5 ? 90 : Math.abs(rate - 80) <= 2.5 ? 80 : 0;
      if (rate >= 112) this.target = 120;
      else if (cap && cap === this.previousCap) this.target = cap;
      else if (rate >= 84 && this.target < 90) this.target = 90;
      else if (cap === 80 && this.target === 60) this.target = 80;
      else if (rate >= 56 && rate <= 64) this.target = 60;
      this.previousCap = cap;
    }
    const pace = rate * 60 / this.target;
    this.slow = pace < 55 ? this.slow + 1 : 0;
    this.steady = pace > 58 ? this.steady + 1 : 0;

    let next = this.percent;
    if (pace < 46 || this.slow >= 2) {
      // Pixel work follows area. Limit the jump if a single fight stalls.
      const step = 5 * Math.round(this.percent * (1 - Math.sqrt(pace / 60)) / 5);
      next = Math.max(this.floor, this.percent - Math.min(20, Math.max(5, step)));
      if (this.played - this.raised < 4000) this.retry = this.played + 20000;
    } else if (this.steady >= 5 && this.played >= this.retry && next < this.ceiling) {
      next = Math.min(this.ceiling, this.percent + 5);
      this.raised = this.played;
    }
    if (next === this.percent) return;
    this.steady = this.slow = 0;
    return this.percent = next;
  }
}

// Exact's worker counts submitted pictures. Only the 3D pass changes size,
// in five-point increments.
export class SceneBudget {
  constructor(ceiling, pixels) {
    this.ceiling = this.percent = ceiling;
    // Avoid making a small window smaller. A manual limit always wins.
    this.floor = Math.min(ceiling, Math.max(45, 5 * Math.ceil(20 * Math.sqrt(960 * 540 / pixels))));
    this.raised = -Infinity;
    this.retry = 0;
    this.played = 0;
    this.reset();
  }

  reset() {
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
    this.slow = rate < 55 ? this.slow + 1 : 0;
    this.steady = rate > 58 ? this.steady + 1 : 0;

    let next = this.percent;
    if (rate < 46 || this.slow >= 2) {
      // Pixel work follows area. Limit the jump if a single fight stalls.
      const step = 5 * Math.round(this.percent * (1 - Math.sqrt(rate / 60)) / 5);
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

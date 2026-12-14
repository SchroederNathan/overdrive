// Sample the game's changed frame publications, never the page's independent
// animation clock. Only the 3D pass changes size, in five-point increments.
export class SceneBudget {
  constructor(ceiling, pixels) {
    this.ceiling = this.percent = ceiling;
    // Avoid making a small window smaller. A manual limit always wins.
    this.floor = Math.min(ceiling, Math.max(45, 5 * Math.ceil(20 * Math.sqrt(960 * 540 / pixels))));
    this.raised = -Infinity;
    this.retry = 0;
    this.reset();
  }

  reset() {
    this.first = this.last = undefined;
    this.frames = this.slow = this.steady = 0;
  }

  sample(now) {
    if (this.last === undefined || now - this.last > 400) {
      this.reset();
      this.first = this.last = now;
      return;
    }
    this.last = now;
    this.frames++;
    const elapsed = now - this.first;
    if (elapsed < 990) return;
    const rate = this.frames * 1000 / elapsed;
    this.first = now;
    this.frames = 0;
    this.slow = rate < 55 ? this.slow + 1 : 0;
    this.steady = rate > 58 ? this.steady + 1 : 0;

    let next = this.percent;
    if (rate < 46 || this.slow >= 2) {
      // Pixel work follows area. Limit the jump if a single fight stalls.
      const step = 5 * Math.round(this.percent * (1 - Math.sqrt(rate / 60)) / 5);
      next = Math.max(this.floor, this.percent - Math.min(20, Math.max(5, step)));
      if (now - this.raised < 4000) this.retry = now + 20000;
    } else if (this.steady >= 5 && now >= this.retry && next < this.ceiling) {
      next = Math.min(this.ceiling, this.percent + 5);
      this.raised = now;
    }
    if (next === this.percent) return;
    this.steady = this.slow = 0;
    return this.percent = next;
  }
}

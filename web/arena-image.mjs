// Inspect the composited browser image. A connected socket or a submit in
// the worker alone can't tell us whether the player can actually see a map.
import assert from 'node:assert/strict';

export async function scene(page, png = undefined) {
  png ??= await page.screenshot({ scale: 'css' });
  const values = await page.evaluate(async data => {
    const image = new Image();
    image.src = 'data:image/png;base64,' + data;
    await image.decode();
    const canvas = document.createElement('canvas');
    canvas.width = 80;
    canvas.height = 40;
    const context = canvas.getContext('2d');
    // Crop the scores, controls and timer. Their animation cannot pass a
    // frozen scene. Spread the remaining samples across the whole view.
    context.drawImage(image, .12*image.width, .24*image.height, .76*image.width, .46*image.height, 0, 0, 80, 40);
    const pixels = context.getImageData(0, 0, 80, 40).data;
    return Array.from({length:3200}, (_, i) => (pixels[i*4]+pixels[i*4+1]+pixels[i*4+2])/3);
  }, png.toString('base64'));
  const mean = values.reduce((a,b) => a+b, 0) / values.length;
  const deviation = Math.sqrt(values.reduce((s,x) => s+(x-mean)**2, 0) / values.length);
  assert(mean > 24 && mean < 244 && deviation > 16, 'blank arena image. fix: check the first WebGPU scene');
  return values;
}

export function moved(before, after) {
  const changed = after.filter((x,i) => Math.abs(x-before[i]) > 12).length / after.length;
  assert(changed > .08, 'frozen arena image. fix: check the clock, focus and camera controls');
  return Math.round(changed * 100);
}

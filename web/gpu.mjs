// Run the production worker's encoder and its actual WGSL through Dawn.
// Only the canvas is substituted, with a texture we can read back.
import assert from 'node:assert/strict';
import { create, globals } from 'webgpu';

export async function offscreen(worker, module) {
  Object.assign(globalThis, globals);
  // Keep Dawn alive while its native callbacks are pending, even across a GC.
  const gpu = create([]);
  globalThis.navigator.gpu = gpu;
  const adapter = await gpu.requestAdapter();
  assert(adapter, 'WebGPU adapter unavailable. fix: use a machine with a supported GPU');
  const requiredFeatures = ['indirect-first-instance', 'texture-compression-astc', 'texture-compression-bc']
    .filter(f => adapter.features.has(f));
  const raw = await adapter.requestDevice({ requiredFeatures });
  const errors = [];
  // Capture the attachments actually allocated by the release worker. A
  // single-sampled resolve target is expected alongside these two textures.
  const width = 1600, height = 900;
  const attachments = new Set();
  const createTexture = raw.createTexture.bind(raw);
  raw.createTexture = descriptor => {
    const image = createTexture(descriptor);
    if (image.width === width && image.height === height && image.sampleCount === 4 &&
        (image.usage & GPUTextureUsage.RENDER_ATTACHMENT)) {
      attachments.add(image.format.startsWith('depth') ? 'depth' : 'color');
    }
    return image;
  };
  raw.addEventListener('uncapturederror', event => errors.push(event.error.message));
  const { wasm, pointer, device, draw } = worker.bindEncoder(raw, module);
  device.hold(true);
  wasm.set_capabilities?.(pointer, device.capabilities());
  const texture = raw.createTexture({
    size: [width, height], format: 'rgba8unorm',
    usage: GPUTextureUsage.COPY_SRC | GPUTextureUsage.COPY_DST | GPUTextureUsage.RENDER_ATTACHMENT,
  });
  const surface = { width, height, getContext: () => ({
    configure() {}, unconfigure() {}, getCurrentTexture: () => texture,
  }) };
  const times = [];
  let sequence = 0n, before;
  async function frame() {
    draw(++sequence, 0, 1);
    while (device.pending()) {
      for (const { body } of worker.decodeReplies(device.poll())) {
        if (['Fault', 'Refused', 'DeviceLost'].includes(body.name)) throw Error(JSON.stringify(body));
      }
      if (device.pending()) await device.settled();
    }
    await raw.queue.onSubmittedWorkDone();
    assert.deepEqual(errors, []);
    const now = performance.now();
    if (before !== undefined) times.push(now - before);
    before = now;
  }
  async function sample() {
    const buffer = raw.createBuffer({
      size: width * height * 4, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST,
    });
    const encoder = raw.createCommandEncoder();
    encoder.copyTextureToBuffer({ texture }, { buffer, bytesPerRow: 4 * width }, [width, height]);
    raw.queue.submit([encoder.finish()]);
    await buffer.mapAsync(GPUMapMode.READ);
    const rgba = new Uint8Array(buffer.getMappedRange());
    const colors = new Set();
    let fingerprint = 0;
    for (let i = 0; i < rgba.length; i += 4 * 113) {
      const rgb = (rgba[i] >> 4) * 256 + (rgba[i + 1] >> 4) * 16 + (rgba[i + 2] >> 4);
      colors.add(rgb);
      fingerprint = Math.imul(31, fingerprint) ^ rgb;
    }
    buffer.unmap();
    buffer.destroy();
    return { colors: colors.size, fingerprint };
  }
  let first;
  async function attach() {
    await device.attach(0, surface);
    await frame();
    assert.deepEqual(attachments, new Set(['color', 'depth']),
      'missing 4× color or depth attachment. fix: check web MSAA registration and resolve');
    first = await sample();
    assert(first.colors > 80, 'empty or low-detail first frame. fix: check scene upload and shaders');
    device.hold(false);
    before = performance.now();
  }
  async function close() {
    const last = await sample();
    assert(last.colors > 24 && last.fingerprint !== first.fingerprint, 'blank or frozen last frame. fix: check GPU submissions');
    times.sort((a, b) => a - b);
    if (times.length > 1) console.log('WebGPU offscreen, synchronized each frame', {
      width, height, frames: times.length,
      fps: (times.length * 1000 / times.reduce((a, b) => a + b, 0)).toFixed(1),
      p95ms: times[Math.floor(times.length * .95)].toFixed(2),
      aboveBudget: times.filter(t => t > 1000 / 60).length,
    });
    texture.destroy();
    device.free();
    raw.destroy();
    delete globalThis.navigator.gpu;
  }
  return { width, height, game: wasm, session: pointer, attach, frame, close };
}

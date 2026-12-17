// Run the production worker's encoder and its actual WGSL through Dawn.
// Only the canvas is substituted, with a texture we can read back.
import assert from 'node:assert/strict';
import { create, globals } from 'webgpu';

let instance, users = 0;

export async function offscreen(worker, module, inspectPasses = false, options = {}) {
  Object.assign(globalThis, globals);
  // Paired trials use separate devices. Keep their shared Dawn instance
  // alive through both queues' callbacks, even across a GC.
  const gpu = instance ??= create([]);
  users++;
  globalThis.navigator.gpu = gpu;
  const adapter = await gpu.requestAdapter();
  assert(adapter, 'WebGPU adapter unavailable. fix: use a machine with a supported GPU');
  const requiredFeatures = ['indirect-first-instance', 'texture-compression-astc', 'texture-compression-bc']
    .filter(f => adapter.features.has(f));
  if (options.timestamps) {
    assert(adapter.features.has('timestamp-query'), 'GPU timers unavailable. fix: disable TIMESTAMPS or use a supported adapter');
    requiredFeatures.push('timestamp-query');
  }
  const raw = await adapter.requestDevice({ requiredFeatures });
  const errors = [];
  const { width = 1600, height = 900, measure } = options;
  measure?.(raw);
  const passes = [];
  const inkPipelines = new Set();
  if (inspectPasses) {
    for (const name of ['createRenderPipeline', 'createRenderPipelineAsync']) {
      const createPipeline = raw[name].bind(raw);
      raw[name] = descriptor => {
        if (['outline', 'stroke'].includes(descriptor.fragment?.entryPoint)) {
          assert.equal(descriptor.primitive?.cullMode, 'back', 'reject the inside of the ink hull before shading');
          inkPipelines.add(descriptor.vertex.entryPoint);
        }
        return createPipeline(descriptor);
      };
    }
    // A previously full-size depth buffer can stay cached while the scene
    // shrinks. Check what is bound for each draw, not what was allocated.
    const views = new WeakMap();
    const createTexture = raw.createTexture.bind(raw);
    raw.createTexture = descriptor => {
      const image = createTexture(descriptor);
      const view = image.createView.bind(image);
      image.createView = (...args) => {
        const handle = view(...args);
        views.set(handle, [image.width, image.height, image.sampleCount]);
        return handle;
      };
      return image;
    };
    const command = raw.createCommandEncoder.bind(raw);
    raw.createCommandEncoder = (...args) => {
      const encoder = command(...args);
      const begin = encoder.beginRenderPass.bind(encoder);
      encoder.beginRenderPass = descriptor => {
        passes.push([views.get(descriptor.colorAttachments[0]?.view),
          views.get(descriptor.depthStencilAttachment?.view)]);
        return begin(descriptor);
      };
      return encoder;
    };
  }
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
  async function frame(scale = 100, phase = 1) {
    passes.length = 0;
    draw(++sequence, 0, phase);
    while (device.pending()) {
      for (const { body } of worker.decodeReplies(device.poll())) {
        if (['Fault', 'Refused', 'DeviceLost'].includes(body.name)) throw Error(JSON.stringify(body));
      }
      if (device.pending()) await device.settled();
    }
    await raw.queue.onSubmittedWorkDone();
    assert.deepEqual(errors, []);
    if (inspectPasses) {
      const scene = [Math.floor(width * scale / 100), Math.floor(height * scale / 100), 4];
      assert.deepEqual(passes.find(([, depth]) => depth), [scene, scene],
        'wrong scene color or depth. fix: check scene_scale and MSAA');
      assert.deepEqual(passes.at(-1), [[width, height, 1], undefined],
        'HUD did not use the presentation surface. fix: draw the overlay in post.hud');
    }
    const now = performance.now();
    if (before !== undefined) times.push(now - before);
    before = now;
  }
  async function sample(inspect) {
    const buffer = raw.createBuffer({
      size: width * height * 4, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST,
    });
    const encoder = raw.createCommandEncoder();
    encoder.copyTextureToBuffer({ texture }, { buffer, bytesPerRow: 4 * width }, [width, height]);
    raw.queue.submit([encoder.finish()]);
    await buffer.mapAsync(GPUMapMode.READ);
    const rgba = new Uint8Array(buffer.getMappedRange());
    inspect?.(rgba);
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
    first = await sample();
    assert(first.colors > 80, 'empty or low-detail first frame. fix: check scene upload and shaders');
    device.hold(false);
    before = performance.now();
  }
  async function close() {
    if (inspectPasses) assert.deepEqual(inkPipelines, new Set(['expand', 'expandKit']));
    const last = await sample();
    assert(last.colors > 24 && last.fingerprint !== first.fingerprint, 'blank or frozen last frame. fix: check GPU submissions');
    times.sort((a, b) => a - b);
    if (!options.quiet && !inspectPasses && !measure && times.length > 1) console.log('WebGPU offscreen, synchronized each frame', {
      width, height, frames: times.length,
      fps: (times.length * 1000 / times.reduce((a, b) => a + b, 0)).toFixed(1),
      p95ms: times[Math.floor(times.length * .95)].toFixed(2),
      aboveBudget: times.filter(t => t > 1000 / 60).length,
    });
    texture.destroy();
    device.free();
    raw.destroy();
    if (--users === 0) {
      delete globalThis.navigator.gpu;
      instance = undefined;
    }
  }
  return { width, height, game: wasm, session: pointer, attach, frame, sample, close };
}

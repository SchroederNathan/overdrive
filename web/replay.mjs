// Replay native input in WebAssembly. Select --movement or --defense for focused runs.
import { readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';

const options = process.argv.slice(2);
const dir = options.find(arg => !arg.startsWith('--')) ?? 'web/dist';
const smoke = options.includes('--gpu-smoke');
const arena = options.includes('--arena');
const movement = options.includes('--movement'), defense = options.includes('--defense');
assert([smoke, movement, defense, arena].filter(Boolean).length <= 1 && !(smoke && options.includes('--gpu')),
  'conflicting replay modes. fix: choose one of --gpu-smoke, --arena, --defense or --movement');
const useGpu = smoke || options.includes('--gpu');
const recordings = smoke ? ['startup'] : arena ? ['teams','free'] : movement ? ['assist', 'climb', 'circuit', 'punch', 'contact'] : defense ? [
  'retreat-none', 'retreat-mend', 'retreat-pacemaker', 'retreat-dynamo',
  'early-repair', 'failsafe-retry', 'survival-11', 'survival-23', 'survival-37',
] : ['victory'];
const worker = await import(resolve(dir, 'worker.mjs'));
const { argumentsShape, seed, encode } = worker;
const module = new WebAssembly.Module(readFileSync(join(dir, 'fixture.wasm')));
function arenaPins(base) {
  // The native practice test keeps three seconds of results in each recording.
  const retry = Number(readFileSync(base+'.script','utf8').match(/^(\d+) key Enter down$/m)?.[1]);
  assert(Number.isSafeInteger(retry) && retry > 4380,'fix: record a rematch after the final score');
  const end = retry - 180;
  const ticks = [1,180,446,590,1369,4200,end-1,end,retry,retry+1,retry+440];
  const revision=readFileSync('Cargo.toml','utf8').match(/^engine = "([a-f0-9]{40})"/m)[1];
  const bin=process.env.OVERSLOP_CAPTURE ?? join('target',revision,'debug/examples/capture');
  const log=spawnSync(bin,[320,180,ticks.at(-1),base+'.script','--at',ticks.join(',')],{
    stdio:['ignore','ignore','pipe'],encoding:'utf8',
  });
  assert.equal(log.status,0,'fix: build the native capture example and set OVERSLOP_CAPTURE to its path');
  const pins=new Map(Array.from(log.stderr.matchAll(/^tick (\d+) ([a-f0-9]{16})$/gm), m=>[+m[1],m[2]]));
  assert.deepEqual([...pins.keys()],ticks,'fix: check native capture output for missing checkpoints');
  return pins;
}
for (const name of recordings) {
  const base = join(arena?'video/crosswind':'target/pilot', name);
  const pins=arena?arenaPins(base):null;
  const [ticks, hash, runSeed = seed] = smoke ? [] : arena ? [...pins].at(-1) : readFileSync(base + '.hash', 'utf8').trim().split(' ');
  const gpu = useGpu ? await (await import('./gpu.mjs')).offscreen(worker, module, smoke) : null;
  const game = gpu?.game ?? new WebAssembly.Instance(module, {}).exports;
  const session = gpu?.session ?? game.session_new(1, 1n);
  const put = bytes => {
    const offset = game.allocate(session, bytes.length);
    new Uint8Array(game.memory.buffer, offset, bytes.length).set(bytes);
  };
  function call(method, ...args) {
    assert.equal(game[method](session, ...args), 0, method);
  }
  const args = encode({ paused: false, entry: 0 }, argumentsShape);
  const start = Buffer.alloc(args.length + 8);
  start.set(args);
  start.writeBigUInt64LE(BigInt(runSeed), args.length);
  put(start);
  call('make');
  call('devices_install');
  call('attach', 0, gpu?.width ?? 1280, gpu?.height ?? 720, 1);
  if (gpu) await gpu.attach();
  call('devices_focus', 1);
  if (smoke) {
    // Validate the actual shipped pipelines and read back a second, turned view.
    call('devices_lock', 1);
    call('devices_motion', 120, 0);
    call('advance', 1n);
    await gpu.frame();
    for (const scale of [75, 45, 100]) {
      put(encode({ at: game.next_tick(session), player: 0,
        kind: { name: 'Message', 0: { topic: 'picture', payload: [scale, 1] } } }, worker.input));
      call('input');
      call('advance', 1n);
      await gpu.frame(scale);
    }
    assert.equal(game.panicked(session), 0);
    await gpu.close();
    console.log('WebGPU startup, mouse input, 3D scaling and full-size HUD passed.');
    continue;
  }
  const events = readFileSync(base + '.script', 'utf8').trim().split('\n').map(line => line.split(' '));
  let i = 0;
  for (let t = 0; t < Number(ticks); t++) {
    while (i < events.length && Number(events[i][0]) === t) {
      const [, kind, code, state] = events[i++];
      switch (kind) {
        case 'lock': call('devices_lock', +(code === 'granted')); break;
        case 'motion': call('devices_motion', Number(code), Number(state)); break;
        case 'button': {
          const button = ['MouseLeft', 'MouseMiddle', 'MouseRight'].indexOf(code);
          assert(button >= 0);
          call('devices_button', button, +(state === 'down'));
          break;
        }
        case 'key':
          put(new TextEncoder().encode(code));
          call('devices_key', +(state === 'down'));
          break;
        default: throw Error(kind);
      }
    }
    call('advance', 1n);
    if (pins?.has(t+1)) {
      call('hash');
      const got=Buffer.from(game.memory.buffer,game.output(session),game.output_len(session)).toString();
      assert.equal(got,pins.get(t+1),name+' diverged at tick '+(t+1));
    }
    if (gpu) await gpu.frame();
    else if (!arena || pins.has(t+1)) {
      call('frame', 0, 1);
      assert(game.output_len(session) > 0);
    }
  }
  assert.equal(events.length, i);
  call('hash');
  const result = Buffer.from(game.memory.buffer, game.output(session), game.output_len(session)).toString();
  assert.equal(result, hash, name + ' diverged from the native pilot');
  assert.equal(game.panicked(session), 0);
  if (gpu) await gpu.close();
  else game.session_free(session);
  console.log(name, '· Native and web runs agree over', ticks, 'frames and', i, 'device events. Hash', result);
}

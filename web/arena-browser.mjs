// Mac browser checks run the same server as a local game, with default
// WebGPU settings. Never point test rooms or reconnects at a public host.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
import { chromium, chromiumSandboxArgs } from '../engine/tools/browser/launch.mjs';

const pw = createRequire(new URL('../engine/package.json', import.meta.url))('playwright-core');

export function launch(engine) {
  assert(['chromium','webkit'].includes(engine), 'fix: select chromium or webkit');
  return pw[engine].launch(engine === 'chromium' ? {
    executablePath:chromium({needs:['gpu']}).executable, chromiumSandbox:!chromiumSandboxArgs().length,
  } : {});
}

export async function local() {
  const env = {...process.env, OVERSLOP_ADDR:'127.0.0.1:0', OVERSLOP_DIST:resolve(process.env.OVERSLOP_DIST ?? 'web/dist')};
  delete env.OVERSLOP_ORIGIN;
  const server = spawn(env.OVERSLOP_SERVER ?? 'server/target/release/overslop-server', [], {
    env, stdio:['ignore','pipe','inherit'],
  });
  const stop = () => server.kill('SIGINT');
  try {
    const [line] = await Promise.race([once(server.stdout,'data'), once(server,'exit')]);
    const origin = String(line).match(/http:\/\/127\.0\.0\.1:\d+/)?.[0];
    assert(origin,'fix: build the game and the local server first');
    return {origin,stop};
  } catch (e) {
    stop();
    throw e;
  }
}

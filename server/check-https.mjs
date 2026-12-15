// Exercise the production nginx example entirely on loopback. Node 24.5+,
// nginx with http_ssl, OpenSSL 3+ and an existing delivery page are required.
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { createHash, X509Certificate } from 'node:crypto';
import { on, once } from 'node:events';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { setDefaultCACertificates } from 'node:tls';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';

const cwd = fileURLToPath(new URL('../', import.meta.url));
const nginx = process.env.OVERSLOP_NGINX ?? 'nginx';
const openssl = process.env.OVERSLOP_OPENSSL ?? 'openssl';
const scratch = mkdtempSync(join(tmpdir(), 'overslop-https-'));
const file = name => join(scratch, name);
const listen = createServer();
const sockets = [];
const children = [];
const signal = AbortSignal.timeout(60000);

function launch(command, args, env = {}) {
  const child = spawn(command, args, {
    cwd, stdio: ['ignore', 'pipe', 'inherit'], env: { ...process.env, ...env },
  });
  children.push(child);
  return child;
}

async function connect(origin, protocol) {
  const ws = new WebSocket(origin.replace('https:', 'wss:') + '/coop', {
    protocols: [protocol], headers: { Origin: origin },
  });
  sockets.push(ws);
  ws.binaryType = 'arraybuffer';
  const messages = on(ws, 'message', { signal });
  await Promise.race([once(ws, 'open', { signal }), once(ws, 'error', { signal }).then(([e]) => {
    throw e.error ?? Error('WebSocket upgrade failed. fix: check the proxy and Origin.');
  })]);
  assert.equal(ws.protocol, protocol);
  return {
    send: message => ws.send(JSON.stringify(message)),
    async next(type) {
      for (;;) {
        const { value, done } = await messages.next();
        if (done) break;
        const [event] = value;
        if (typeof event.data === 'string') {
          const value = JSON.parse(event.data);
          if (value.type === type) return value;
          assert(!['ended', 'error'].includes(value.type), value.reason);
        } else {
          const packet = Buffer.from(event.data);
          if (packet[0] === type) return packet;
        }
      }
      throw Error('room closed. fix: check the server log');
    },
  };
}

try {
  mkdirSync(file('logs'));
  execFileSync(openssl, [
    'req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-days', '1',
    '-subj', '/CN=127.0.0.1', '-addext', 'subjectAltName=IP:127.0.0.1',
    '-keyout', file('key.pem'), '-out', file('cert.pem'),
  ], {stdio: 'pipe'});
  setDefaultCACertificates([readFileSync(file('cert.pem'), 'utf8')]);
  listen.listen(0, '127.0.0.1');
  await once(listen, 'listening', { signal });
  const port = listen.address().port;
  const origin = 'https://127.0.0.1:' + port;
  const server = launch(process.env.OVERSLOP_SERVER ?? './duo', [], {
    OVERSLOP_ADDR: '127.0.0.1:0', OVERSLOP_ORIGIN: origin,
  });
  const [line] = await once(server.stdout, 'data', { signal });
  const backend = String(line).match(/listening on (127\.0\.0\.1:\d+)/)?.[1];
  assert(backend, 'no loopback listener. fix: run ./game ship first');
  const conf = readFileSync(join(cwd, 'server/nginx.conf'), 'utf8')
    .replace('listen 443 ssl', 'listen 127.0.0.1:' + port + ' ssl')
    .replace('/etc/letsencrypt/live/play.example.org/fullchain.pem', '"' + file('cert.pem') + '"')
    .replace('/etc/letsencrypt/live/play.example.org/privkey.pem', '"' + file('key.pem') + '"')
    .replace('server_name play.example.org', 'server_name 127.0.0.1')
    .replaceAll('127.0.0.1:8787', backend);
  writeFileSync(file('test.conf'), 'daemon off; master_process off; events {} http {\n' + conf + '\n}\n');
  const args = ['-p', scratch, '-c', file('test.conf')];
  await new Promise(resolve => listen.close(resolve));
  execFileSync(nginx, [...args, '-t']);
  const proxy = launch(nginx, args);
  let page;
  for (let n = 0; n < 100; n++) {
    try { page = await fetch(origin, { signal }); break; }
    catch (e) {
      if (e.cause?.code !== 'ECONNREFUSED' || proxy.exitCode !== null) throw e;
      await delay(20);
    }
  }
  assert.equal(page?.status, 200);
  assert.ok(page.headers.get('strict-transport-security'));
  const protocol = (await page.text()).match(/overslop-v1\.[0-9a-f]{16}/)?.[0];
  assert(protocol);
  const a = await connect(origin, protocol);
  a.send({ type: 'create' });
  const { invite } = await a.next('seat');
  const b = await connect(origin, protocol);
  b.send({ type: 'join', invite });
  assert.equal((await b.next('seat')).slot, 1);
  a.send({ type: 'ready' });
  b.send({ type: 'ready' });
  const [left, right] = await Promise.all([a.next(1), b.next(1)]);
  assert.deepEqual(left.subarray(6), right.subarray(6));
  for (let tick = 1; tick <= 60; tick++) {
    const [x, y] = await Promise.all([a.next(2), b.next(2)]);
    assert.deepEqual(x, y);
    assert.equal(x.readUInt32LE(5), tick);
  }
  a.send({ type: 'leave' });
  assert.equal((await b.next('ended')).reason, 'left');
  console.log('HTTPS page, WSS invitation, shared checkpoint, 60 identical frames and room closure passed.');
  if (process.argv.includes('--browsers')) {
    // Trust just this test's ephemeral public key in the two temporary profiles.
    const cert = new X509Certificate(readFileSync(file('cert.pem')));
    const spki = cert.publicKey.export({ format: 'der', type: 'spki' });
    const pin = createHash('sha256').update(spki).digest('base64');
    execFileSync(process.execPath, ['web/check-duo.mjs', '--loopback-tls', String(port), pin],
      { cwd, stdio: 'inherit', timeout: 150000 });
  }
} finally {
  if (listen.listening) listen.close();
  for (const ws of sockets) ws.close();
  for (const child of children.reverse()) {
    if (child.exitCode !== null || child.signalCode !== null || !child.pid) continue;
    const done = once(child, 'exit');
    child.kill('SIGTERM');
    await done;
  }
  rmSync(scratch, { recursive: true, force: true });
}

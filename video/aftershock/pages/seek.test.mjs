import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { trailer } from './ranges.mjs';

// Workerd attaches a known byte count to a stream. Check that contract in Node.
globalThis.FixedLengthStream = class extends TransformStream {
  constructor(length) {
    super({
      transform(bytes, controller) {
        length -= bytes.length;
        assert(length >= 0);
        controller.enqueue(bytes);
      },
      flush() { assert.equal(length, 0); },
    });
  }
};

const movie = 'https://overslop.nathanschroeder.dev/trailer/aftershock.mp4';
const data = Uint8Array.from({ length: 160 }, (_, i) => i);
const worker = trailer({ [new URL(movie).pathname]: data.length });
function serve(range, { method = 'GET', match, type = 'video/mp4', status = 200, noLength = false } = {}) {
  const headers = new Headers();
  if (range) headers.set('Range', range);
  if (match) headers.set('If-Range', match);
  const request = new Request(movie, { method, headers });
  const asset = new Response(method === 'HEAD' ? null : new ReadableStream({
    start(controller) {
      for (let i = 0; i < data.length; i += 13) controller.enqueue(data.slice(i, i + 13));
      controller.close();
    },
  }), { status, headers: { 'Content-Type': type, 'Content-Length': String(data.length), ETag: '"cut"' } });
  if (noLength) asset.headers.delete('Content-Length');
  return worker.fetch(request, { ASSETS: { fetch: async () => asset } });
}

test('only the two MP4s invoke the Pages function', () => {
  const routes = JSON.parse(readFileSync(new URL('_routes.json', import.meta.url)));
  assert.deepEqual(routes.include, ['/trailer/aftershock.mp4', '/trailer/aftershock-av1.mp4']);
  assert.deepEqual(routes.exclude, []);
});

test('Pages can omit Content-Length on an ASSETS read', async () => {
  const res = await serve('bytes=0-1', { noLength: true });
  assert.equal(res.status, 206);
  assert.equal(res.headers.get('Content-Range'), 'bytes 0-1/160');
  assert.deepEqual(new Uint8Array(await res.arrayBuffer()), data.slice(0, 2));
});

test('two-byte media probes, open ends, suffixes and seeks across chunk boundaries', async () => {
  for (const [range, start, end] of [
    ['0-1', 0, 1], ['79-79', 79, 79], ['11-93', 11, 93], ['13-', 13, 159],
    ['-7', 153, 159], ['-900', 0, 159], ['158-200', 158, 159], ['0-', 0, 159],
  ]) {
    const res = await serve('bytes=' + range, { match: '"cut"' });
    assert.equal(res.status, 206, range);
    assert.equal(res.headers.get('Content-Range'), `bytes ${start}-${end}/160`);
    assert.equal(res.headers.get('Content-Length'), String(end - start + 1));
    assert.equal(res.headers.get('Accept-Ranges'), 'bytes');
    assert.equal(res.headers.get('ETag'), '"cut"');
    assert.deepEqual(new Uint8Array(await res.arrayBuffer()), data.slice(start, end + 1));
  }
});

test('whole movies, other assets, stale validators and malformed requests pass through', async () => {
  for (const [range, options] of [
    [null], ['bytes=1-9,49-51'], ['bytes=-'], ['bytes=hello'], ['items=1-4'],
    ['bytes=3-9', { match: '"old"' }], ['bytes=0-1', { type: 'text/html' }],
  ]) {
    const res = await serve(range, options);
    assert.equal(res.status, 200);
    assert.deepEqual(new Uint8Array(await res.arrayBuffer()), data);
  }
  const head = await serve(null, { method: 'HEAD' });
  assert.equal(head.headers.get('Accept-Ranges'), 'bytes');
  assert.equal(head.body, null);
  assert.equal((await serve('bytes=1-2', { status: 404 })).status, 404);
});

test('unavailable bytes return the real file length and no payload', async () => {
  for (const range of ['160-', '9-7', '-0']) {
    const res = await serve('bytes=' + range);
    assert.equal(res.status, 416);
    assert.equal(res.headers.get('Content-Range'), 'bytes */160');
    assert.equal((await res.arrayBuffer()).byteLength, 0);
  }
});

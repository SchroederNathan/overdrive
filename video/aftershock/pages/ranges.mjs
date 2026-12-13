// Pages serves full static files even when a media player asks for a byte range.
// Keep one chunk at a time and cancel the upstream reader at the requested end.
function clip(body, start, end) {
  let offset = 0;
  return body.pipeThrough(new TransformStream({
    transform(chunk, out) {
      const first = Math.max(0, start - offset);
      const last = Math.min(chunk.length, end + 1 - offset);
      if (last > first) out.enqueue(chunk.subarray(first, last));
      offset += chunk.length;
      if (offset > end) out.terminate();
    },
  })).pipeThrough(new FixedLengthStream(end - start + 1));
}

// The Pages ASSETS binding can omit Content-Length. The build supplies exact
// sizes from the same movie files shipped in this deployment.
export function trailer(movieBytes) {
  return {
    async fetch(request, env) {
      const res = await env.ASSETS.fetch(request);
      const size = Number(res.headers.get('Content-Length')) || movieBytes[new URL(request.url).pathname];
      if (res.status !== 200 || res.headers.get('Content-Type') !== 'video/mp4' || !size) return res;

      const headers = new Headers(res.headers);
      headers.set('Accept-Ranges', 'bytes');
      const match = request.headers.get('If-Range');
      const range = /^bytes=(\d*)-(\d*)$/i.exec(request.headers.get('Range') ?? '');
      if (request.method !== 'GET' || (!range?.[1] && !range?.[2]) || (match && match !== headers.get('ETag'))) {
        return new Response(res.body, { headers });
      }

      const [, from, to] = range;
      const start = from ? Number(from) : Math.max(0, size - Number(to));
      const end = from && to ? Math.min(size - 1, Number(to)) : size - 1;
      if (start > end) {
        await res.body.cancel();
        headers.set('Content-Range', `bytes */${size}`);
        headers.delete('Content-Length');
        return new Response(null, { status: 416, headers });
      }
      headers.set('Content-Length', String(end - start + 1));
      headers.set('Content-Range', `bytes ${start}-${end}/${size}`);
      const body = start === 0 && end === size - 1 ? res.body : clip(res.body, start, end);
      return new Response(body, { status: 206, headers });
    },
  };
}

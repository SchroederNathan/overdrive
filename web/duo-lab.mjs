// Browser-only test helpers. Never bundled in the shipped game.
import { strict as assert } from 'node:assert';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';

export const sleep = ms => new Promise(done => setTimeout(done, ms));

// All timestamps use the observer's one monotonic clock.
export function offlineOverlap(sockets) {
  const end = Math.min(...sockets.map(s => s[1]?.opened));
  const start = Math.max(...sockets.map(s => s[0]?.closed));
  assert.ok(Number.isFinite(end - start) && end > start,
    'no full disconnect overlap. fix: repeat the simultaneous drop without other load');
  return end - start;
}

// Keep the binary game traffic in memory only. A closing socket may miss
// the tail of an epoch, so compare every observed prefix with the longest.
export function compareBroadcasts(tracks) {
  const sessions = tracks.map((packets, slot) => {
    const epochs = [];
    for (const data of packets) {
      if (data[0] === 1) {
        assert.equal(data[5], slot, 'wrong checkpoint seat');
        epochs.push({checkpoint:data, frames:[]});
      } else {
        const epoch = epochs.at(-1);
        assert.ok(epoch && data[0] === 2, 'expected a checkpoint before host frames');
        assert.equal(data.readUInt32LE(1), epoch.checkpoint.readUInt32LE(1), 'wrong frame epoch');
        epoch.frames.push(data);
      }
    }
    return epochs;
  });
  const epochs = sessions[0].length;
  assert.ok(epochs && sessions.every(s => s.length === epochs), 'missing checkpoint');
  let sharedFrames = 0;
  for (let i=0; i<epochs; i++) {
    const group = sessions.map(s => s[i]);
    const {checkpoint, frames} = group.reduce((a,b) => a.frames.length >= b.frames.length ? a : b);
    for (const row of group) {
      // The assigned seat at offset five is the sole private field.
      assert.ok(row.checkpoint.subarray(0,5).equals(checkpoint.subarray(0,5)) &&
        row.checkpoint.subarray(6).equals(checkpoint.subarray(6)), 'checkpoint bytes disagree');
      for (const [j, frame] of row.frames.entries()) {
        assert.ok(frame.equals(frames[j]), 'host frames disagree at tick ' + frame.readUInt32LE(5));
      }
    }
    sharedFrames += Math.min(...group.map(r => r.frames.length));
  }
  return {players:tracks.length, epochs, sharedFrames};
}

// Every measured browser frame must fall after the last pilot's warmup
// and before the first pilot's departure on the same loopback host.
export function verifyLoad(result, rooms, count, [start, end], duration) {
  const [ready, finished] = result.all_rooms_active_ms;
  assert.equal(result.rooms, rooms - 1);
  assert.equal(result.players_per_room, count);
  assert.equal(result.players, result.rooms * count);
  assert.equal(result.frames_verified, result.players * result.measured_ticks_per_room);
  assert.ok(result.digests_verified > 0);
  assert.ok(ready <= start && end <= finished && end - start >= duration * 0.99,
    'partial load during the render sample. fix: rerun without competing workloads');
  return {...result, browser_ms:[start,end], sharedMS:end - start};
}

// Capture only the host game's stereo worklet. Keeping the tap on the host
// keeps it alive across the guest's page reload. No microphone is involved.
export function gameSound() {
  const connect = AudioNode.prototype.connect;
  AudioNode.prototype.connect = function(target, ...args) {
    const result = connect.call(this,target,...args);
    if (this instanceof AudioWorkletNode && target === this.context.destination) {
      AudioNode.prototype.connect = connect;
      const dest = this.context.createMediaStreamDestination();
      connect.call(this, dest);
      const recorder = new MediaRecorder(dest.stream, {mimeType:'audio/webm;codecs=opus',audioBitsPerSecond:192000});
      const parts = [], changes = [];
      const note = () => changes.push([Date.now()/1000,this.context.state,this.context.currentTime]);
      recorder.ondataavailable = event => parts.push(event.data);
      this.context.addEventListener('statechange',note);
      note();
      recorder.start();
      window.finishSound = () => new Promise(done => {
        recorder.onstop = () => {
          const reader = new FileReader();
          reader.onload = () => done({ changes, data:reader.result.split(',')[1] });
          reader.readAsDataURL(new Blob(parts));
        };
        recorder.stop();
      });
    }
    return result;
  };
}

// Delay both directions of the application's own ordered connection.
// Keep the actual browser, native WebSocket, game code and host clock running.
export function delayedLink({ slot, delay }) {
  const pending = new Map();
  const samples = window.duoLatency = [];
  const stream = () => {
    const queue = [];
    let count = slot;
    function pump() {
      const now = performance.now();
      while (queue[0]?.at <= now) queue.shift().run();
      if (queue.length) setTimeout(pump, Math.max(1, queue[0].at - now));
    }
    return run => {
      const jitter = (++count * 17) % 31;
      queue.push({run, at: performance.now() + delay + jitter});
      if (queue.length === 1) pump();
    };
  };
  window.WebSocket = class extends WebSocket {
    #down = stream();
    #up = stream();
    set onmessage(handler) {
      super.onmessage = event => this.#down(() => {
        if (event.data instanceof ArrayBuffer) {
          const bytes = new DataView(event.data);
          const kind = bytes.getUint8(0);
          if (kind === 1 || kind === 5) pending.clear();
          if (kind === 2 || kind === 6) {
            const ack = bytes.getUint32(kind === 6 ? 5 + slot * 4 : 13 + slot * 18, true);
            const now = performance.now();
            for (const [seq, at] of pending) {
              if (seq > ack) break;
              pending.delete(seq);
              samples.push(now - at);
            }
          }
        }
        handler(event);
      });
    }
    set onclose(handler) {
      super.onclose = event => this.#down(() => handler(event));
    }
    send(value) {
      if (value[0] === 3) pending.set(new DataView(value.buffer, value.byteOffset).getUint32(5,true), performance.now());
      this.#up(() => { if (this.readyState === 1) super.send(value); });
    }
  };
}

// Start only after the invite has been removed.
// Capture the compositor's real timestamps for synchronizing the movies.
export async function record(page, output, slot) {
  assert.equal(await page.locator('#inviteLink').inputValue(), '');
  const dir = resolve(output, 'film', String(slot));
  mkdirSync(dir, {recursive:true});
  const client = await page.context().newCDPSession(page);
  const timestamps = [];
  client.on('Page.screencastFrame', ({data, sessionId, metadata}) => {
    client.send('Page.screencastFrameAck', {sessionId}).catch(() => {});
    writeFileSync(resolve(dir, timestamps.length + '.jpg'), Buffer.from(data, 'base64'));
    timestamps.push(metadata.timestamp);
  });
  await client.send('Page.startScreencast', {format:'jpeg', quality:90, everyNthFrame:1});
  return async () => {
    await client.send('Page.stopScreencast');
    await client.detach();
    writeFileSync(resolve(dir, 'times.json'), JSON.stringify(timestamps));
    if (slot===0) {
      const {changes, data} = await page.evaluate(()=>window.finishSound());
      writeFileSync(resolve(dir,'audio.webm'), Buffer.from(data,'base64'));
      writeFileSync(resolve(dir,'audio.json'), JSON.stringify(changes));
    }
    assert.ok(timestamps.length > 60, 'capture stalled. fix: check Chromium and the GPU');
  };
}

// Only for filming. Resolve the courier locations in a tick-zero checkpoint,
// then turn with normal arrow keys at the default sensitivity.
export function facing(snapshot, slot, count) {
  assert.equal(snapshot.readUInt32LE(6), 0);
  // At tick zero the optional movement and effect fields are all empty.
  // A four-byte Guests tag separates the host from the other runners.
  const runner = 1277, first = 3509, tag = first + runner;
  assert.equal(snapshot.length, 6103 + runner * (count - 2), 'checkpoint changed. fix: update the opening pose offsets');
  assert.equal(snapshot.readUInt32LE(tag), count - 2, 'guest roster changed. fix: check the recording format');
  const point = i => [0,4,8].map(delta => snapshot.readFloatLE(first + i*runner + (i ? 4 : 0) + delta));
  const origin = point(slot);
  const [x,y,z] = point(slot ? 0 : 1).map((n,i) => n-origin[i]);
  assert.ok(Math.hypot(x,y) > 1 && Math.hypot(x,y) < 3);
  return [Math.atan2(x,y), Math.atan2(z-.5,Math.hypot(x,y))];
}

export async function turn(p, [yaw,pitch]) {
  async function axis(angle,positive,negative) {
    const key = angle > 0 ? positive : negative;
    await p.keyboard.down(key);
    await sleep(Math.abs(angle) * 1000 / (60 * .0234375));
    await p.keyboard.up(key);
  }
  await Promise.all([axis(yaw,'ArrowRight','ArrowLeft'),axis(pitch,'ArrowUp','ArrowDown')]);
}

// Count actual canvas texture acquisitions in the game worker. The interval
// measures client frame production and excludes startup and the lobby.
export async function sampleFrames(page) {
  const worker = page.workers().find(w => w.url().includes('worker.mjs'));
  assert.ok(worker, 'missing renderer. fix: check worker startup');
  await worker.evaluate(() => {
    const get = GPUCanvasContext.prototype.getCurrentTexture;
    const times = [];
    GPUCanvasContext.prototype.getCurrentTexture = function() {
      const texture = get.call(this);
      times.push(performance.now());
      return texture;
    };
    self.endSample = () => {
      GPUCanvasContext.prototype.getCurrentTexture = get;
      return times;
    };
  });
  return async () => {
    const times = await worker.evaluate(() => self.endSample());
    const gaps = times.slice(1).map((t,i) => t-times[i]).sort((a,b) => a-b);
    assert.ok(gaps.length > 30, 'renderer stopped. fix: check the WebGPU log');
    const duration = (times.at(-1)-times[0])/1000;
    return { frames:times.length, seconds:+duration.toFixed(3), fps:+(gaps.length/duration).toFixed(2),
      p95GapMS:+gaps[Math.floor(.95*(gaps.length-1))].toFixed(2) };
  };
}

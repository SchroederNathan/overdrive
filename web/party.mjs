// Private invitations travel in the fragment. Only the admission message
// contains an invite or ticket. Neither appears in a WebSocket request URL.
const valid = value => typeof value === 'string' && /^[\w-]{32}$/.test(value);
const pair = xs => Array.isArray(xs) && xs.length === 2 && xs.every(x => typeof x === 'boolean');

export function arrival(location, history, ticket) {
  const invite = new URLSearchParams(location.hash?.slice(1)).get('join');
  if (valid(invite)) {
    history.replaceState(null, '', location.pathname + location.search);
    return { type: 'join', invite };
  }
  return valid(ticket) ? { type: 'resume', ticket } : null;
}

export class Party {
  constructor(io) {
    this.io = io;
    this.active = this.armed = this.live = false;
    this.generation = 0;
  }

  connect(hello) {
    if (this.active) return;
    this.active = true;
    this.epoch = 0;
    this.ticket = hello.ticket;
    this.attempts = 0;
    this.state = { status: 'connecting', connected: [false, false], ready: [false, false] };
    this.io.update(this.state);
    this.dial(hello);
  }

  dial(hello) {
    const generation = ++this.generation;
    const current = () => this.active && this.generation === generation;
    let s;
    try { s = this.socket = this.io.open(); }
    catch { return this.finish('offline'); }
    s.binaryType = 'arraybuffer';
    // A phone can lose its route without a WebSocket close. Keep just one
    // timer per socket. During a pause the host sends a heartbeat every 5 s.
    let received = false;
    const check = () => {
      if (!current()) return;
      if (!this.admitted || !received) return this.lost();
      received = false;
      this.io.timeout(check, this.live ? 2500 : 8000);
    };
    this.io.timeout(check, 8000);
    s.onopen = () => { if (current()) s.send(JSON.stringify(hello)); };
    s.onmessage = ({ data }) => {
      if (!current()) return;
      received = true;
      if (typeof data !== 'string') return this.packet(new Uint8Array(data));
      let message;
      try { message = JSON.parse(data); } catch { return this.finish('offline'); }
      if (!message || typeof message.type !== 'string') return this.finish('offline');
      if (message.type === 'error' && message.reason === 'occupied' && this.ticket) {
        return this.lost();
      }
      if (message.type === 'error' || message.type === 'ended') return this.finish(message.reason);
      if (message.type === 'seat') {
        if (this.admitted || !valid(message.ticket) || ![0,1].includes(message.slot) ||
            (message.invite !== undefined && !valid(message.invite))) return this.finish('offline');
        this.ticket = message.ticket;
        this.admitted = true;
        this.io.save(this.ticket);
        this.attempts = 0;
        this.state.slot = message.slot;
        this.state.invite = message.invite;
        if (this.armed) this.signal('ready');
        return;
      }
      if (!this.admitted) return this.finish('offline');
      if (message.type === 'heartbeat') return;
      const { connected, ready, playing } = message;
      if (message.type !== 'room' || !pair(connected) || !pair(ready) ||
          typeof playing !== 'boolean') return this.finish('offline');
      if (!playing) this.hold();
      if (connected.every(Boolean)) this.state.invite = null;
      this.state = { ...this.state, connected, ready, playing, status: 'room' };
      this.io.update(this.state);
    };
    s.onclose = () => { if (current()) this.lost(); };
  }

  packet(bytes) {
    if (!this.armed || !this.admitted) return;
    if (bytes.length < 5 || bytes.length > 32768) return this.lost();
    const epoch = new DataView(bytes.buffer, bytes.byteOffset).getUint32(1, true);
    if (bytes[0] === 1) {
      if (bytes.length <= 18 || bytes[5] !== this.state.slot || epoch === 0) return this.lost();
      if (epoch <= this.epoch) return;
      this.epoch = epoch;
    } else {
      if (bytes[0] !== 2 || (bytes.length !== 45 && bytes.length !== 53)) return this.lost();
      if (epoch !== this.epoch || !this.live) return;
    }
    const gen = this.generation;
    const failed = () => { if (gen === this.generation) this.lost(); };
    try { this.io.deliver(Array.from(bytes))?.catch?.(failed); }
    catch { return failed(); }
    if (!this.live) {
      this.live = true;
      this.io.clock(true);
    }
  }

  command(name, bytes) {
    if (!this.live || name !== 'command' || !this.admitted) return;
    const packet = Uint8Array.from(bytes);
    if (!((packet[0] === 3 && packet.length === 23) || (packet[0] === 4 && packet.length === 5))) return;
    if (new DataView(packet.buffer).getUint32(1, true) !== this.epoch) return;
    if (this.socket.bufferedAmount > 32768) return this.lost();
    if (this.socket.readyState === 1) this.socket.send(packet);
  }

  signal(type) {
    if (this.admitted && this.socket?.readyState === 1) this.socket.send(JSON.stringify({ type }));
  }
  ready() {
    this.armed = true;
    this.signal('ready');
    this.io.update(this.state);
  }
  hold() {
    if (this.live) this.io.clock(false);
    this.live = false;
  }
  pause() {
    this.armed = false;
    this.hold();
    this.signal('pause');
    this.io.update(this.state);
  }
  lost() {
    this.hold();
    this.admitted = false;
    const generation = ++this.generation;
    this.socket?.close();
    if (!this.ticket || ++this.attempts > 14) return this.finish('offline');
    this.state.status = 'reconnecting';
    this.io.update(this.state);
    this.io.later(() => {
      if (generation === this.generation) this.dial({ type: 'resume', ticket: this.ticket });
    }, Math.min(3000, 300 * 2 ** (this.attempts - 1)));
  }
  finish(reason) {
    this.hold();
    this.generation++;
    this.socket?.close();
    this.admitted = this.armed = false;
    this.ticket = null;
    this.io.save(null);
    this.state = { status: 'ended', reason, connected: [false, false], ready: [false, false] };
    this.io.update(this.state);
  }
  leave() {
    const open = this.admitted && this.socket?.readyState === 1 ? this.socket : null;
    this.signal('leave');
    this.active = false;
    if (open) this.socket = null;
    this.finish('left');
    if (!open) return;
    // Let the host end both seats before the page navigates away. A broken
    // route must not keep the user in a lobby they have already left.
    return new Promise(done => {
      open.onclose = done;
      this.io.timeout(() => {
        if (open.readyState < 2) open.close();
        done();
      }, 1500);
    });
  }
}

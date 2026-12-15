// Private invitations travel in the fragment. Only the host receives
// invitations. Neither invites nor tickets appear in a WebSocket request URL.
const valid = value => typeof value === 'string' && /^[\w-]{32}$/.test(value);
const flags = xs => Array.isArray(xs) && xs.length >= 1 && xs.length <= 4 && xs.every(x => typeof x === 'boolean');
const seat = value => Number.isInteger(value) && value >= 0 && value < 4;

function room(message, state) {
  const { connected, ready, playing, locked, invite } = message;
  if (message.type !== 'room' || !flags(connected) || !flags(ready) ||
      connected.length !== ready.length || state.slot >= connected.length ||
      connected.length < state.connected.length || !connected[state.slot] ||
      typeof playing !== 'boolean' || typeof locked !== 'boolean') return false;
  if (state.locked && (!locked || connected.length !== state.connected.length)) return false;
  if (locked && connected.length < 2 || playing && (!locked || !ready.every(Boolean)) ||
      ready.some((r,i) => r && !connected[i])) return false;
  return invite === undefined || (state.slot === 0 && !locked && connected.length < 4 && valid(invite));
}

export function arrival(location, history, ticket) {
  const invite = new URLSearchParams(location.hash?.slice(1)).get('join');
  if (valid(invite)) {
    history.replaceState(null, '', location.pathname + location.search);
    return { type: 'join', invite };
  }
  return valid(ticket) ? { type: 'resume', ticket } : null;
}

const names = ['Sol', 'Tide', 'Gale', 'Ember'];
const notes = {
  expired: 'This room timed out. Start a new squad.',
  left: 'A player left and the run ended.',
  busy: 'All rooms are busy. Try again shortly.',
  unavailable: 'This invite was used or has expired. Ask for a new link.',
  occupied: 'This spot is already in use.',
  offline: 'Can’t reach the co-op server. Check your connection or play solo.',
};

// A card describes a reservation from the server. Even an invite with one
// space left makes no claim on a character until the server admits it.
export function lobbyView(state, armed) {
  const { status, connected, ready, slot, locked } = state;
  const joining = status === 'invite', room = status === 'room';
  const count = connected.length, host = slot === 0;
  const missing = connected.findIndex(v => !v);
  const waiting = ready.filter((v,i) => i !== slot && !v).length;
  const invite = room && host && !locked && count < 4 && !armed ? state.invite : undefined;
  const cards = names.map((name, i) => ({
    name, you:i === slot, present:!!connected[i],
    status:!room && status !== 'reconnecting' ? '—'
      : i >= count ? (locked ? 'CLOSED' : 'OPEN')
      : !connected[i] ? 'AWAY' : ready[i] ? 'READY' : i === 0 ? 'HOST' : 'IN LOBBY',
  }));
  const canStart = joining || (room && !armed && count >= 2 && missing < 0 && (!host || locked || !waiting));
  const action = joining ? 'Join squad' : locked ? 'Resume'
    : host && count >= 2 ? 'Start with ' + count : 'Ready up';
  const message = status === 'ended' ? notes[state.reason] || 'The room closed. Start a new squad.'
    : status === 'connecting' ? 'Connecting…'
    : status === 'reconnecting' ? 'Connection lost. Rejoining…'
    : joining ? 'A friend invited you to the basin. Your courier is assigned when you join.'
    : missing >= 0 ? 'Waiting for ' + names[missing] + ' to reconnect…'
    : state.playing ? 'Entering the basin…'
    : armed ? (locked ? 'Waiting for the squad to resume…' : 'Waiting for the host to start…')
    : locked ? 'Run paused for the whole squad.'
    : !host ? 'You’re ' + names[slot] + '. Ready up when you’re set.'
    : count === 1 ? 'Send one link per friend. You’ll get a fresh link after each join.'
    : waiting ? 'Waiting for ' + waiting + (waiting === 1 ? ' player' : ' players') + ' to ready up.'
    : invite ? 'Start with ' + count + ' or invite another friend with this new link.'
    : 'Squad ready. Start the run!';
  return { action, cards, canStart, invite, message };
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
    this.state = { status: 'connecting', connected: [], ready: [] };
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
        if (this.admitted || !valid(message.ticket) || !seat(message.slot) ||
            (this.state.slot !== undefined && this.state.slot !== message.slot) ||
            (message.invite !== undefined && (message.slot !== 0 || this.state.locked || !valid(message.invite)))) return this.finish('offline');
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
      if (!room(message, this.state)) return this.finish('offline');
      const { connected, ready, playing, locked, invite } = message;
      if (!playing) this.hold();
      this.state = { ...this.state, connected, ready, playing, locked, invite, status: 'room' };
      this.io.update(this.state);
    };
    s.onclose = () => { if (current()) this.lost(); };
  }

  packet(bytes) {
    if (!this.armed || !this.admitted) return;
    if (bytes.length < 5 || bytes.length > 32768) return this.lost();
    const header = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    const epoch = header.getUint32(1, true);
    if (bytes[0] === 1) {
      if (bytes.length <= 18 || bytes[5] !== this.state.slot || epoch === 0) return this.lost();
      if (epoch <= this.epoch) return;
      if (!this.state.playing || !this.state.locked) return this.lost();
      this.epoch = epoch;
    } else {
      if (bytes[0] !== 2 || bytes.length < 13) return this.lost();
      if (epoch !== this.epoch || !this.live) return;
      const width = this.state.connected.length;
      const digest = header.getUint32(5, true) % 120 === 0 ? 8 : 0;
      if (header.getUint32(9, true) !== width || bytes.length !== 13 + 18 * width + digest) return this.lost();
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
    this.state = { ...this.state, status: 'reconnecting', invite: undefined, playing: false };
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
    this.state = { status: 'ended', reason, connected: [], ready: [] };
    this.io.update(this.state);
  }
  leave() {
    const open = this.admitted && this.socket?.readyState === 1 ? this.socket : null;
    this.signal('leave');
    this.active = false;
    if (open) this.socket = null;
    this.finish('left');
    if (!open) return;
    // Let the host end the room before the page navigates away. A broken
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

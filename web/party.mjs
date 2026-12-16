// Private invitations travel in the fragment. Only the host receives
// invitations. Neither invites nor tickets appear in a WebSocket request URL.
const valid = value => typeof value === 'string' && /^[\w-]{32}$/.test(value);
const competitive = mode => mode === 'teams' || mode === 'free';
const flags = (xs, limit) => Array.isArray(xs) && xs.length >= 1 && xs.length <= limit && xs.every(x => typeof x === 'boolean');
const seat = (value, mode) => Number.isInteger(value) && value >= 0 && value < (mode ? 8 : 4);
const compacted = (state, slot) => state.mode && !state.locked && slot > 0 && slot < state.slot;
export const lobbyName = name => typeof name === 'string' && name === name.trim() &&
  /^[A-Za-z0-9 _'-]{1,28}$/.test(name) && /[A-Za-z0-9]/.test(name);
export const lobbyLabel = label => !!label && typeof label.id === 'string' &&
  /^[A-F0-9]{16}$/.test(label.id) && lobbyName(label.name);

function room(message, state) {
  const { connected, ready, playing, locked, invite, mode, complete, listing, vacant } = message;
  const cap = mode ? 8 : 4;
  const slot = mode ? message.slot : state.slot;
  const locking = mode && locked && !state.locked;
  if (message.type !== 'room' || mode !== state.mode || !seat(slot, mode) ||
      !flags(connected, cap) || !flags(ready, cap) || connected.length !== ready.length ||
      !connected[slot] || typeof playing !== 'boolean' || typeof locked !== 'boolean') return false;
  // The host can omit disconnected seats when locking an arena roster.
  if ((slot !== state.slot && !(locking && compacted(state, slot))) ||
      (!locking && connected.length < state.connected.length) ||
      (state.locked && (!locked || connected.length !== state.connected.length))) return false;
  if (locked && connected.length < 2 || ready.some((r,i) => r && !connected[i])) return false;
  if (listing !== undefined) {
    if (!mode || state.public === false || !lobbyLabel(listing) || invite !== undefined ||
        (state.id && state.id !== listing.id) || (state.name && state.name !== listing.name) ||
        !flags(vacant,cap) || vacant.length !== connected.length ||
        vacant.some((v,i) => v && (locked || i === 0 || connected[i]))) return false;
  } else if (state.public || vacant !== undefined) return false;
  if (mode) {
    if (typeof complete !== 'boolean' || (playing && complete) || locked !== (playing || complete) ||
        (locked && mode === 'teams' && connected.length % 2) ||
        (playing && connected.some((on,i) => on && !ready[i]))) return false;
  } else if (playing && (!locked || !ready.every(Boolean))) return false;
  return invite === undefined || (slot === 0 && !locked && connected.length < cap && valid(invite));
}

export function arrival(location, history, ticket) {
  const params = new URLSearchParams(location.hash?.slice(1));
  for (const key of ['teams','free','join']) {
    const invite = params.get(key);
    if (!valid(invite)) continue;
    history.replaceState(null, '', location.pathname + location.search);
    return key === 'join' ? { type: 'join', invite } : { type: 'join', mode: key, invite };
  }
  return valid(ticket) ? { type: 'resume', ticket } : null;
}

const names = ['Sol', 'Tide', 'Gale', 'Ember', 'Mint', 'Dune', 'Iris', 'Rook'];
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
  if (state.mode) return arenaView(state,armed);
  const { status, connected, ready, slot, locked } = state;
  const joining = status === 'invite', room = status === 'room';
  const count = connected.length, host = slot === 0;
  const missing = connected.findIndex(v => !v);
  const waiting = ready.filter((v,i) => i !== slot && !v).length;
  const invite = room && host && !locked && count < 4 && !armed ? state.invite : undefined;
  const cards = names.slice(0,4).map((name, i) => ({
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

function arenaView(state, armed) {
  const { status, connected, ready, slot, locked, complete, mode, playing } = state;
  const teams = mode === 'teams', joining = status === 'invite', host = slot === 0;
  const count = connected.filter(Boolean).length;
  const even = !teams || count % 2 === 0;
  const waiting = connected.filter((on,i) => on && i !== slot && !ready[i]).length;
  const invite = !state.public && host && status === 'room' && !locked && !armed && connected.length < 8 ? state.invite : undefined;
  const cards = names.map((name,i) => ({
    name, you:i === slot, present:!!connected[i],
    ally:Number.isInteger(slot) ? (teams ? i % 2 === slot % 2 : i === slot) : undefined,
    status: i >= connected.length || state.vacant?.[i] ? (locked ? 'CLOSED' : 'OPEN')
      : !connected[i] ? 'AWAY' : playing ? 'LIVE' : ready[i] ? 'READY' : i ? 'IN LOBBY' : 'HOST',
  }));
  const canStart = joining || (status === 'room' && (playing ||
    (complete ? !ready[slot] : !armed && (!host || (even && !waiting && count > 1)))));
  const action = joining ? 'Join match' : complete ? (ready[slot] ? 'Voted' : 'Rematch') : playing ? 'Return to match'
    : !host ? 'Ready up' : teams && even ? 'Start ' + count/2 + 'v' + count/2 : 'Start match';
  const message = status === 'ended' ? ({
      offline:'Can’t reach the match server. Try again or practice offline.',
      name:'Choose a shorter lobby name using letters and numbers.',
      unavailable:state.public ? 'That lobby filled up or closed. Return to the server browser to find another.' : notes.unavailable,
      expired:'This match expired. Create a new room to play again.',
      left:'The host closed this lobby.',
    }[state.reason] || notes[state.reason] || 'The match closed.')
    : status === 'connecting' ? 'Connecting…'
    : status === 'reconnecting' ? 'Connection lost. Rejoining…'
    : joining ? 'You’re invited to Crosswind. Your seat is assigned when you join.'
    : complete ? 'Rematch votes   ' + ready.filter(Boolean).length + ' / ' + connected.length
    : playing ? 'The clock is running. Return to play or leave your seat.'
    : !connected[0] ? 'Waiting for the host to reconnect…'
    : armed ? (host ? 'Starting match…' : 'Ready · Waiting for the host to start…')
    : !host ? 'You’re ' + names[slot] + '. Ready up when you’re set.'
    : count === 1 && state.public ? 'Your lobby is in the server browser. Waiting for players…'
    : count === 1 ? 'Copy a new invitation for each friend. A link works once.'
    : !even && state.public ? 'Waiting for one more player to balance the teams.'
    : !even ? 'Teams must be even. Invite one more player for ' + (count+1)/2 + 'v' + (count+1)/2 + '.'
    : waiting ? 'Waiting for ' + waiting + (waiting === 1 ? ' player' : ' players') + ' to ready up.'
    : invite ? 'Start now or send the next link to another friend.' : 'Everyone is ready.';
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
    const mode = competitive(hello.type) ? hello.type : hello.mode;
    const listed = hello.type === 'resume' ? undefined : hello.type === 'host' || hello.type === 'enter';
    this.state = { status: 'connecting', connected: [], ready: [], mode, public:listed, id:hello.id, name:hello.name };
    this.io.update(this.state);
    this.dial(hello.type === 'join' ? {type:'join',invite:hello.invite}
      : hello.type === 'enter' ? {type:'enter',id:hello.id} : hello);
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
    let received = false, movedTo;
    const check = () => {
      if (!current()) return;
      if (!this.admitted || !received) return this.lost();
      received = false;
      this.io.timeout(check, this.live && !this.state.complete ? 2500 : 8000);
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
        const mode = message.mode;
        if (this.admitted || !valid(message.ticket) || !seat(message.slot, mode) ||
            (mode !== undefined && !competitive(mode)) ||
            (mode !== this.state.mode && !(hello.type === 'resume' && this.state.slot === undefined)) ||
            (this.state.slot !== undefined && this.state.slot !== message.slot && !compacted(this.state,message.slot)) ||
            (message.invite !== undefined && (this.state.public || message.slot !== 0 || this.state.locked || !valid(message.invite)))) return this.finish('offline');
        this.ticket = message.ticket;
        this.admitted = true;
        this.io.save(this.ticket);
        this.attempts = 0;
        this.state.mode = mode;
        if (compacted(this.state,message.slot)) movedTo = message.slot;
        else this.state.slot = message.slot;
        this.state.invite = message.invite;
        if (this.armed && !mode) this.signal('ready');
        return;
      }
      if (!this.admitted) return this.finish('offline');
      if (message.type === 'heartbeat') return;
      if (!room(message, this.state) || (movedTo !== undefined && movedTo !== message.slot)) return this.finish('offline');
      const { connected, ready, playing, locked, invite, complete, listing, vacant } = message;
      const slot = message.mode ? message.slot : this.state.slot;
      if (!playing && !complete) this.hold();
      if (message.mode && !playing && !ready[slot]) {
        // A roster update can cross a guest's ready click. Keep that vote
        // until pause, but never carry it into a rematch or retry a host start.
        if (locked || slot === 0) this.armed = false;
        else if (this.armed && this.state.status === 'reconnecting') this.signal('ready');
      }
      this.state = { ...this.state, slot, connected, ready, playing, locked, complete, invite, status: 'room',
        public: !!listing, id:listing?.id, name:listing?.name, listing, vacant };
      this.io.update(this.state);
    };
    s.onclose = () => { if (current()) this.lost(); };
  }

  packet(bytes) {
    const arena = !!this.state.mode;
    if (!this.admitted || (!this.armed && !arena)) return;
    if (bytes.length < 5 || bytes.length > 32768) return this.lost();
    const header = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    const epoch = header.getUint32(1, true);
    if (arena && (bytes.length < 600 || bytes.length > 4096)) return this.lost();
    if (bytes[0] === (arena ? 5 : 1)) {
      if (bytes.length <= 18 || bytes[5] !== this.state.slot || epoch === 0) return this.lost();
      if (epoch <= this.epoch) return;
      if (!this.state.locked || (!this.state.playing && !this.state.complete)) return this.lost();
      this.epoch = epoch;
    } else if (arena) {
      if (bytes[0] !== 6) return this.lost();
      if (epoch !== this.epoch || !this.live || this.state.complete) return;
    } else {
      if (bytes[0] !== 2 || bytes.length < 13) return this.lost();
      if (epoch !== this.epoch || !this.live) return;
      const width = this.state.connected.length;
      const digest = header.getUint32(5, true) % 120 === 0 ? 8 : 0;
      if (header.getUint32(9, true) !== width || bytes.length !== 13 + 18 * width + digest) return this.lost();
    }
    const gen = this.generation;
    const failed = () => { if (gen === this.generation) this.lost(); };
    try { this.io.deliver(Array.from(bytes), arena ? 'arena' : 'duo')?.catch?.(failed); }
    catch { return failed(); }
    if (!this.live) {
      this.live = true;
      this.io.clock(true);
    }
  }

  command(name, bytes) {
    if (!this.live || name !== 'command' || !this.admitted || this.state.complete) return;
    const packet = Uint8Array.from(bytes);
    const size = this.state.mode ? 31 : 23;
    if (!((packet[0] === 3 && packet.length === size) ||
          (!this.state.mode && packet[0] === 4 && packet.length === 5))) return;
    if (new DataView(packet.buffer).getUint32(1, true) !== this.epoch) return;
    if (this.socket.bufferedAmount > 32768) return this.lost();
    if (this.socket.readyState === 1) this.socket.send(packet);
  }

  signal(type) {
    if (this.admitted && this.socket?.readyState === 1) this.socket.send(JSON.stringify({ type }));
  }
  ready() {
    this.armed = true;
    if (!this.state.mode || !this.state.playing) this.signal('ready');
    this.io.update(this.state);
  }
  hold() {
    if (this.live) this.io.clock(false);
    this.live = false;
  }
  pause() {
    this.armed = false;
    if (this.state.mode && this.state.locked) {
      this.io.update(this.state);
      return;
    }
    this.hold();
    this.signal('pause');
    this.io.update(this.state);
  }
  visibility(hidden) {
    if (!this.active || !this.state.mode || !this.state.locked || !this.ticket) return;
    if (hidden && !this.away) {
      // Exact stops its worker in a hidden document. Never buffer a stream
      // of snapshots for a suspended game. Rejoin at the current match tick.
      this.away = true;
      this.generation++;
      this.admitted = false;
      this.hold();
      this.socket?.close();
      this.state = { ...this.state, status:'reconnecting', playing:false };
      this.io.update(this.state);
    } else if (!hidden && this.away) {
      this.away = false;
      this.dial({ type:'resume', ticket:this.ticket });
    }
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
  // A failed renderer can't drain another checkpoint. A reload of this
  // tab can use its existing ticket while the seat is still reserved.
  detach() {
    this.generation++;
    this.active = this.admitted = this.armed = this.live = this.away = false;
    this.socket?.close();
  }
  finish(reason) {
    this.hold();
    this.generation++;
    this.socket?.close();
    this.admitted = this.armed = false;
    this.ticket = null;
    this.io.save(null);
    this.away = false;
    this.state = { status: 'ended', reason, mode: this.state.mode, public:this.state.public, connected: [], ready: [] };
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

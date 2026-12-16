//! State updates every other tick. Only the unacknowledged local inputs run
//! again on receipt. A remote player never predicts the result of a hit.
use super::{Difficulty, Fighter, Match, Mode, Pilot, COUNTDOWN, DRAW, LIMIT, MAX};
use crate::{controls::button, coop::Squad, online, Runner, State};
use exact_game_core::{
    data::{self, Seq},
    Data, Input, Player, Publication, World,
};
use exact_game_net::{Controls, Sample, WINDOW};

pub const RECEIVE: Publication<Seq<u8, 4096>> = Publication::named("arena");
pub const JOIN: u8 = 5;
pub const UPDATE: u8 = 6;

pub fn actions() -> u32 {
    [
        "fire", "grapple", "jump", "sprint", "tactical", "slide", "dodge", "cycle", "reload",
    ]
    .into_iter()
    .map(button)
    .fold(0, |a, b| a | b)
}

#[derive(Clone, Copy, Data)]
struct Seat {
    slot: u8,
    m: Match,
}

#[derive(Clone, Copy, Data)]
pub struct Broadcast {
    pub acks: [u32; MAX],
    pub m: Match,
    pub receipt: u64,
}

pub fn join(epoch: u32, slot: usize, m: &Match) -> Vec<u8> {
    online::packet(
        JOIN,
        epoch,
        &data::encode(&Seat {
            slot: slot as u8,
            m: *m,
        }),
    )
}

pub fn update(epoch: u32, ack: [u32; MAX], m: &Match, receipt: u64) -> Vec<u8> {
    online::packet(
        UPDATE,
        epoch,
        &data::encode(&Broadcast {
            acks: ack,
            m: *m,
            receipt,
        }),
    )
}

/// Echo only the last accepted host snapshot. No position or timestamp
/// travels in the input direction. Zero means no snapshot is available yet.
pub fn command(epoch: u32, sample: Sample, receipt: u64) -> Vec<u8> {
    let mut bytes = online::packet(online::INPUT, epoch, &data::encode(&sample));
    bytes.extend(receipt.to_le_bytes());
    bytes
}

fn valid(m: &Match) -> bool {
    let n = m.count as usize;
    (2..=MAX).contains(&n)
        && (m.mode == Mode::FreeForAll || n % 2 == 0)
        && m.tick <= LIMIT + 7200
        && m.winner.is_none_or(|w| w == DRAW || w < m.count)
        && m.feed
            .iter()
            .all(|t| t.killer < m.count && t.victim < m.count && t.tick <= m.tick)
        && m.roster().iter().all(|p| {
            p.hp <= 100
                && p.last_from < m.count
                && p.reload <= 104
                && p.pawn.pos.length_squared() <= 3600.
                && p.pawn.vel.length_squared() <= 1200.
                && p.pawn.yaw.abs() <= 6.29
                && p.pawn.pitch.abs() < 1.55
                && p.pawn.stride.is_finite()
                && p.pawn.hook.is_none_or(|h| h.length_squared() < 3600.)
                && p.target.length_squared() < 25000.
                && p.kills <= 1000
                && p.deaths <= 1000
                && p.ammo[0] <= 24
                && p.ammo[1] <= 16
        })
}

#[derive(Clone, Copy, PartialEq, Debug, Data)]
pub struct Session {
    pub live: Match,
    pub slot: u8,
    epoch: u32,
    last: u32,
    sent: u32,
    received: u32,
    receipt: u64,
    queue: [Controls; WINDOW],
    deferred: Controls,
    pilots: [Pilot; MAX],
    pub board: bool,
    pub difficulty: Difficulty,
}

impl Session {
    pub fn practice(mode: Mode) -> Self {
        Self::new(Match::new(mode, MAX).expect("full practice roster"), 0, 0)
    }
    pub fn local(&self) -> bool {
        self.epoch == 0
    }

    fn new(live: Match, slot: u8, epoch: u32) -> Self {
        Self {
            live,
            slot,
            epoch,
            last: live.tick,
            sent: 0,
            received: 0,
            receipt: 0,
            queue: Default::default(),
            deferred: Default::default(),
            pilots: Default::default(),
            board: false,
            difficulty: Difficulty::default(),
        }
    }
    // The optional second byte is meaningful only on a local practice page.
    fn practice_options(bytes: &[u8]) -> Option<(Mode, Difficulty)> {
        let (game, level) = bytes.split_first()?;
        let mode = match game {
            0 => Mode::Teams,
            1 => Mode::FreeForAll,
            _ => return None,
        };
        let difficulty = match level {
            [0] => Difficulty::Relaxed,
            [] | [1] => Difficulty::Standard,
            [2] => Difficulty::Veteran,
            _ => return None,
        };
        Some((mode, difficulty))
    }

    fn start(bytes: &[u8]) -> Option<Self> {
        match bytes {
            [0 | 1, ..] => {
                let (mode, difficulty) = Self::practice_options(bytes)?;
                Some(Self {
                    difficulty,
                    ..Self::practice(mode)
                })
            }
            [JOIN, ..] => {
                let (epoch, raw) = online::unpack(bytes)?;
                let Seat { slot, m } = data::decode::<Seat>(raw).ok()?;
                (epoch > 0 && slot < m.count && valid(&m) && m.present(slot as usize))
                    .then(|| Self::new(m, slot, epoch))
            }
            _ => None,
        }
    }
    fn receive(&mut self, bytes: &[u8]) {
        if self.local() {
            if let Some((mode, difficulty)) = Self::practice_options(bytes) {
                if mode == self.live.mode && self.difficulty != difficulty {
                    self.difficulty = difficulty;
                    self.pilots = Default::default();
                }
            }
            return;
        }
        if let Some(next) = Self::start(bytes) {
            if next.epoch > self.epoch
                && self.slot == next.slot
                && self.live.mode == next.live.mode
                && self.live.count == next.live.count
            {
                *self = next;
            }
            return;
        }
        let Some((epoch, raw)) = online::unpack(bytes) else {
            return;
        };
        if self.live.winner.is_some() || epoch != self.epoch || bytes[0] != UPDATE {
            return;
        }
        let Ok(Broadcast {
            acks,
            mut m,
            receipt,
        }) = data::decode::<Broadcast>(raw)
        else {
            return;
        };
        let i = self.slot as usize;
        let ack = acks[i];
        if !(self.received..=self.sent).contains(&ack)
            || m.tick <= self.last
            || m.mode != self.live.mode
            || m.count != self.live.count
            || !valid(&m)
            || !m.present(i)
        {
            return;
        }
        self.last = m.tick;
        self.receipt = receipt;
        self.received = ack;
        for seq in ack..self.sent {
            predict(&mut m, i, self.queue[seq as usize % WINDOW]);
        }
        self.live = m;
    }
    fn submit(&mut self, mut c: Controls) -> Option<Vec<u8>> {
        c.held &= actions();
        c.pressed = (c.pressed | self.deferred.pressed) & actions();
        for (v, prev) in c.look.iter_mut().zip(self.deferred.look) {
            *v = v.saturating_add(prev);
        }
        if (self.sent - self.received) as usize >= WINDOW {
            self.deferred = c;
            return None;
        }
        self.deferred = Controls::default();
        self.queue[self.sent as usize % WINDOW] = c;
        self.sent = self.sent.checked_add(1)?;
        predict(&mut self.live, self.slot as usize, c);
        Some(command(
            self.epoch,
            Sample {
                sequence: self.sent,
                controls: c,
            },
            self.receipt,
        ))
    }
}

fn predict(m: &mut Match, i: usize, c: Controls) {
    if m.winner.is_some() {
        return;
    }
    m.tick += 1;
    let p = &mut m.players[i];
    if m.tick <= COUNTDOWN {
        p.pawn.turn(c);
    } else if p.active() {
        p.advance(c);
    }
}

impl Fighter {
    pub(crate) fn runner(self) -> Runner {
        let p = self.pawn;
        let mut r = Runner::default();
        r.body.x = p.pos.x;
        r.body.y = p.pos.y;
        r.body.z = p.pos.z;
        r.body.vx = p.vel.x;
        r.body.vy = p.vel.y;
        r.body.vz = p.vel.z;
        r.body.grounded = p.grounded;
        r.body.tether = p.hook.map(|v| [v.x, v.y, v.z]);
        r.body.reach = if p.hook.is_some() { 18 } else { 0 };
        if let Some(target) = r.body.tether {
            r.body.cast_at = target;
        }
        r.body.height = p.eye().z - p.pos.z;
        r.body.dodge_cooldown = p.dash;
        r.body.fov = (r.body.speed() - 10.).clamp(0., 18.) * 0.006;
        r.yaw = p.yaw;
        r.pitch = p.pitch;
        r.walk = if p.grounded {
            (r.body.speed() / 8.).min(1.)
        } else {
            0.
        };
        r.stride = p.stride;
        r.ammo = self.ammo[self.alt as usize].into();
        r.weapon = self.alt as u32;
        r.tier[1] = 1;
        r.health = self.hp.into();
        r.kills = self.kills.into();
        r.shots = self.shots.into();
        r.flash = self.flash.into();
        r.hit_age = self.hit.into();
        r.hurt = self.hurt.into();
        r.reload = self.reload.into();
        r
    }
}

pub(crate) fn play(w: &mut World, input: &Input) -> Option<online::Update> {
    let player = input.player(Player(0));
    let mut entity = w.query::<&Session>().iter().next().map(|(e, _)| e);
    if entity.is_none() && w.try_resource::<online::Online>()?.live().is_some() {
        return None;
    }
    for msg in input.messages().iter().filter(|m| m.topic == "arena") {
        let Ok(bytes) = msg.value::<Vec<u8>>() else {
            continue;
        };
        if let Some(id) = entity {
            w.require_mut::<Session>(id).receive(&bytes);
        } else if let Some(next) = Session::start(&bytes) {
            entity = Some(w.spawn((next,)));
        }
    }
    if entity.is_none() && (player.pressed("scrim") || player.pressed("rumble")) {
        let mode = if player.pressed("rumble") {
            Mode::FreeForAll
        } else {
            Mode::Teams
        };
        entity = Some(w.spawn((Session::practice(mode),)));
    }
    let mut session = w.require_mut::<Session>(entity?);
    let mut s = w.resource_mut::<State>();
    s.preferences_input(input);
    let c = Squad::capture(input, &s);
    let i = session.slot as usize;
    if session.local() {
        if session.live.winner.is_some() && player.pressed("retry") {
            *session = Session {
                difficulty: session.difficulty,
                ..Session::practice(session.live.mode)
            };
        }
        let Session {
            live,
            pilots,
            difficulty,
            ..
        } = &mut *session;
        let controls = std::array::from_fn(|j| {
            if j == i && !player.held("demo") {
                pilots[j] = Pilot::default();
                c
            } else {
                pilots[j].input_at(live, j, *difficulty)
            }
        });
        session.live.step(controls);
    } else if session.live.winner.is_none() {
        let Some(bytes) = session.submit(c) else {
            s.events = 0;
            return Some(online::Update::Waiting);
        };
        w.emit("command", bytes);
    }
    session.board = player.held("map") || player.held("standings");
    let m = &session.live;
    let me = m.players[i];
    let mut runner = me.runner();
    runner.prefs = s.prefs;
    let shot = runner.shots > s.shots && runner.flash == 0;
    let hit = runner.hit_age < s.hit_age && runner.hit_age < 5;
    if runner.hurt < s.hurt && runner.health > 0 {
        runner.events |= 1 << 9;
    }
    if runner.kills > s.kills {
        runner.events |= 1 << 7;
    }
    if runner.health > s.health && s.health != 0 {
        runner.events |= 1 << 6;
    }
    if runner.body.tether.is_some() && s.body.tether.is_none() {
        runner.events |= 1 << 4;
    }
    if !runner.body.grounded && s.body.grounded && runner.body.vz > 2. {
        runner.events |= 1;
    }
    if runner.body.grounded && !s.body.grounded {
        runner.events |= 1 << 2;
    }
    if runner.body.grounded && runner.stride < s.stride {
        runner.events |= 1 << 14;
    }
    if runner.body.dodge_cooldown > s.body.dodge_cooldown {
        runner.events |= 1 << 1;
    }
    if runner.weapon == 1 && shot {
        runner.events |= 1 << 15;
    }
    if m.tick == COUNTDOWN {
        runner.events |= 1 << 10;
    }
    *s = State {
        runner,
        time: m.tick,
        round_age: m.tick.max(24),
        ..State::default()
    };
    Some(online::Update::Played {
        shot: shot && !me.alt,
        hit,
    })
}

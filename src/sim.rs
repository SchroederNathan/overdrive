//! The endless arena. The director, player, build and transient effects all survive a save.
use crate::{
    arena,
    controls::Pad,
    enemies::Horde,
    motion::{Control, Motion},
    world,
};
use exact_game_core::{
    math::{sin_cos, sqrt},
    Data, Input, Player,
};
use exact_game_input::{AxisConfig, Bindings, Composite, POINTER_MOTION};
use std::f32::consts::{PI, TAU};

const NEVER: u32 = 999;
pub(crate) const FALL_IMPACT: u32 = 52;
pub(crate) const FALL_END: u32 = 156;
const MAX_PITCH: f32 = 89. * PI / 180.;
pub use crate::arsenal::NAMES;
use crate::arsenal::{FANG, STOCK};
#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Effect {
    pub pos: [f32; 3],
    pub age: u32,
    pub kind: u8,
    pub element: u8,
    pub amount: u32,
}
impl Default for Effect {
    fn default() -> Self {
        Self {
            pos: [0.; 3],
            age: NEVER,
            kind: 0,
            element: 0,
            amount: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct State {
    pub time: u32,
    pub seed: u32,
    pub wave: u32,
    pub round_age: u32,
    pub horde: Horde,
    pub gate: u32,
    pub entry: u32,
    pub wait: u32,
    pub runner: Runner,
}

/// The body, build and transient effects that belong to one player.
#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Runner {
    pub body: Motion,
    pub drive: crate::drive::Drive,
    pub yaw: f32,
    pub pitch: f32,
    pub sway_x: f32,
    pub sway_y: f32,
    pub walk: f32,
    pub stride: f32,
    pub ammo: u32,
    pub shots: u32,
    pub flash: u32,
    pub arc: [Option<[f32; 3]>; 3],
    pub reload: u32,
    pub inspect: u32,
    pub gloves: u32,
    pub punch: u8,
    pub(crate) punch_buffer: u8,
    pub recovery: u32,
    pub(crate) queued_reload: bool,
    pub hits: u32,
    pub hit_age: u32,
    pub health: u32,
    pub hurt: u32,
    pub kills: u32,
    pub choosing: bool,
    pub shop: crate::build::Shop,
    pub credits: u32,
    pub earned: u32,
    pub round_pay: u32,
    pub power: u32,
    pub power_tier: [u32; 4],
    pub cast: crate::powers::Cast,
    pub barrier: u32,
    pub overclock: u32,
    pub defense: crate::build::defense::Defense,
    pub(crate) revive: bool,
    pub(crate) wounded: bool,
    pub(crate) hot_swap: u32,
    pub(crate) swap_lock: u32,
    pub(crate) arc_lock: u32,
    pub(crate) slam_lock: u32,
    pub(crate) trail_lock: u32,
    pub(crate) vault_lock: u32,
    pub return_at: [f32; 5],
    pub paused: bool,
    pub prefs: crate::preferences::Preferences,
    pub options: crate::preferences::OptionsMenu,
    pub map: bool,
    pub perks: u32,
    pub weapon: u32,
    pub inventory: u32,
    stock: [u32; 8],
    pub tier: [u32; 8],
    cooldown: u32,
    reload_ticks: u32,
    pub effects: [Effect; 32],
    pub events: u32,
    pub notice: u32,
    pub deploy: u32,
    double_tap: u32,
    burst: bool,
}

impl std::ops::Deref for State {
    type Target = Runner;
    fn deref(&self) -> &Runner {
        &self.runner
    }
}

impl std::ops::DerefMut for State {
    fn deref_mut(&mut self) -> &mut Runner {
        &mut self.runner
    }
}

impl Default for State {
    fn default() -> Self {
        Self {
            time: 0,
            seed: 1,
            wave: 0,
            round_age: 0,
            horde: Horde::default(),
            gate: 0,
            entry: 0,
            wait: 60,
            runner: Runner::default(),
        }
    }
}

impl Default for Runner {
    fn default() -> Self {
        Self {
            body: Motion::default(),
            drive: Default::default(),
            yaw: 0.,
            pitch: 0.,
            sway_x: 0.,
            sway_y: 0.,
            walk: 0.,
            stride: 0.,
            ammo: 24,
            shots: 0,
            flash: NEVER,
            arc: [None; 3],
            reload: 0,
            inspect: 0,
            gloves: 0,
            punch: 0,
            punch_buffer: 0,
            recovery: 0,
            queued_reload: false,
            hits: 0,
            hit_age: NEVER,
            health: 100,
            hurt: NEVER,
            kills: 0,
            choosing: false,
            shop: crate::build::Shop::default(),
            credits: 100,
            earned: 0,
            round_pay: 0,
            power: 0,
            power_tier: [0; 4],
            cast: crate::powers::Cast::default(),
            barrier: 0,
            overclock: 0,
            defense: Default::default(),
            revive: false,
            wounded: false,
            hot_swap: 0,
            swap_lock: 0,
            arc_lock: 0,
            slam_lock: 0,
            trail_lock: 0,
            vault_lock: 0,
            return_at: [0.; 5],
            paused: false,
            prefs: Default::default(),
            options: Default::default(),
            map: false,
            perks: 0,
            weapon: 0,
            inventory: 1,
            stock: STOCK,
            tier: [1, 0, 0, 0, 0, 0, 0, 0],
            cooldown: 0,
            reload_ticks: 0,
            effects: [Effect::default(); 32],
            events: 0,
            notice: 0,
            deploy: 0,
            double_tap: 0,
            burst: false,
        }
    }
}

impl Runner {
    pub fn eye(&self) -> [f32; 3] {
        [self.body.x, self.body.y, self.body.eye()]
    }
    pub fn direction(&self) -> [f32; 3] {
        let (x, y) = sin_cos(self.yaw);
        let (z, h) = sin_cos(self.pitch);
        [x * h, y * h, z]
    }
}
impl State {
    pub fn distance(&self, [x, y]: [f32; 2]) -> f32 {
        let dx = x - self.body.x;
        let dy = y - self.body.y;
        sqrt(dx * dx + dy * dy)
    }
    pub fn district(&self) -> usize {
        world::sector(self.body.x, self.body.y)
    }
    pub fn run(seed: u32, entry: u32) -> Self {
        let mut s = Self {
            seed,
            entry,
            ..Self::default()
        };
        let [x, y] = world::STARTS[entry as usize % world::STARTS.len()];
        s.place_at(x, y, world::floor(x, y));
        s.restock();
        s
    }
    pub fn level(&self) -> u32 {
        self.perks.count_ones()
            + self.defense.rank.iter().map(|&n| u32::from(n)).sum::<u32>()
            + self.tier.iter().sum::<u32>()
            + self.power_tier.iter().sum::<u32>()
    }
    pub fn has(&self, id: usize) -> bool {
        self.perks & (1 << id) != 0
    }
    pub fn max_health(&self) -> u32 {
        100
    }
    pub fn slash_ready(&self) -> f32 {
        (1. - self.cooldown as f32 / self.fire_period() as f32).max(0.)
    }
    pub(crate) fn grip(&self) -> Option<world::Grip> {
        if self.body.reach > 0 || self.body.tether.is_some() || self.body.vaulting() {
            return None;
        }
        // A press next tick sees the moving scenery one step ahead.
        world::grapple_at(self.eye(), self.direction(), self.time.wrapping_add(1))
    }
    pub fn grapple(&self) -> bool {
        self.body.tether.is_some() || self.grip().is_some()
    }
    pub(crate) fn activate(&mut self, players: &[[f32; 3]]) {
        self.wave = self.wave.saturating_add(1);
        self.round_age = 0;
        self.round_pay = 0;
        self.wounded = false;
        if arena::royal(self.wave) {
            self.drive = Default::default();
            self.gate = 1;
            return;
        }
        self.horde.spawn_team(
            self.wave,
            players,
            self.seed.wrapping_add(self.wave),
            self.yaw,
        );
        self.events |= 1024;
    }
    pub(crate) fn clear_round(&mut self) {
        self.wait = if arena::royal(self.wave) { 210 } else { 160 };
        self.reward();
    }
    pub(crate) fn reward(&mut self) {
        self.events |= if arena::royal(self.wave) { 4096 } else { 128 };
        self.payout();
        self.restock();
        self.heal(if self.wave.is_multiple_of(5) { 20 } else { 6 });
    }
    pub(crate) fn equip(&mut self, id: usize) {
        if self.has(14) && self.swap_lock == 0 && self.weapon as usize != id {
            self.hot_swap = 120;
            self.swap_lock = 240;
        }
        self.runner.stock[self.runner.weapon as usize] = self.ammo;
        self.weapon = id as u32;
        self.reload_ticks = 0;
        self.reload = 0;
        // The previous animation ends here. Its cooldown survives a swap.
        self.flash = NEVER;
        self.arc = [None; 3];
        self.ammo = self.stock[id];
        self.inspect = 0;
        self.gloves = 0;
        self.recovery = 0;
        self.queued_reload = false;
        self.notice = 130;
    }
    pub(crate) fn effect(&mut self, pos: [f32; 3], kind: u8, amount: u32) -> &mut Effect {
        let element = self.pigment();
        let old = self.effects.iter_mut().max_by_key(|e| e.age).unwrap();
        *old = Effect {
            pos,
            age: 0,
            kind,
            element,
            amount,
        };
        old
    }
    pub(crate) fn update_motion(&mut self, c: Pad) {
        let [dx, dy] = c.look;
        let [side, forward] = c.movement;
        let mut yaw = (self.yaw + dx) % TAU;
        if yaw >= PI {
            yaw -= TAU
        } else if yaw < -PI {
            yaw += TAU
        }
        let pitch = (self.pitch + dy).clamp(-MAX_PITCH, MAX_PITCH);
        let lag = |old: f32, d: f32| old * 0.8 + 0.2 * (d * 35.).clamp(-1., 1.);
        self.sway_x = lag(self.sway_x, dx);
        self.sway_y = lag(self.sway_y, pitch - self.pitch);
        self.yaw = yaw;
        self.pitch = pitch;
        self.double_tap = self.double_tap.saturating_sub(1);
        if c.pressed("sprint") {
            self.burst = self.double_tap > 0;
            self.double_tap = 16;
        }
        if !c.held("sprint") {
            self.burst = false;
        }
        let prev = self.body;
        let control = Control {
            tick: self.time,
            yaw,
            pitch,
            side,
            forward,
            sprint: c.held("sprint"),
            tactical: self.burst || c.held("tactical"),
            slide: c.pressed("slide"),
            slide_held: c.held("slide"),
            dodge: c.pressed("dodge"),
            jump: c.pressed("jump"),
            jump_held: c.held("jump"),
            // E browses Build while the sheet is open. Start a cast only on
            // a new press in play, never on a key held through the menu.
            grapple: c.pressed("grapple") || prev.tether.is_some() && c.held("grapple"),
            air_jump: self.has(0),
            haste: self.has(2),
        };
        self.body.step(control);
        let court = self.in_court();
        arena::confine(&mut self.body, court);
        let p = self.body;
        let speed = p.speed();
        let travel = if p.climbing() {
            p.vz.max(0.)
        } else if p.grounded || p.mode() == "WALL RUN" {
            speed.min(12.)
        } else {
            0.
        };
        self.walk += 0.16 * ((travel / 6.).min(1.) - self.walk);
        let stride = self.stride;
        self.stride = (self.stride + travel * 0.031) % TAU;
        if self.stride < stride || stride < PI && self.stride >= PI {
            self.events |= 16384;
        }
        if p.vz > 3. && p.vz - prev.vz > 2. {
            self.events |= 1
        }
        if p.dodging() && !prev.dodging() {
            self.events |= 2
        }
        if p.grounded && !prev.grounded && prev.vz < -4. {
            self.events |= 4
        }
        if p.wet && !prev.wet {
            self.events |= 8
        }
        if p.reach > 0 && prev.reach == 0 {
            self.inspect = 0;
            self.gloves = 0;
            self.recovery = 0;
        }
        if p.tether.is_some() && prev.tether.is_none() {
            self.events |= 16
        }
        if p.mode() == "SLIDE" && prev.mode() != "SLIDE" {
            self.events |= 32
        }
        self.link_motion(prev);
        if p.wet && self.events & (8 | 16384 | 4) != 0 {
            self.effect([p.x, p.y, world::water(p.x, p.y).unwrap_or(p.z)], 3, 0);
        }
    }
    pub(crate) fn inventory(&mut self, c: Pad) {
        if c.pressed("cycle") && self.reload == 0 {
            let id = (1..=STOCK.len())
                .map(|n| (self.weapon as usize + n) % STOCK.len())
                .find(|i| self.inventory & (1 << i) != 0)
                .unwrap();
            if id != self.weapon as usize {
                self.equip(id);
            }
        }
    }
    pub(crate) fn age(&mut self) {
        for e in &mut self.effects {
            e.age = (e.age + 1).min(NEVER);
        }
        self.hurt = (self.hurt + 1).min(NEVER);
        self.hit_age = (self.hit_age + 1).min(NEVER);
        self.flash = (self.flash + 1).min(NEVER);
        self.cooldown = self.cooldown.saturating_sub(1);
        self.notice = self.notice.saturating_sub(1);
    }
    pub fn step(&mut self, input: &Input) -> (bool, bool) {
        let c = input.player(Player(0));
        self.preferences_input(input);
        if self.health == 0 {
            self.events = 0;
            self.hurt = self.hurt.saturating_add(1).min(FALL_END);
            if c.pressed("retry") {
                let settings = self.prefs;
                *self = Self::run(self.seed.wrapping_add(1), self.entry.wrapping_add(3));
                self.prefs = settings;
            }
            return (false, false);
        }
        if !self.choosing && !self.paused && c.pressed("map") {
            self.map = !self.map;
        }
        if self.map {
            self.events = 0;
            return (false, false);
        }
        if c.pressed("pause") {
            self.paused = !self.paused;
            self.events = 0;
        }
        if self.paused {
            return (false, false);
        }
        self.events = 0;
        let c = Pad::read(c, self.prefs, self.choosing);
        if self.shop_input(c) {
            return (false, false);
        }
        self.time = self.time.wrapping_add(1);
        self.age();
        if self.gate != 0 {
            self.cross_gate();
            return (false, false);
        }
        self.round_age = self.round_age.saturating_add(1);
        let previous = [self.body.x, self.body.y];
        let was_running = self.body.mode() == "WALL RUN";
        self.update_motion(c);
        if self.wait > 0 {
            self.wait -= 1;
            if self.wait == 65 && arena::royal(self.wave) {
                self.leave_court();
            }
            if self.wait == 0 {
                let p = self.body;
                self.activate(&[[p.x, p.y, p.z]]);
                if self.gate != 0 {
                    self.cross_gate();
                    return (false, false);
                }
            }
        }
        self.inventory(c);
        let before = self.horde;
        crate::powers::tick(self, c.pressed("deploy"));
        self.advance_defense(previous);
        self.apply_mods(was_running);
        let p = self.body;
        let damage = self.horde.tick_in_view(
            [p.x, p.y, p.z],
            self.time,
            self.eye(),
            self.direction(),
            [p.vx, p.vy],
        );
        if self
            .horde
            .bots
            .iter()
            .any(|b| b.hp > 0 && b.kind < 12 && b.strike == 9)
        {
            self.events |= 8192;
        }
        self.take_damage(damage);
        let fire = self.health > 0 && self.animate(c);
        let hit = fire && self.attack();
        if self.health > 0 && self.horde.alert(&self.runner.body) {
            self.events |= 1 << 31;
        }
        if self.horde.remaining() < before.remaining() {
            self.settle(&before);
            if self.horde.remaining() == 0 && self.health > 0 {
                self.clear_round();
            }
        }
        (fire && self.weapon == 0, hit)
    }
    pub(crate) fn animate(&mut self, controls: Pad) -> bool {
        // Keep a reload exactly where the glove left it, on either side
        // of the refill. A reload tap during a punch is owed on return.
        if self.punch_tick(controls.pressed("punch")) {
            self.queued_reload |=
                controls.pressed("reload") && self.reload == 0 && self.ammo < self.capacity();
            return false;
        }
        let melee = self.weapon as usize == FANG;
        let mut fire = !self.shop.block_fire && (controls.pressed("fire") || controls.held("fire"));
        let mut reload = controls.pressed("reload") && self.ammo < self.capacity();
        if self.recovery == 0 && self.queued_reload {
            reload = self.ammo < self.capacity();
            self.queued_reload = false;
        }
        if self.reload == 104 {
            self.reload = 0;
        }
        if self.reload == 0 {
            self.reload_ticks = 0;
        }
        // Lower the hands before swapping poses. Keep taps that ended during the transition.
        if self.recovery != 0 {
            self.recovery += 1;
            if self.recovery == 6 {
                self.inspect = 0;
                self.gloves = 0;
            }
            if self.recovery <= 10 {
                return false;
            }
            self.recovery = 0;
            reload = self.queued_reload;
            self.queued_reload = false;
            fire = !reload;
        } else if (fire || reload) && (self.inspect > 4 || self.gloves > 4) {
            self.recovery = 1;
            self.queued_reload = reload;
            return false;
        }
        if !melee && self.ammo == 0 && self.cooldown > 0 {
            return false;
        }
        if !melee && (self.reload > 0 || self.ammo == 0 || reload) {
            self.inspect = 0;
            self.gloves = 0;
            // Retarget the common 104-frame rig to this item's animation
            // time. Crossings work for both skipped and repeated frames.
            let old = self.reload;
            self.reload_ticks += 1;
            self.reload = 1 + (self.reload_ticks - 1) * 103 / (self.reload_duration() - 1);
            if old < 72 && self.reload >= 72 {
                self.ammo = self.capacity();
            }
            return false;
        }

        if fire {
            self.inspect = 0;
            self.gloves = 0;
            if self.cooldown > 0 {
                return false;
            }
            self.flash = 0;
            self.cooldown = self.fire_period();
            if !melee {
                self.ammo -= 1;
            }
            self.shots = self.shots.saturating_add(1);
            return true;
        }

        if self.body.reach != 0 || crate::powers::casting(self) {
            return false;
        }
        self.gloves = match self.gloves {
            0 if self.inspect == 0 && controls.pressed("gloves") => 1,
            0 | 156 => 0,
            frame => frame + 1,
        };
        self.inspect = match self.inspect {
            0 if self.gloves == 0 && controls.pressed("inspect") => 1,
            0 | 144 => 0,
            frame => frame + 1,
        };
        false
    }
}

pub fn bindings() -> Bindings {
    let mut keys = Bindings::new();
    let player = Player(0);
    keys.bind_composite(player, "move", Composite::wasd(), AxisConfig::default())
        .unwrap();
    keys.bind_composite(
        player,
        "look",
        ["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"],
        AxisConfig::new(0.0, 0.0234375).unwrap(),
    )
    .unwrap();
    keys.bind_axis(
        player,
        "look",
        POINTER_MOTION,
        AxisConfig::new(0.0, 0.0025).unwrap(),
    )
    .unwrap();
    for (action, key) in [
        ("fire", "MouseLeft"),
        ("fire", "KeyJ"),
        ("punch", "MouseRight"),
        ("punch", "KeyY"),
        ("grapple", "KeyK"),
        ("hook_z", "KeyZ"),
        ("hook_h", "KeyH"),
        ("touch_look", "KeyL"),
        ("jump", "Space"),
        ("sprint", "ShiftLeft"),
        ("sprint", "ShiftRight"),
        ("tactical", "KeyV"),
        ("slide", "KeyC"),
        ("dodge", "KeyQ"),
        ("build", "KeyB"),
        ("next", "KeyE"),
        ("cycle", "KeyX"),
        ("one", "Digit1"),
        ("two", "Digit2"),
        ("three", "Digit3"),
        ("four", "Digit4"),
        ("five", "Digit5"),
        ("six", "Digit6"),
        ("seven", "Digit7"),
        ("eight", "Digit8"),
        ("nine", "Digit9"),
        ("deploy", "KeyT"),
        ("pause", "KeyP"),
        ("options", "KeyO"),
        ("more", "Equal"),
        ("less", "Minus"),
        ("map", "KeyM"),
        ("standings", "Tab"),
        ("scrim", "KeyI"),
        ("rumble", "KeyU"),
        ("demo", "KeyN"),
        ("retry", "Enter"),
        ("reload", "KeyR"),
        ("inspect", "KeyF"),
        ("gloves", "KeyG"),
    ] {
        keys.bind_action(player, action, key).unwrap();
    }
    keys.validate().unwrap();
    keys
}

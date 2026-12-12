//! The endless arena. The director, player, build and transient effects all survive a save.
use crate::{
    arena,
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
    pub recovery: u32,
    queued_reload: bool,
    pub hits: u32,
    pub hit_age: u32,
    pub health: u32,
    pub hurt: u32,
    pub kills: u32,
    pub wave: u32,
    pub round_age: u32,
    pub horde: Horde,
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
    pub(crate) guard: u32,
    pub(crate) revive: bool,
    pub(crate) wounded: bool,
    pub(crate) hot_swap: u32,
    pub(crate) swap_lock: u32,
    pub(crate) arc_lock: u32,
    pub(crate) slam_lock: u32,
    pub(crate) trail_lock: u32,
    pub(crate) vault_lock: u32,
    pub gate: u32,
    pub return_at: [f32; 5],
    pub entry: u32,
    pub paused: bool,
    pub prefs: crate::preferences::Preferences,
    pub options: crate::preferences::OptionsMenu,
    pub map: bool,
    pub wait: u32,
    pub perks: u32,
    pub weapon: u32,
    pub inventory: u32,
    stock: [u32; 8],
    pub tier: [u32; 8],
    cooldown: u32,
    reload_ticks: u32,
    pub effects: [Effect; 16],
    pub events: u32,
    pub notice: u32,
    pub deploy: u32,
    double_tap: u32,
    burst: bool,
}
impl Default for State {
    fn default() -> Self {
        Self {
            time: 0,
            seed: 1,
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
            recovery: 0,
            queued_reload: false,
            hits: 0,
            hit_age: NEVER,
            health: 100,
            hurt: NEVER,
            kills: 0,
            wave: 0,
            round_age: 0,
            horde: Horde::default(),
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
            guard: 0,
            revive: false,
            wounded: false,
            hot_swap: 0,
            swap_lock: 0,
            arc_lock: 0,
            slam_lock: 0,
            trail_lock: 0,
            vault_lock: 0,
            gate: 0,
            return_at: [0.; 5],
            entry: 0,
            paused: false,
            prefs: Default::default(),
            options: Default::default(),
            map: false,
            wait: 60,
            perks: 0,
            weapon: 0,
            inventory: 1,
            stock: STOCK,
            tier: [1, 0, 0, 0, 0, 0, 0, 0],
            cooldown: 0,
            reload_ticks: 0,
            effects: [Effect::default(); 16],
            events: 0,
            notice: 0,
            deploy: 0,
            double_tap: 0,
            burst: false,
        }
    }
}

impl State {
    pub fn eye(&self) -> [f32; 3] {
        [self.body.x, self.body.y, self.body.eye()]
    }
    pub fn direction(&self) -> [f32; 3] {
        let (x, y) = sin_cos(self.yaw);
        let (z, h) = sin_cos(self.pitch);
        [x * h, y * h, z]
    }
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
            + self.tier.iter().sum::<u32>()
            + self.power_tier.iter().sum::<u32>()
    }
    pub fn has(&self, id: usize) -> bool {
        self.perks & (1 << id) != 0
    }
    pub fn max_health(&self) -> u32 {
        100
    }
    pub fn grapple(&self) -> bool {
        self.body.tether.is_some()
            || (self.body.reach == 0
                && world::anchor(self.body.x, self.body.y, self.body.eye(), self.direction())
                    .is_some())
    }
    fn activate(&mut self) {
        self.wave = self.wave.saturating_add(1);
        self.round_age = 0;
        self.round_pay = 0;
        self.wounded = false;
        if arena::royal(self.wave) {
            self.drive = Default::default();
            self.gate = 1;
            return;
        }
        let p = self.body;
        self.horde.spawn_facing(
            self.wave,
            [p.x, p.y, p.z],
            self.seed.wrapping_add(self.wave),
            self.yaw,
        );
        self.events |= 1024;
    }
    fn clear_round(&mut self) {
        self.wait = if arena::royal(self.wave) { 210 } else { 160 };
        self.events |= if arena::royal(self.wave) { 4096 } else { 128 };
        self.payout();
        self.restock();
        self.health =
            (self.health + if self.wave.is_multiple_of(5) { 20 } else { 6 }).min(self.max_health());
    }
    pub(crate) fn equip(&mut self, id: usize) {
        if self.has(14) && self.swap_lock == 0 && self.weapon as usize != id {
            self.hot_swap = 120;
            self.swap_lock = 240;
        }
        self.stock[self.weapon as usize] = self.ammo;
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
    fn update_motion(&mut self, input: &Input) {
        let c = input.player(Player(0));
        let [mut dx, mut dy] = c.axis("look");
        if c.held("touch_look") || c.pressed("touch_look") {
            for p in c.pointers() {
                if p.phase == exact_game_core::PointerPhase::Move {
                    dx += (p.position[0] as f32 - p.view_size[0] as f32 * 0.5) * (0.006 / 64.);
                    dy -= (p.position[1] as f32 - p.view_size[1] as f32 * 0.5) * (0.006 / 64.);
                }
            }
        }
        let sensitivity = f32::from(self.prefs.sensitivity) / 100.;
        dx *= sensitivity;
        dy *= if self.prefs.invert != 0 {
            -sensitivity
        } else {
            sensitivity
        };
        let [side, forward] = c.axis("move");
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
        let hook = ["next", "hook_z", "hook_h"][self.prefs.hook as usize];
        self.body.step(Control {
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
            grapple: c.pressed(hook)
                || c.pressed("grapple")
                || prev.tether.is_some() && (c.held(hook) || c.held("grapple")),
            air_jump: self.has(0),
            haste: self.has(2),
        });
        let court = self.in_court();
        arena::confine(&mut self.body, court);
        let p = self.body;
        let speed = p.speed();
        let travel = if p.grounded || p.mode() == "WALL RUN" {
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
    fn inventory(&mut self, input: &Input) {
        let c = input.player(Player(0));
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
    pub fn step(&mut self, input: &Input) -> (bool, bool) {
        let c = input.player(Player(0));
        self.preferences_input(input);
        if self.health == 0 {
            self.events = 0;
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
        if self.shop_input(input) {
            return (false, false);
        }
        self.time = self.time.wrapping_add(1);
        for e in &mut self.effects {
            e.age = (e.age + 1).min(NEVER);
        }
        self.hurt = (self.hurt + 1).min(NEVER);
        self.hit_age = (self.hit_age + 1).min(NEVER);
        self.flash = (self.flash + 1).min(NEVER);
        self.cooldown = self.cooldown.saturating_sub(1);
        self.notice = self.notice.saturating_sub(1);
        if self.gate != 0 {
            self.cross_gate();
            return (false, false);
        }
        self.round_age = self.round_age.saturating_add(1);
        let was_running = self.body.mode() == "WALL RUN";
        self.update_motion(input);
        if self.wait > 0 {
            self.wait -= 1;
            if self.wait == 65 && arena::royal(self.wave) {
                self.leave_court();
            }
            if self.wait == 0 {
                self.activate();
                if self.gate != 0 {
                    self.cross_gate();
                    return (false, false);
                }
            }
        }
        self.inventory(input);
        let before = self.horde;
        crate::powers::tick(self, c.pressed("deploy"));
        self.apply_mods(was_running);
        let p = self.body;
        let damage = self.horde.tick_in_view(
            [p.x, p.y, p.z],
            self.time,
            self.eye(),
            self.direction(),
            [p.vx, p.vy],
        );
        if self.horde.bots.iter().any(|b| b.hp > 0 && b.strike == 9) {
            self.events |= 8192;
        }
        self.take_damage(damage);
        let fire = if self.health > 0 {
            self.animate(input)
        } else {
            false
        };
        let mut hit = false;
        if fire {
            self.arc = [None; 3];
            let bonus = if self.hot_swap > 0 { 3 } else { 1 };
            self.hot_swap = 0;
            let dmg = [20, 22, 48, 85, 36, 78, 95, 108][self.weapon as usize]
                * bonus
                * (100 + 20 * (self.tier[self.weapon as usize] - 1))
                / 100;
            let element = [0, 3, 1, 2, 0, 1, 0, 0][self.weapon as usize];
            if self.weapon != 0 {
                self.events |= 1
                    << if self.weapon < 4 {
                        14 + self.weapon
                    } else {
                        21 + self.weapon
                    };
            }
            let eye = self.eye();
            let dir = self.direction();
            if let Some(h) = self.horde.shoot(eye, dir, dmg, element) {
                self.arc = h.arc;
                hit = true;
                self.hit_age = 0;
                self.hits = self.hits.saturating_add(1);
                self.effect(h.pos, 1, h.damage);
            } else {
                // Stop the visible spark at the first cliff, building or ground face.
                let mut lo = 0.;
                let mut hi = 110.;
                let point = |d: f32| {
                    [
                        eye[0] + dir[0] * d,
                        eye[1] + dir[1] * d,
                        eye[2] + dir[2] * d,
                    ]
                };
                if !world::clear(eye, point(hi)) {
                    for _ in 0..10 {
                        let m = (lo + hi) * 0.5;
                        if world::clear(eye, point(m)) {
                            lo = m
                        } else {
                            hi = m
                        }
                    }
                    self.effect(point(lo), 0, 0);
                }
            }
        }
        if self.horde.remaining() < before.remaining() {
            self.settle(&before);
            if self.horde.remaining() == 0 && self.health > 0 {
                self.clear_round();
            }
        }
        (fire && self.weapon == 0, hit)
    }
    fn animate(&mut self, input: &Input) -> bool {
        let controls = input.player(Player(0));
        let melee = self.weapon as usize == FANG;
        let mut fire = !self.shop.block_fire && (controls.pressed("fire") || controls.held("fire"));
        let mut reload = controls.pressed("reload") && self.ammo < self.capacity();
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
        ("deploy", "KeyT"),
        ("pause", "KeyP"),
        ("options", "KeyO"),
        ("more", "Equal"),
        ("less", "Minus"),
        ("map", "KeyM"),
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

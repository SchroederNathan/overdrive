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
pub const NAMES: [&str; 4] = ["YELLOWJACKET", "ARC COMET", "SOLAR FLARE", "VOID PRISM"];
pub const PERKS: [(&str, &str); 12] = [
    ("AIR STEP", "Jump again in midair"),
    ("SIPHON", "Recover 6 HP per kill"),
    ("REDLINE", "Move 20% faster"),
    ("STORM CELL", "Chain hits to nearby bots"),
    ("IRON HEART", "Gain 45 maximum HP"),
    ("SURGE", "Deal 35% more damage"),
    ("CRYO CELL", "Slow targets on contact"),
    ("FIELD KIT", "Heal 2x faster"),
    ("CAPACITOR", "Halve deploy cooldown"),
    ("AMPLIFIER", "Gain 10% base damage"),
    ("PLATING", "Gain 15 maximum HP"),
    ("RECLAIM", "Heal 2 more HP per kill"),
];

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
    pub yaw: f32,
    pub pitch: f32,
    pub sway_x: f32,
    pub sway_y: f32,
    pub walk: f32,
    pub stride: f32,
    pub ammo: u32,
    pub shots: u32,
    pub flash: u32,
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
    pub gate: u32,
    pub return_at: [f32; 5],
    pub entry: u32,
    pub boosts: [u32; 3],
    pub paused: bool,
    pub map: bool,
    pub discovered: u32,
    pub wait: u32,
    pub perks: u32,
    pub opened: u32,
    pub weapon: u32,
    pub inventory: u32,
    stock: [u32; 4],
    pub tier: [u32; 4],
    pub effects: [Effect; 16],
    pub events: u32,
    pub notice: u32,
    pub deploy: u32,
    pub field: [f32; 3],
    pub gadget: u32,
    double_tap: u32,
    burst: bool,
}
impl Default for State {
    fn default() -> Self {
        Self {
            time: 0,
            seed: 1,
            body: Motion::default(),
            yaw: 0.,
            pitch: 0.,
            sway_x: 0.,
            sway_y: 0.,
            walk: 0.,
            stride: 0.,
            ammo: 24,
            shots: 0,
            flash: NEVER,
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
            gate: 0,
            return_at: [0.; 5],
            entry: 0,
            boosts: [0; 3],
            paused: false,
            map: false,
            discovered: 0,
            wait: 60,
            perks: 0,
            opened: 0,
            weapon: 0,
            inventory: 1,
            stock: [24, 16, 10, 8],
            tier: [1, 0, 0, 0],
            effects: [Effect::default(); 16],
            events: 0,
            notice: 0,
            deploy: 0,
            field: [0.; 3],
            gadget: 0,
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
        s
    }
    pub fn level(&self) -> u32 {
        1 + self.perks.count_ones() + self.boosts.iter().sum::<u32>()
    }
    pub fn nearby_chest(&self) -> Option<usize> {
        world::CHESTS.iter().enumerate().position(|(i, &[x, y])| {
            self.opened & (1 << i) == 0
                && self.distance([x, y]) < 3.
                && (world::floor(x, y) - self.body.z).abs() < 2.2
        })
    }
    pub fn capacity(&self) -> u32 {
        [24, 16, 10, 8][self.weapon as usize]
    }
    pub fn has(&self, id: usize) -> bool {
        self.perks & (1 << id) != 0
    }
    pub fn max_health(&self) -> u32 {
        100 + u32::from(self.has(4)) * 45 + self.boosts[1] * 15
    }
    pub fn grapple(&self) -> bool {
        self.wave > 1 || self.wave == 1 && self.horde.remaining() == 0
    }
    pub fn deck(&self) -> [usize; 3] {
        // Deal without replacement, including earlier picks in this run.
        let mut deck = [0; 3];
        let mut seen = self.perks;
        if seen.count_ones() > 6 {
            return [9, 10, 11];
        }
        let mut v = self.seed.wrapping_add(self.wave.wrapping_mul(0x9e37));
        for card in &mut deck {
            v = v.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut n = ((v >> 8) % 9) as usize;
            while seen & (1 << n) != 0 {
                n = (n + 1) % 9
            }
            seen |= 1 << n;
            *card = n;
        }
        deck
    }
    fn activate(&mut self) {
        self.wave = self.wave.saturating_add(1);
        self.round_age = 0;
        if arena::royal(self.wave) {
            self.gate = 1;
            return;
        }
        let p = self.body;
        self.horde.spawn(
            self.wave,
            [p.x, p.y, p.z],
            self.seed.wrapping_add(self.wave),
        );
        self.events |= 1024;
    }
    fn clear_round(&mut self) {
        self.choosing = matches!(self.wave, 1 | 2 | 3 | 5 | 8 | 12 | 16)
            || self.wave.is_multiple_of(5) && self.wave >= 20 && !arena::royal(self.wave);
        self.wait = if self.choosing {
            420
        } else if arena::royal(self.wave) {
            210
        } else {
            145
        };
        self.events |= if arena::royal(self.wave) { 4096 } else { 128 };
        let heal = if self.wave.is_multiple_of(5) {
            self.max_health()
        } else {
            32
        };
        self.health = (self.health + heal).min(self.max_health());
    }
    fn take_card(&mut self, index: usize) {
        let card = self.deck()[index];
        // Cooldowns count down from the equipped perk's maximum. Keep the
        // elapsed time, including fields that have already expired.
        if card == 8 {
            self.deploy = self.deploy.saturating_sub(450);
        }
        if card < 9 {
            self.perks |= 1 << card;
        } else {
            let value = &mut self.boosts[card - 9];
            *value = (*value + 1).min(1000);
        }
        self.choosing = false;
        self.health = self.max_health();
        self.wait = 120;
        self.events |= 64;
    }
    fn equip(&mut self, id: usize) {
        self.stock[self.weapon as usize] = self.ammo;
        self.weapon = id as u32;
        self.ammo = self.stock[id];
        self.inspect = 0;
        self.gloves = 0;
        self.recovery = 0;
        self.queued_reload = false;
        self.notice = 130;
    }
    fn effect(&mut self, pos: [f32; 3], kind: u8, amount: u32) -> &mut Effect {
        let old = self.effects.iter_mut().max_by_key(|e| e.age).unwrap();
        *old = Effect {
            pos,
            age: 0,
            kind,
            element: self.weapon as u8,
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
            grapple: c.held("grapple"),
            unlocked: self.grapple(),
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
        if p.tether.is_some() && prev.tether.is_none() {
            self.inspect = 0;
            self.gloves = 0;
            self.recovery = 0;
            self.events |= 16
        }
        if p.mode() == "SLIDE" && prev.mode() != "SLIDE" {
            self.events |= 32
        }
        if p.wet && self.events & (8 | 16384 | 4) != 0 {
            self.effect([p.x, p.y, world::water(p.x, p.y).unwrap_or(p.z)], 3, 0);
        }
    }
    fn inventory(&mut self, input: &Input) {
        let c = input.player(Player(0));
        if c.pressed("use") && self.reload == 0 {
            if let Some(i) = self.nearby_chest() {
                self.opened |= 1 << i;
                let id = 1 + ((self.seed.wrapping_add(i as u32)) % 3) as usize;
                let rank = 1 + (i as u32 % 6) / 2;
                self.inventory |= 1 << id;
                self.tier[id] = self.tier[id].max(rank);
                self.stock[id] = [24, 16, 10, 8][id];
                if self.weapon as usize == id {
                    self.ammo = self.capacity();
                }
                self.equip(id);
                let [x, y] = world::CHESTS[i];
                self.effect([x, y, world::floor(x, y) + 0.9], 5, id as u32);
                self.health = (self.health + 25).min(self.max_health());
                self.events |= 64;
            }
        } else if c.pressed("cycle") && self.reload == 0 {
            let id = (1..=4)
                .map(|n| (self.weapon as usize + n) % 4)
                .find(|i| self.inventory & (1 << i) != 0)
                .unwrap();
            self.equip(id);
        }
        self.deploy = self.deploy.saturating_sub(1);
        if c.pressed("deploy") && self.weapon != 0 && self.deploy == 0 {
            self.gadget = self.weapon;
            self.deploy = if self.has(8) { 450 } else { 900 };
            self.field = [self.body.x, self.body.y, self.body.z];
            self.events |= 2048;
            self.effect(self.field, 4, self.gadget);
        }
    }
    pub fn field_active(&self) -> bool {
        self.deploy > if self.has(8) { 210 } else { 660 }
    }
    fn pulse(&mut self) {
        if !self.field_active() {
            return;
        }
        let [x, y, z] = self.field;
        for b in &mut self.horde.bots {
            if b.hp == 0 {
                continue;
            }
            let center = b.center();
            let d = (b.x - x) * (b.x - x) + (b.y - y) * (b.y - y);
            if d > 17. * 17. || !world::clear([x, y, z + 1.], center) {
                continue;
            }
            if self.gadget == 3 {
                b.freeze = 20;
            }
            if self.gadget == 2 {
                b.burn = 40;
            }
            if self.gadget == 1 && self.deploy % 14 == 0 {
                b.hp = b.hp.saturating_sub(15);
                b.flash = 5;
                self.effect(center, 1, 15).element = 1;
                break;
            }
        }
    }
    pub fn step(&mut self, input: &Input) -> (bool, bool) {
        let c = input.player(Player(0));
        if self.health == 0 {
            self.events = 0;
            if c.pressed("retry") {
                *self = Self::run(self.seed.wrapping_add(1), self.entry.wrapping_add(3));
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
        if self.choosing {
            self.wait = self.wait.saturating_sub(1);
            let choice = ["one", "two", "three"]
                .iter()
                .position(|key| c.pressed(key));
            if choice.is_some() || self.wait == 0 {
                self.take_card(choice.unwrap_or(0));
            }
            return (false, false);
        }
        self.time = self.time.wrapping_add(1);
        for e in &mut self.effects {
            e.age = (e.age + 1).min(NEVER);
        }
        self.hurt = (self.hurt + 1).min(NEVER);
        self.hit_age = (self.hit_age + 1).min(NEVER);
        self.flash = (self.flash + 1).min(NEVER);
        self.notice = self.notice.saturating_sub(1);
        if self.gate != 0 {
            self.cross_gate();
            return (false, false);
        }
        self.round_age = self.round_age.saturating_add(1);
        self.update_motion(input);
        for (i, &p) in world::CHESTS.iter().enumerate() {
            if self.discovered & (1 << i) == 0 && self.distance(p) < 48. {
                self.discovered |= 1 << i;
            }
        }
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
        self.pulse();
        let p = self.body;
        let damage =
            self.horde
                .tick_in_view([p.x, p.y, p.z], self.time, self.eye(), self.direction());
        if self.horde.bots.iter().any(|b| b.hp > 0 && b.strike == 9) {
            self.events |= 8192;
        }
        if damage > 0 && !p.dodging() && self.hurt >= 16 {
            self.health = self.health.saturating_sub(damage.min(30));
            self.hurt = 0;
            self.events |= 512;
        } else if self.hurt > 210 && self.time % if self.has(7) { 5 } else { 10 } == 0 {
            self.health = (self.health + 1).min(self.max_health());
        }
        let fire = if self.health > 0 {
            self.animate(input)
        } else {
            false
        };
        let mut hit = false;
        if fire {
            let dmg = [20, 22, 48, 85][self.weapon as usize]
                * (100
                    + self.boosts[0] * 10
                    + 20 * (self.tier[self.weapon as usize] - 1)
                    + if self.has(5) { 35 } else { 0 })
                / 100;
            let element = if self.has(3) {
                3
            } else if self.has(6) {
                2
            } else {
                [0, 3, 1, 2][self.weapon as usize]
            };
            if self.weapon != 0 {
                self.events |= 1 << (14 + self.weapon);
            }
            let eye = self.eye();
            let dir = self.direction();
            if let Some(h) = self.horde.shoot(eye, dir, dmg, element) {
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
        let left = self.horde.remaining();
        let dead = before.remaining() - left;
        if dead > 0 {
            self.kills = self.kills.saturating_add(dead);
            self.events |= 256;
            if self.health > 0 {
                let siphon = 6 * u32::from(self.has(1)) + self.boosts[2] * 2;
                self.health = (self.health + dead * siphon).min(self.max_health());
            }
            for (i, b) in before.bots.iter().enumerate() {
                if b.hp > 0 && self.horde.bots[i].hp == 0 {
                    self.effect(b.center(), 2, b.max_hp);
                }
            }
            if left == 0 && self.health > 0 {
                self.clear_round();
            }
        }
        (fire && self.weapon == 0, hit)
    }
    fn animate(&mut self, input: &Input) -> bool {
        let controls = input.player(Player(0));
        let period = [7, 6, 15, 25][self.weapon as usize];
        let mut fire = controls.pressed("fire") | controls.held("fire");
        let mut reload = controls.pressed("reload") && self.ammo < self.capacity();
        if self.reload == 104 {
            self.reload = 0;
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
        if self.ammo == 0 && self.flash < period {
            return false;
        }
        if self.reload > 0 || self.ammo == 0 || reload {
            self.inspect = 0;
            self.gloves = 0;
            self.reload += 1;
            if self.reload == 72 {
                self.ammo = self.capacity();
            }
            return false;
        }

        if fire {
            self.inspect = 0;
            self.gloves = 0;
            if self.flash < period {
                return false;
            }
            self.flash = 0;
            self.ammo -= 1;
            self.shots = self.shots.saturating_add(1);
            return true;
        }

        if self.body.reach != 0 {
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
        ("touch_look", "KeyL"),
        ("jump", "Space"),
        ("sprint", "ShiftLeft"),
        ("sprint", "ShiftRight"),
        ("tactical", "KeyV"),
        ("slide", "KeyC"),
        ("dodge", "KeyQ"),
        ("grapple", "MouseRight"),
        ("use", "KeyE"),
        ("cycle", "KeyX"),
        ("one", "Digit1"),
        ("two", "Digit2"),
        ("three", "Digit3"),
        ("deploy", "KeyT"),
        ("pause", "KeyP"),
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

#[cfg(test)]
mod field_tests {
    use super::*;

    #[test]
    fn a_deployed_arc_keeps_its_color_after_a_swap() {
        let mut s = State {
            deploy: 896,
            gadget: 1,
            weapon: 3,
            ..State::default()
        };
        s.horde.bots[0].hp = 20;
        s.pulse();
        let effect = s.effects.iter().find(|e| e.age == 0).unwrap();
        assert_eq!(effect.element, 1);
    }

    #[test]
    fn capacitor_keeps_the_age_of_live_and_spent_fields() {
        for age in [0, 50, 239, 240, 370, 650, 899] {
            let mut s = State {
                deploy: 900 - age,
                gadget: 1,
                ..State::default()
            };
            while !s.deck().contains(&8) {
                s.seed += 1;
            }
            let live = s.field_active();
            s.take_card(s.deck().iter().position(|&n| n == 8).unwrap());
            assert_eq!(s.deploy, 450u32.saturating_sub(age));
            assert_eq!(s.field_active(), live);
        }
    }
}

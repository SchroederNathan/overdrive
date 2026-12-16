//! Player traversal, in metres and seconds, at a fixed 60 Hz.
//! Position is at the feet. All transitions (including the camera) survive saves.
use crate::world;
use exact_game_core::{
    math::{sin_cos, Vec2, Vec3},
    Data,
};

const DT: f32 = 1.0 / 60.0;
pub(crate) const RADIUS: f32 = 0.32;
const STEP: f32 = 0.34;
const EYE: f32 = 1.65;
pub(crate) const REACH_TICKS: u8 = 18;
const CLIMB_TICKS: u8 = 36;
const KICK_GRACE: u8 = 8;

/// A single pull per flight. Releasing leaves a short window to press
/// jump again and kick off. Only a landing restores the pull.
#[derive(Clone, Copy, Debug, PartialEq, Data)]
enum Ascent {
    Ready,
    Climbing(u8),
    Spent { pull: u8, grace: u8 },
}

impl Ascent {
    fn released(self) -> Self {
        match self {
            Self::Ready => Self::Ready,
            Self::Climbing(pull) => Self::Spent {
                pull,
                grace: KICK_GRACE,
            },
            Self::Spent { pull, grace } => Self::Spent {
                pull,
                grace: grace.saturating_sub(1),
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Control {
    /// Saved simulation clock, also sampled by the moving scenery.
    pub tick: u32,
    pub yaw: f32,
    pub pitch: f32,
    pub side: f32,
    pub forward: f32,
    pub sprint: bool,
    pub tactical: bool,
    pub slide: bool,
    pub slide_held: bool,
    pub dodge: bool,
    pub jump: bool,
    pub jump_held: bool,
    pub grapple: bool,
    pub air_jump: bool,
    pub haste: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Motion {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub grounded: bool,
    pub wet: bool,
    pub tether: Option<[f32; 3]>,
    riding: Option<world::Riding>,
    pub(crate) reach: u8,
    pub(crate) cast_at: [f32; 3],
    pub dodge_cooldown: u8,
    pub roll: f32,
    pub fov: f32,
    pub(crate) height: f32,
    slide: u8,
    slide_cooldown: u8,
    slide_buffer: u8,
    pad_latched: bool,
    // A lift redirects forward momentum upwards until the lip is clear.
    updraft: Option<u8>,
    jump_buffer: u8,
    coyote: u8,
    spent_jump: bool,
    short_hop: bool,
    wall: Vec2,
    ascent: Ascent,
    wall_ticks: u8,
    wall_lock: u8,
    rope: f32,
    detached: bool,
    missed: bool,
    mantle: u8,
    start: Vec3,
    end: Vec3,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: world::ground(0.0, 0.0),
            vx: 0.0,
            vy: 0.0,
            vz: 0.0,
            grounded: true,
            wet: false,
            tether: None,
            riding: None,
            reach: 0,
            cast_at: [0.; 3],
            dodge_cooldown: 0,
            roll: 0.0,
            fov: 0.0,
            height: EYE,
            slide: 0,
            slide_cooldown: 0,
            slide_buffer: 0,
            pad_latched: false,
            updraft: None,
            jump_buffer: 0,
            coyote: 0,
            spent_jump: false,
            short_hop: false,
            wall: Vec2::ZERO,
            ascent: Ascent::Ready,
            wall_ticks: 0,
            wall_lock: 0,
            rope: 0.0,
            detached: false,
            missed: false,
            mantle: 0,
            start: Vec3::ZERO,
            end: Vec3::ZERO,
        }
    }
}

impl Motion {
    pub fn eye(&self) -> f32 {
        self.z + self.height
    }
    pub fn speed(&self) -> f32 {
        Vec2::new(self.vx, self.vy).length()
    }
    pub fn dodging(&self) -> bool {
        self.dodge_cooldown > 33
    }
    /// Contact with the lip lasts one step. The next input releases the
    /// lift, and an interrupted launch never reaches this state.
    pub(crate) fn at_crest(&self) -> bool {
        self.updraft
            .is_some_and(|site| self.z >= world::spillway::lifts()[site as usize].lip)
    }
    pub(crate) fn on_wall(&self) -> bool {
        self.wall != Vec2::ZERO
    }
    pub(crate) fn vaulting(&self) -> bool {
        self.mantle > 0
    }
    pub(crate) fn climbing(&self) -> bool {
        matches!(self.ascent, Ascent::Climbing(_))
    }
    /// Saved pull clock and remaining contact weight for the support arm.
    /// The last plant eases away during a vault, kick or early release.
    pub(crate) fn brace(&self) -> Option<(f32, f32)> {
        match self.ascent {
            Ascent::Ready => None,
            Ascent::Climbing(t) => Some((t as f32, 1.)),
            Ascent::Spent { grace: 0, .. } => None,
            Ascent::Spent { pull, grace } => Some((
                pull as f32,
                crate::arena::ease(grace as f32, 0., (KICK_GRACE + 1) as f32),
            )),
        }
    }

    // How far the upper edge of the current face sits above eye level.
    // Presentation can roll the palm onto the roof as it clears the lip.
    pub(crate) fn rim(&self) -> f32 {
        if self.vaulting() {
            self.end.z - self.eye()
        } else if self.climbing() {
            let reach = RADIUS + 0.30;
            support(self.x - self.wall.x * reach, self.y - self.wall.y * reach) - self.eye()
        } else {
            1.
        }
    }

    pub(crate) fn climb_remaining(&self) -> Option<f32> {
        match self.ascent {
            Ascent::Climbing(t) => Some(1. - t as f32 / CLIMB_TICKS as f32),
            _ => None,
        }
    }
    pub fn mode(&self) -> &'static str {
        if self.updraft.is_some() {
            return "UPDRAFT";
        }
        if self.mantle > 0 {
            return "MANTLE";
        }
        if self.tether.is_some() {
            return "GRAPPLE";
        }
        if self.dodging() {
            return "DODGE";
        }
        if self.climbing() {
            return "WALL CLIMB";
        }
        if self.wall != Vec2::ZERO {
            return "WALL RUN";
        }
        if self.wet {
            return "WADE";
        }
        if !self.grounded {
            return "AIR";
        }
        if self.slide > 0 {
            return "SLIDE";
        }
        match self.speed() {
            s if s > 11.7 => "TAC SPRINT",
            s if s > 7.0 => "SPRINT",
            s if s > 0.1 => "WALK",
            _ => "IDLE",
        }
    }

    pub fn step(&mut self, control: Control) {
        let (s, c) = sin_cos(control.yaw);
        let forward = Vec2::new(s, c);
        let right = Vec2::new(c, -s);
        let input = forward * control.forward + right * control.side;
        let wish = input / input.length().max(1.0);
        let mut v = Vec2::new(self.vx, self.vy);
        self.slide = self.slide.saturating_sub(1);
        self.slide_buffer = if control.slide && v.length() > 4.0 {
            8
        } else {
            self.slide_buffer.saturating_sub(1)
        };
        self.slide_cooldown = self.slide_cooldown.saturating_sub(1);
        self.dodge_cooldown = self.dodge_cooldown.saturating_sub(1);
        self.wall_lock = self.wall_lock.saturating_sub(1);
        self.jump_buffer = if control.jump {
            7
        } else {
            self.jump_buffer.saturating_sub(1)
        };
        if !control.grapple {
            self.detached = false;
        }
        if self.mantle > 0 {
            self.ascent = self.ascent.released();
            self.mantle_step(control, wish);
            self.camera(right);
            return;
        }
        if self.grounded {
            self.spent_jump = false;
            self.coyote = 6;
            self.wall_ticks = 0;
            self.ascent = Ascent::Ready;
        } else {
            self.coyote = self.coyote.saturating_sub(1);
        }
        // An early release shortens an ordinary jump, never a pad or a swing.
        if self.short_hop && !control.jump_held {
            if self.vz > 0.0 {
                self.vz *= 0.71;
            }
            self.short_hop = false;
        }
        self.hook(control, forward, &mut v);
        if let Some(site) = self.updraft {
            let lift = world::spillway::lifts()[site as usize];
            if self.vz <= 0.
                || self.z >= lift.lip
                || self.tether.is_some()
                || control.dodge
                || (self.x - lift.plate[0]).abs() > 3.8
                || self.y > lift.plate[1] + 2.25
            {
                self.updraft = None;
            }
        }
        let pulling = self.climbing();
        self.find_wall(control, forward, wish, v);
        if self.mantle > 0 {
            self.camera(right);
            return;
        }
        if pulling && self.wall == Vec2::ZERO && self.tether.is_none() {
            // Let go to drop. Do not coast another metre up the face.
            self.vz = self.vz.min(3.2);
        }

        if self.jump_buffer > 0 {
            if self.tether.is_some() {
                self.tether = None;
                self.detached = true;
                self.launch(self.vz.max(7.8), false);
            } else if self.wall != Vec2::ZERO {
                v += self.wall * (8.0 - v.dot(self.wall));
                self.wall_lock = 14;
                self.launch(9.2, false);
            } else if self.coyote > 0 || (control.air_jump && !self.spent_jump) {
                self.spent_jump = self.coyote == 0;
                self.launch(8.9, true);
            }
        }
        if control.dodge && self.dodge_cooldown == 0 {
            let dir = if wish == Vec2::ZERO {
                forward
            } else {
                wish.normalize_or_zero()
            };
            v = dir * 19.5 + v * 0.3;
            self.vz = self.vz.max(-2.0);
            self.dodge_cooldown = 42;
            self.slide = 0;
            self.wall = Vec2::ZERO;
        }
        if self.grounded
            && self.slide_buffer > 0
            && self.slide_cooldown == 0
            && v.length() > 4.0
            && !self.wet
            && !self.dodging()
            && self.tether.is_none()
        {
            v = self.begin_slide(v);
        }
        let pace = if control.tactical {
            13.2
        } else if control.sprint {
            9.6
        } else {
            5.6
        };
        let pace = pace * if control.haste { 1.2 } else { 1.0 };
        if !self.dodging() {
            if self.slide > 0 {
                // Friction bleeds speed, steering turns the existing impulse.
                let speed = (v.length() - 6.0 * DT).max(0.0);
                v = (v + wish * (15.0 * DT)).normalize_or_zero() * speed;
            } else if let Ascent::Climbing(tick) = self.ascent {
                // Steer along the face while maintaining gentle contact.
                let across = wish - self.wall * wish.dot(self.wall);
                let tangent = v - self.wall * v.dot(self.wall);
                v = tangent + (across * 5.6 - tangent) * 0.12 - self.wall * 3.;
                // Meet the natural jump on the way up, pull hard through
                // the middle and taper to rest at the limit of the reach.
                let speed = 8.45 * (1. - crate::arena::ease(tick as f32, 20., CLIMB_TICKS as f32));
                // The first hand plant arrests a light fall. Late catches
                // can still gain height without turning into a second jump.
                self.vz = self.vz.max(-1.8);
                self.vz += (speed - self.vz).clamp(-1.5, 1.8);
            } else if self.wall != Vec2::ZERO {
                let tangent = (wish - self.wall * wish.dot(self.wall)).normalize_or_zero();
                v = tangent * (v.dot(tangent) + DT * 14.0).min(v.length().max(12.0));
                self.wall_ticks += 1;
            } else if self.grounded && self.tether.is_none() {
                // Carry excess speed through a landing when steering with it.
                let speed = (v.dot(wish) - 12.0 * DT).max(pace);
                let change = wish * speed - v;
                v += change.normalize_or_zero() * change.length().min(63.0 * DT);
            } else {
                // Only add speed that is missing along the requested direction.
                // Releasing the controls in the air never applies ground drag.
                let impulse = (pace - v.dot(wish)).clamp(0.0, 19.0 * DT);
                v += wish * impulse;
            }
        }

        let gravity = if self.climbing() {
            0.
        } else if self.wall != Vec2::ZERO {
            5.0
        } else if self.tether.is_some() {
            16.0
        } else {
            26.0
        };
        self.vz = (self.vz - gravity * DT).max(-42.0);
        if let Some(surface) = world::water(self.x, self.y) {
            let depth = (surface - self.z).clamp(0.0, 1.2);
            v *= 1.0 - 0.155 * depth;
            self.vz += (24.0 - self.vz * 5.0) * depth * DT;
        }
        if let Some(point) = self.tether {
            self.swing(point, wish, &mut v);
        }
        let scale = 32.0 / v.length().max(32.0);
        self.vx = v.x * scale;
        self.vy = v.y * scale;
        let airborne = !self.grounded;
        self.move_and_land();
        // An airborne hold outlives the short tap buffer. Consume it at first
        // contact, after water, pads and wall clipping have resolved and before
        // ground drag can eat the incoming momentum.
        if airborne
            && self.grounded
            && (control.slide_held || self.slide_buffer > 0)
            && !self.wet
            && !self.dodging()
            && self.tether.is_none()
            && self.speed() > 0.1
        {
            let slide = self.begin_slide(Vec2::new(self.vx, self.vy));
            self.vx = slide.x;
            self.vy = slide.y;
        }
        self.camera(right);
    }

    fn begin_slide(&mut self, v: Vec2) -> Vec2 {
        self.slide = 42;
        self.slide_buffer = 0;
        // A short slide-jump may land low again while the boost is cooling.
        if self.slide_cooldown > 0 {
            return v;
        }
        self.slide_cooldown = 56;
        v.normalize_or_zero() * (v.length() + 4.4).min(32.)
    }

    fn launch(&mut self, vz: f32, variable: bool) {
        self.vz = vz;
        self.grounded = false;
        self.jump_buffer = 0;
        self.coyote = 0;
        self.short_hop = variable;
        self.slide = 0;
        self.wall = Vec2::ZERO;
    }

    fn hook(&mut self, control: Control, forward: Vec2, v: &mut Vec2) {
        if !control.grapple || self.detached {
            self.tether = None;
            return;
        }
        if let Some(hook) = self.tether {
            let hook = self.riding.map_or(hook, |carrier| carrier.at(control.tick));
            self.tether = Some(hook);
            if !world::clear_at([self.x, self.y, self.eye()], hook, control.tick) {
                self.tether = None;
                self.detached = true;
            }
            return;
        }
        let (rise, run) = sin_cos(control.pitch);
        let ray = [forward.x * run, forward.y * run, rise];
        self.missed = false;
        if let Some(hit) = world::grapple_at([self.x, self.y, self.eye()], ray, control.tick) {
            self.riding = hit.riding;
            let hook = hit.point;
            let delta = self.to_hook(hook);
            let pull = delta.normalize_or_zero();
            self.rope = delta.length();
            self.tether = Some(hook);
            *v += Vec2::new(pull.x, pull.y) * 5.0;
            self.launch(self.vz.max(8.5 + 4.0 * pull.z), false);
        } else {
            // Throw the line to its limit once. Holding a miss cannot grab
            // a different surface while turning, or award an OVERSLOP link.
            self.detached = true;
            self.missed = true;
            let eye = [self.x, self.y, self.eye()];
            self.cast_at = std::array::from_fn(|i| eye[i] + ray[i] * world::GRAPPLE_RANGE);
        }
    }

    fn to_hook(&self, hook: [f32; 3]) -> Vec3 {
        Vec3::new(hook[0] - self.x, hook[1] - self.y, hook[2] - self.z - 1.2)
    }

    fn swing(&mut self, hook: [f32; 3], wish: Vec2, v: &mut Vec2) {
        let delta = self.to_hook(hook);
        let distance = delta.length();
        let axis = delta.normalize_or_zero();
        let mut velocity = Vec3::new(v.x, v.y, self.vz);
        let aim = Vec3::new(wish.x, wish.y, 0.0);
        // Pump perpendicular to the line. A retracting winch accelerates the
        // approach, then takes up slack as the player swings under the hook.
        let tangent = aim - axis * axis.dot(aim);
        velocity += tangent * (16.0 * DT);
        self.rope = (self.rope - 8.0 * DT).min(distance + 0.45).max(7.0);
        let radial = velocity.dot(axis);
        let pull = ((24.0 - radial) * 1.8 * ((distance - 6.0) * 0.25).clamp(0.0, 1.0))
            .clamp(0.0, 38.0)
            * DT;
        // Only remove outward radial speed at full extension. The tangential
        // component is preserved through the low point and on trigger release.
        let tension = ((distance - self.rope) * 7.0 - radial).clamp(0.0, 160.0 * DT);
        velocity += axis * pull.max(tension);
        *v = Vec2::new(velocity.x, velocity.y);
        self.vz = velocity.z.clamp(-32.0, 32.0);
    }

    fn camera(&mut self, right: Vec2) {
        if self.tether.is_none() {
            self.riding = None;
        }
        // Keep the last attachment through the follow-through. A release,
        // wall obstruction or a jump reverses the gesture from its current pose.
        if let Some(point) = self.tether {
            self.cast_at = point;
            self.reach = (self.reach + 1).min(REACH_TICKS);
        } else if self.missed {
            self.reach = (self.reach + 1).min(REACH_TICKS);
            self.missed = self.reach < REACH_TICKS;
        } else {
            self.reach = self.reach.saturating_sub(1);
            if self.reach == 0 {
                self.cast_at = [0.; 3];
            }
        }
        let target = if self.slide > 0 {
            0.86
        } else if self.mantle > 0 {
            1.32
        } else {
            EYE
        };
        self.height += (target - self.height) * 0.24;
        let lean = if self.wall != Vec2::ZERO {
            self.wall.dot(right) * 0.155
        } else {
            -(Vec2::new(self.vx, self.vy).dot(right) * 0.003).clamp(-0.07, 0.07)
        };
        self.roll += (lean - self.roll) * 0.16;
        let rush = if self.updraft.is_some() {
            self.vz * 0.004
        } else {
            0.
        };
        let widen = ((self.speed() - 5.6) * 0.012 + rush).clamp(0.0, 0.20);
        self.fov += (widen - self.fov) * 0.12;
    }

    fn find_wall(&mut self, control: Control, forward: Vec2, wish: Vec2, v: Vec2) {
        self.wall = Vec2::ZERO;
        let previous = self.ascent;
        self.ascent = previous.released();
        if self.grounded
            || self.tether.is_some()
            || self.updraft.is_some()
            || self.dodging()
            || control.dodge && self.dodge_cooldown == 0
        {
            return;
        }
        let p = Vec2::new(self.x, self.y);
        let tick = match previous {
            Ascent::Ready => 0,
            Ascent::Climbing(t) => t,
            Ascent::Spent { .. } => CLIMB_TICKS,
        };
        let can_pull = tick < CLIMB_TICKS
            && control.jump_held
            && !control.slide_held
            && !self.wet
            && self.wall_lock == 0
            && control.pitch > -0.8
            && (tick > 0 || (-6.5..=5.).contains(&self.vz))
            && (self.jump_buffer == 0
                || self.coyote == 0 && (!control.air_jump || self.spent_jump));
        let walls = world::nearby(self.x, self.y, RADIUS + 0.24).filter_map(|b| {
            let dx = self.x - b.x;
            let dy = self.y - b.y;
            let normal = if dy.abs() <= b.hy && dx.abs() >= b.hx {
                Vec2::X * dx.signum()
            } else if dx.abs() <= b.hx && dy.abs() >= b.hy {
                Vec2::Y * dy.signum()
            } else {
                return None;
            };
            Some((normal, b.top))
        });
        let props = world::fixtures::near(self.x, self.y, RADIUS + 0.24).filter_map(|s| s.face(p));
        for (normal, top) in walls.chain(props) {
            let rise = top - self.z;
            let facing =
                control.forward > 0.35 && forward.dot(normal) < -0.70 && wish.dot(normal) < -0.50;
            if control.jump
                && self.wall_lock == 0
                && rise > 0.07
                && matches!(
                    previous,
                    Ascent::Climbing(_) | Ascent::Spent { grace: 1.., .. }
                )
            {
                self.wall = normal;
                return;
            }
            if (0.07..1.52).contains(&rise) && facing && (control.jump_held || self.vz > 0.) {
                // Keep the body outside the face until the feet clear the lip.
                let destination = Vec2::new(self.x, self.y) - normal * 0.98;
                if support(destination.x, destination.y) != top
                    || world::posts::blocked(destination, top, top + EYE)
                    || world::posts::blocked((p + destination) * 0.5, top, top + EYE)
                {
                    continue;
                }
                self.start = Vec3::new(self.x, self.y, self.z);
                self.end = Vec3::new(destination.x, destination.y, top);
                self.mantle = 17;
                self.mantle_step(control, wish);
                self.wall = Vec2::ZERO;
                self.jump_buffer = 0;
                self.vz = 0.0;
                self.short_hop = false;
                return;
            }
            if can_pull && rise >= 1.52 && facing && v.dot(normal) < 0.6 {
                self.wall = normal;
                self.ascent = Ascent::Climbing(tick + 1);
                self.jump_buffer = 0;
                self.short_hop = false;
                return;
            }
            let along = wish - normal * wish.dot(normal);
            if rise > 0.6
                && self.wall_lock == 0
                && self.wall_ticks < 72
                && v.dot(along) > 3.4
                && along.length() > 0.60
                && wish.dot(normal) < 0.2
            {
                self.wall = normal;
                self.vz = self.vz.clamp(-1.2, 3.4);
                self.short_hop = false;
            }
        }
    }

    fn mantle_step(&mut self, control: Control, wish: Vec2) {
        self.mantle -= 1;
        let t = 1.0 - self.mantle as f32 / 16.0;
        let ease = |k| crate::arena::ease(k, 0., 1.);
        // Come into a high vault with upward speed and come out running.
        // Keep the feet outside the face until they are clear of the lip.
        let (up, across) = if matches!(self.ascent, Ascent::Spent { .. }) {
            let rise = ((17 - self.mantle) as f32 / 10.).min(1.);
            let run = (1. - self.mantle as f32 / 7.).max(0.);
            (rise * (1. + rise * (1. - rise)), run * run * (2. - run))
        } else {
            (ease(t * 2.), ease(t * 2. - 1.))
        };
        let progress = self.start + (self.end - self.start) * across;
        self.x = progress.x;
        self.y = progress.y;
        self.z = self.start.z + (self.end.z - self.start.z) * up;
        if self.mantle == 0 {
            self.grounded = true;
            self.z = self.end.z;
            if matches!(self.ascent, Ascent::Spent { .. }) {
                // A climb arrives with all forward speed clipped by the
                // face. Carry the last push onto the roof if still steering.
                let over = Vec2::new(self.end.x - self.start.x, self.end.y - self.start.y);
                if wish.dot(over) > 0.35 {
                    let mut v = wish
                        * if control.sprint || control.tactical {
                            8.
                        } else {
                            5.6
                        };
                    if control.slide_held {
                        v = self.begin_slide(v);
                    }
                    self.vx = v.x;
                    self.vy = v.y;
                }
                self.ascent = Ascent::Ready;
            }
        }
    }

    fn move_and_land(&mut self) {
        // The maximum single tick is 32 / 60 m, less than the 0.64 m hull.
        // Resolve axes separately so the unblocked component can keep sliding.
        let high = self.z + if self.grounded { STEP } else { 0.0 };
        let mut x = (self.x + self.vx * DT).clamp(-500.0, 500.0);
        for b in world::nearby(x, self.y, RADIUS) {
            if b.top > high && (self.y - b.y).abs() < b.hy + RADIUS - 0.0001 {
                x = clip_axis(self.x, x, b.x, b.hx + RADIUS);
            }
        }
        // An updraft bends the flight path around the lip. Keep full
        // lateral control and carry the incoming velocity over the crest.
        let mut dy = self.vy * DT;
        if let Some(site) = self.updraft {
            let wall = world::spillway::lifts()[site as usize].plate[1] - 4.;
            dy = dy.max(-0.095 * (self.y - wall - 2.25).max(0.));
        }
        let mut y = (self.y + dy).clamp(-140.0, 860.0);
        for b in world::nearby(x, y, RADIUS) {
            if b.top > high && (x - b.x).abs() < b.hx + RADIUS - 0.0001 {
                y = clip_axis(self.y, y, b.y, b.hy + RADIUS);
            }
        }
        if x != self.x + self.vx * DT {
            self.vx = 0.0;
        }
        if y != self.y + dy {
            self.vy = 0.0;
        }
        let mut next = Vec2::new(x, y);
        let old = Vec2::new(self.x, self.y);
        let mut velocity = Vec2::new(self.vx, self.vy);
        world::posts::glance(old, &mut next, self.z, self.eye(), &mut velocity);
        (self.vx, self.vy) = (velocity.x, velocity.y);
        (x, y) = (next.x, next.y);
        for s in world::fixtures::near(x, y, RADIUS) {
            if s.top <= high {
                continue;
            }
            if let Some(normal) = s.slide(old, &mut next, RADIUS) {
                let speed = (self.vx * normal.x + self.vy * normal.y).min(0.);
                self.vx -= speed * normal.x;
                self.vy -= speed * normal.y;
            }
        }
        (x, y) = (next.x, next.y);
        self.x = x;
        self.y = y;
        let mut floor = support(x, y);
        if self.vz <= 0. {
            if let Some(deck) = world::span_support(x, y, high) {
                floor = floor.max(deck);
            }
        }
        let next = self.z + self.vz * DT;
        if next <= floor || (self.grounded && self.z - floor <= STEP && self.vz <= 0.0) {
            if self.grounded {
                self.height -= (floor - self.z).clamp(-STEP, STEP);
            } else {
                self.height -= (-self.vz * 0.012).clamp(0.0, 0.21);
            }
            self.height = self.height.clamp(0.75, 1.95);
            self.z = floor;
            self.vz = 0.0;
            self.grounded = true;
            self.wall = Vec2::ZERO;
            self.ascent = Ascent::Ready;
        } else {
            self.z = next;
            self.grounded = false;
            self.slide = 0;
        }
        // Trigger on contact. Standing still after landing on the same
        // plate must not launch the player into an endless series of jumps.
        if self.grounded || self.pad_latched {
            let plate = world::pads().iter().copied().find(|&[px, py, pz]| {
                let dx = px - x;
                let dy = py - y;
                dx * dx + dy * dy <= 1.35 * 1.35 && (pz - floor).abs() < 0.55
            });
            if self.grounded {
                self.updraft = None;
                if let Some(point) = plate.filter(|_| !self.pad_latched) {
                    let speed = if let Some((site, lift)) = world::spillway::lifts()
                        .iter()
                        .enumerate()
                        .find(|(_, lift)| lift.plate == point)
                    {
                        self.updraft = Some(site as u8);
                        // Account for the first gravity tick before integration.
                        exact_game_core::math::sqrt(52. * (lift.lip + 5.8 - self.z)) + 13. * DT
                    } else {
                        23.5
                    };
                    self.launch(speed, false);
                }
            }
            self.pad_latched = plate.is_some();
        }
        self.wet = world::water(x, y).is_some_and(|water| water > self.z + 0.05);
        if self.wet {
            self.slide = 0;
        }
    }
}

fn clip_axis(old: f32, new: f32, center: f32, radius: f32) -> f32 {
    if old < center {
        new.min(center - radius)
    } else {
        new.max(center + radius)
    }
}

fn support(x: f32, y: f32) -> f32 {
    let pad = RADIUS - 0.0001;
    let floor = world::nearby(x, y, pad).fold(world::ground(x, y), |z, b| z.max(b.top));
    world::fixtures::near(x, y, pad).fold(floor, |z, s| z.max(s.top))
}

#[cfg(test)]
mod tests {
    use super::*;
    use exact_game_core::data;
    use std::f32::consts::{FRAC_PI_2, PI};

    fn at(x: f32, y: f32) -> Motion {
        Motion {
            x,
            y,
            z: world::floor(x, y),
            ..Motion::default()
        }
    }

    fn advance(p: &mut Motion, c: Control, ticks: usize) {
        for _ in 0..ticks {
            p.step(c);
        }
    }

    const RUN: Control = Control {
        tick: 0,
        forward: 1.0,
        sprint: true,
        tactical: false,
        side: 0.0,
        yaw: 0.0,
        pitch: 0.0,
        slide: false,
        slide_held: false,
        jump: false,
        jump_held: false,
        dodge: false,
        grapple: false,
        air_jump: false,
        haste: false,
    };

    #[test]
    fn a_dash_slips_past_the_bellows_mast_on_either_side() {
        let (x, y) = (-364.34, 485.71);
        for side in [-1., 1.] {
            let mut p = at(x + 0.26 * side, y - 0.93);
            for i in 0..16 {
                p.step(Control {
                    dodge: i == 0,
                    ..RUN
                });
                assert!(
                    (p.x - x).powi(2) + (p.y - y).powi(2) >= 0.52 * 0.52,
                    "{i} {p:?}"
                );
                assert!((p.x - x) * side > 0.);
            }
            assert!(p.y > y + 0.8, "{p:?}");
        }
    }

    #[test]
    fn sluice_yard_ore_skip_stops_a_sprint_and_supports_a_jump() {
        // Pixel 7, from the eastern Rust Ridge entry. The old camera
        // travelled straight through the load at the height of the hopper.
        let (x, y) = (211.88892, 508.45898);
        let mut p = at(x, y - 5.);
        advance(&mut p, RUN, 26);
        assert!(p.y < y - 1.5, "ran through the hopper at {},{}", p.x, p.y);
        let z = world::floor(x, y);
        assert!(z > world::ground(x, y) + 1.7);
        let mut drop = at(x, y);
        drop.z = z + 4.;
        drop.grounded = false;
        advance(&mut drop, Control::default(), 80);
        assert!(drop.grounded && (drop.z - z).abs() < 0.01);
        let mut jump = at(x, y - 4.);
        advance(&mut jump, RUN, 5);
        jump.step(Control {
            jump: true,
            jump_held: true,
            ..RUN
        });
        let mut climbed = false;
        for _ in 0..68 {
            jump.step(Control {
                jump_held: true,
                ..RUN
            });
            climbed |= jump.grounded && (jump.z - z).abs() < 0.01;
        }
        assert!(climbed, "failed to mount the load {jump:?}");
    }

    #[test]
    fn accelerate_steer_and_settle_without_a_diagonal_boost() {
        let mut p = Motion::default();
        let walk = Control {
            forward: 1.0,
            ..Control::default()
        };
        p.step(walk);
        assert!((0.1..2.0).contains(&p.speed()));
        advance(&mut p, walk, 20);
        let mut diagonal = Motion::default();
        advance(&mut diagonal, Control { side: 1.0, ..walk }, 21);
        assert!((p.speed() - diagonal.speed()).abs() < 0.001);
        assert_eq!(p.mode(), "WALK");
        advance(&mut p, RUN, 16);
        assert_eq!(p.mode(), "SPRINT");
        let fast = Control {
            tactical: true,
            ..RUN
        };
        advance(&mut p, fast, 18);
        assert_eq!(p.mode(), "TAC SPRINT");
        let speed = p.speed();
        advance(
            &mut p,
            Control {
                haste: true,
                ..fast
            },
            15,
        );
        assert!(p.speed() > speed && p.fov > 0.05);
        advance(&mut p, Control::default(), 90);
        assert!(p.speed() < 0.01 && p.fov < 0.001 && p.roll.abs() < 0.001);
        p.step(Control {
            yaw: FRAC_PI_2,
            ..walk
        });
        assert!(p.vx > 0.0 && p.vy.abs() < 0.001);
    }

    #[test]
    fn slide_lowers_view_then_jump_preserves_boost_and_dodge_can_redirect() {
        let mut p = Motion::default();
        p.step(Control {
            slide: true,
            ..Control::default()
        });
        assert_ne!(p.mode(), "SLIDE");
        advance(&mut p, RUN, 24);
        let entry = p.speed();
        p.step(Control { slide: true, ..RUN });
        advance(&mut p, RUN, 8);
        assert_eq!(p.mode(), "SLIDE");
        assert!(p.eye() < 1.18 && p.speed() > entry);
        let boosted = p.speed();
        p.step(Control { jump: true, ..RUN });
        assert!(p.vz > 7.0 && p.speed() >= boosted - 0.1 && !p.grounded);
        p.step(Control {
            side: -1.0,
            dodge: true,
            ..Control::default()
        });
        assert!(p.dodging() && p.vx < -15.0);
        p.step(Control {
            side: 1.0,
            dodge: true,
            ..Control::default()
        });
        assert!(p.vx < -15.0, "no second dodge during cooldown");
        advance(&mut p, Control::default(), 44);
        assert!(p.grounded && p.dodge_cooldown == 0);
    }

    #[test]
    fn jumps_have_variable_height_a_single_unlockable_air_jump_and_input_buffering() {
        let jump = Control {
            jump: true,
            jump_held: true,
            ..Control::default()
        };
        let hold = Control {
            jump: false,
            ..jump
        };
        let mut p = Motion::default();
        p.step(jump);
        let mut tapped = p;
        advance(&mut p, hold, 19);
        advance(&mut tapped, Control::default(), 19);
        assert!(p.z > 1.3 && tapped.z + 0.25 < p.z);
        p.step(jump);
        assert!(p.vz < 1.0);
        p.step(Control {
            air_jump: true,
            ..jump
        });
        assert!(p.vz > 7.0);
        advance(&mut p, hold, 8);
        let before = p.vz;
        p.step(Control {
            air_jump: true,
            ..jump
        });
        assert!(p.vz < before);
        for _ in 0..60 {
            if p.vz < 0.0 && p.z < 0.35 {
                break;
            }
            p.step(hold);
        }
        assert!(!p.grounded);
        p.step(jump);
        advance(&mut p, hold, 4);
        assert!(p.vz > 5.0, "jump tapped just before landing should fire");
    }

    #[test]
    fn ledge_requires_facing_the_edge_and_jump_intent() {
        let mut p = at(-6.0, 2.5);
        advance(&mut p, RUN, 20);
        assert!(p.y < 4.0 && p.grounded && p.z < 0.3);
        let mut strafing = p;
        let side = Control {
            yaw: FRAC_PI_2,
            side: -1.0,
            jump_held: true,
            ..Control::default()
        };
        strafing.step(Control { jump: true, ..side });
        advance(&mut strafing, side, 42);
        assert!(strafing.y < 4.0 && strafing.grounded);
        p.step(Control { jump: true, ..RUN });
        advance(
            &mut p,
            Control {
                jump_held: true,
                ..RUN
            },
            5,
        );
        assert_eq!(p.mode(), "MANTLE");
        let mut loaded = data::decode::<Motion>(&data::encode(&p)).unwrap();
        for m in [&mut loaded, &mut p] {
            advance(m, RUN, 20);
        }
        assert_eq!(loaded, p);
        assert!(p.grounded && p.y > 4.0 && (p.z - 1.6).abs() < 0.001);
        for _ in 0..45 {
            p.step(RUN);
            if !p.grounded {
                break;
            }
        }
        assert!(!p.grounded);
        advance(&mut p, RUN, 2);
        p.step(Control { jump: true, ..RUN });
        assert!(p.vz > 7.0, "coyote jump after stepping off a ledge");
    }

    const CLIMB: Control = Control {
        yaw: FRAC_PI_2,
        jump_held: true,
        ..RUN
    };

    #[test]
    fn wall_climb_flows_from_jump_to_roof_and_survives_restore() {
        // Cover a standing jump, a running approach at each speed and a
        // late catch on the descending side of the jump.
        for (x, speed, sprint, tactical) in [
            (4.18, 0., false, false),
            (2.3, 5.6, false, false),
            (0.8, 9.6, true, false),
            (-1., 9.6, true, false),
            (0., 13.2, true, true),
        ] {
            let mut p = at(x, 8.);
            p.vx = speed;
            let input = Control {
                sprint,
                tactical,
                ..CLIMB
            };
            p.step(Control {
                jump: true,
                ..input
            });
            let mut saved: Option<Motion> = None;
            let mut pull = 0;
            let mut vault = 0;
            for _ in 0..95 {
                let z = p.z;
                p.step(input);
                assert!((p.z - z).abs() < 0.3, "discontinuity at {p:?}");
                if let Some(copy) = &mut saved {
                    copy.step(input);
                    assert_eq!(*copy, p);
                }
                if p.mode() == "WALL CLIMB" {
                    assert!(p.x <= 4.181 && p.x > 3.9);
                    pull += 1;
                    if pull == 8 {
                        saved = Some(data::decode(&data::encode(&p)).unwrap());
                    }
                }
                vault += (p.mode() == "MANTLE") as i32;
                if p.grounded {
                    break;
                }
            }
            assert!(
                (12..=40).contains(&pull) && vault == 16,
                "approach {x} at {speed}, pull {pull}, vault {vault}, {p:?}"
            );
            assert!(p.grounded && p.x > 5. && (p.z - 6.).abs() < 0.001, "{p:?}");
            assert!(p.vx > 3., "keep moving onto the roof");
        }
    }

    #[test]
    fn wall_climb_runs_out_on_a_cliff_and_recharges_only_on_landing() {
        let input = Control {
            jump_held: true,
            ..RUN
        };
        let mut p = at(-14., 29.68);
        let floor = p.z;
        for _ in 0..2 {
            let mut peak = 0_f32;
            let mut frames = 0;
            for tick in 0..132 {
                p.step(Control {
                    jump: tick == 0,
                    ..input
                });
                peak = peak.max(p.z - floor);
                frames += (p.mode() == "WALL CLIMB") as u32;
                if tick > 1 && p.grounded {
                    break;
                }
            }
            assert!((4.5..5.4).contains(&peak), "rise {peak} on {p:?}");
            assert!((28..=40).contains(&frames));
            assert!(p.grounded && (p.z - floor).abs() < 0.02);
        }
    }

    #[test]
    fn wall_climb_requires_intent_and_preserves_the_short_hop() {
        for input in [
            Control {
                jump_held: false,
                ..CLIMB
            },
            Control {
                forward: 0.,
                ..CLIMB
            },
            Control {
                yaw: 0.,
                side: 1.,
                forward: 0.,
                ..CLIMB
            },
            Control {
                slide_held: true,
                ..CLIMB
            },
            Control {
                pitch: -1.2,
                ..CLIMB
            },
        ] {
            let mut p = at(4.18, 8.);
            for tick in 0..65 {
                p.step(Control {
                    jump: tick == 0,
                    ..input
                });
                assert_ne!(p.mode(), "WALL CLIMB");
                assert!(p.z < 1.6);
            }
            assert!(p.grounded);
        }
    }

    #[test]
    fn wall_climb_can_drop_kick_dash_or_hook_without_a_second_free_climb() {
        let mut up = at(4.18, 8.);
        up.step(Control {
            jump: true,
            ..CLIMB
        });
        advance(&mut up, CLIMB, 22);
        assert_eq!(up.mode(), "WALL CLIMB");
        for cancel in [
            Control {
                jump_held: false,
                ..CLIMB
            },
            Control {
                forward: 0.,
                ..CLIMB
            },
            Control {
                yaw: -FRAC_PI_2,
                ..CLIMB
            },
            Control {
                slide_held: true,
                ..CLIMB
            },
        ] {
            let mut drop = up;
            drop.step(cancel);
            assert_eq!(drop.mode(), "AIR");
            for _ in 0..32 {
                drop.step(CLIMB);
                assert_ne!(drop.mode(), "WALL CLIMB");
                assert!(drop.z < up.z + 0.4);
            }
        }
        let mut kick = up;
        advance(
            &mut kick,
            Control {
                jump_held: false,
                ..CLIMB
            },
            4,
        );
        kick.step(Control {
            jump: true,
            air_jump: true,
            ..CLIMB
        });
        assert!(
            kick.vx < -6. && kick.vz > 8. && !kick.spent_jump,
            "{kick:?}"
        );
        let mut dash = up;
        dash.step(Control {
            dodge: true,
            yaw: 0.,
            ..CLIMB
        });
        assert!(dash.dodging() && dash.vy > 16.);
        let mut swing = up;
        swing.step(Control {
            grapple: true,
            yaw: -0.55,
            pitch: 0.38,
            ..CLIMB
        });
        assert_eq!(swing.mode(), "GRAPPLE", "{swing:?}");
    }

    #[test]
    fn turning_in_from_a_wall_run_allows_one_climb_and_a_fresh_air_jump() {
        let mut p = at(4.1, 6.);
        advance(&mut p, RUN, 15);
        p.step(Control {
            jump: true,
            jump_held: true,
            ..RUN
        });
        advance(
            &mut p,
            Control {
                jump_held: true,
                ..RUN
            },
            8,
        );
        assert_eq!(p.mode(), "WALL RUN");
        advance(&mut p, CLIMB, 8);
        assert_eq!(p.mode(), "WALL CLIMB");
        let release = Control {
            forward: 0.,
            ..Control::default()
        };
        advance(&mut p, release, 10);
        p.step(Control {
            jump: true,
            jump_held: true,
            air_jump: true,
            ..release
        });
        assert!(p.spent_jump && p.vz > 8. && !p.on_wall());
        for _ in 0..52 {
            p.step(CLIMB);
            assert!(!p.climbing());
            if p.grounded {
                break;
            }
        }
    }

    #[test]
    fn wall_climb_does_not_cancel_a_fast_fall_launch_or_swing() {
        for vz in [-24., -9., 14., 23.] {
            let mut p = at(4.18, 8.);
            p.z = 2.;
            p.grounded = false;
            p.vz = vz;
            p.step(CLIMB);
            assert_eq!(p.mode(), "AIR", "{p:?}");
            assert!((p.vz - (vz - 26. * DT)).abs() < 0.001);
        }
        let mut p = at(4.18, 8.);
        p.z = 2.;
        p.grounded = false;
        p.tether = world::anchor(p.x, p.y, p.eye(), [-14., 22., 9.]);
        assert!(p.tether.is_some());
        p.rope = 28.;
        p.step(Control {
            grapple: true,
            ..CLIMB
        });
        assert_eq!(p.mode(), "GRAPPLE");
    }

    #[test]
    fn wall_run_works_in_both_directions_and_kicks_away() {
        for (y, yaw) in [(6.0, 0.0), (22.0, PI)] {
            let mut p = at(4.1, y);
            let input = Control { yaw, ..RUN };
            advance(&mut p, input, 15);
            p.step(Control {
                jump: true,
                ..input
            });
            advance(&mut p, input, 30);
            assert_eq!(p.mode(), "WALL RUN");
            assert!(p.roll.abs() > 0.06 && p.z > 0.4);
            p.step(Control {
                jump: true,
                ..input
            });
            assert!(p.vx < -5.0 && p.vz > 7.0 && p.mode() == "AIR");
        }
    }

    #[test]
    fn grapple_assist_finds_a_real_nearby_edge_and_keeps_precise_hits() {
        let cast = |pitch: f32| {
            let mut p = Motion::default();
            let input = Control {
                yaw: 38_f32.to_radians(),
                pitch: pitch.to_radians(),
                grapple: true,
                ..Control::default()
            };
            let (s, c) = sin_cos(input.yaw);
            let (up, run) = sin_cos(input.pitch);
            let exact = world::anchor(0., 0., p.eye(), [s * run, c * run, up]);
            p.step(input);
            (exact, p)
        };
        for angle in [2., 12., 25., 29.] {
            let (direct, p) = cast(angle);
            assert!(direct.is_some());
            assert_eq!(p.tether, direct);
        }
        let (miss, p) = cast(35.);
        assert!(miss.is_none());
        let to = p
            .tether
            .expect("5 degrees over the roof should catch its lip");
        assert!(world::line_clear([0., 0., EYE], to));
        assert!(
            (to[0] - 4.5).abs() < 0.1 && (to[2] - 6.).abs() < 0.3,
            "{to:?}"
        );
        assert_eq!(p.cast_at, to);
        assert!(p.vz > 7.);
        for angle in [45., 58., 80., 90.] {
            let (_, p) = cast(angle);
            assert_eq!(p.tether, None);
            assert!(p.missed && p.grounded);
        }
    }

    #[test]
    fn grapple_miss_casts_once_and_retracts_even_when_held_or_tapped() {
        for hold in [1, 48] {
            let mut p = Motion::default();
            let mut restored = p;
            for tick in 0..48 {
                let input = Control {
                    grapple: tick < hold,
                    pitch: FRAC_PI_2,
                    ..Control::default()
                };
                p.step(input);
                if tick == 11 {
                    restored = data::decode::<Motion>(&data::encode(&p)).unwrap();
                } else if tick > 11 {
                    restored.step(input);
                    assert_eq!(p, restored);
                }
                assert_eq!(p.tether, None);
                assert!(p.grounded && p.speed() == 0.);
                if tick == 15 {
                    assert!(p.reach >= 14 && p.cast_at[2] > p.eye() + 40.);
                }
                if tick >= 36 {
                    assert_eq!(p.reach, 0);
                    assert_eq!(p.cast_at, [0.; 3]);
                }
            }
        }
    }

    #[test]
    fn a_grapple_on_each_airship_follows_the_fabric_and_survives_restore() {
        let mut tested = 0;
        for ship in crate::landscape::scenery().iter().filter(|d| d.id == 74) {
            let (_, [x, y, z], [k, ..], yaw) = ship.item.placement();
            let (sn, cs) = sin_cos(yaw);
            for side in [-1., 1.] {
                let mut p = Motion::default();
                p.x = x + sn * side * k * 16.;
                p.y = y + cs * side * k * 16.;
                p.z = z - p.eye() + p.z;
                p.grounded = false;
                let mut shadow = p;
                let mut first = [0.; 3];
                for tick in 23..=60 {
                    let ctl = Control {
                        tick,
                        grapple: true,
                        yaw: if side < 0. { yaw } else { yaw + PI },
                        ..Control::default()
                    };
                    p.step(ctl);
                    shadow.step(ctl);
                    assert_eq!(p, shadow, "lost the moving hook on restore");
                    let hit = p.tether.expect("lost the airship before release");
                    assert_eq!(hit, p.cast_at);
                    if tick == 23 {
                        first = hit;
                    }
                    if tick == 39 {
                        shadow = data::decode(&data::encode(&p)).unwrap();
                    }
                    if tick == 60 {
                        let d = (first[0] - hit[0])
                            .hypot(first[1] - hit[1])
                            .hypot(first[2] - hit[2]);
                        assert!(
                            d > 0.008 && d < 1.,
                            "rope slipped on the balloon at {x},{y} ({d}m)"
                        );
                    }
                }
                p.step(Control {
                    tick: 61,
                    ..Control::default()
                });
                assert!(p.tether.is_none());
                tested += 1;
            }
        }
        assert_eq!(tested, 6);
    }

    #[test]
    fn grapple_on_a_cliff_swings_and_carries_momentum() {
        let mut p = Motion::default();
        let cast = Control {
            grapple: true,
            yaw: -0.41,
            pitch: 0.37,
            ..RUN
        };
        advance(&mut p, cast, 28);
        let anchor = p.tether.unwrap();
        assert!(p.speed() > 12.0 && p.z > 0.6);
        let mut loaded = data::decode::<Motion>(&data::encode(&p)).unwrap();
        for m in [&mut p, &mut loaded] {
            advance(
                m,
                Control {
                    side: -0.45,
                    ..cast
                },
                35,
            );
        }
        assert_eq!(p, loaded);
        assert!(p.x < 0. && p.to_hook(anchor).length() < 20., "{p:?}");
        let speed = p.speed();
        let mut launch = p;
        p.step(RUN);
        assert!(p.tether.is_none() && p.speed() >= speed - 0.15);
        launch.step(Control { jump: true, ..cast });
        assert!(launch.tether.is_none() && launch.vz > 5.0);
        advance(&mut launch, cast, 3);
        assert!(
            launch.tether.is_none(),
            "release trigger before casting again"
        );
    }

    #[test]
    fn grapple_cast_recovers_smoothly_after_an_interrupted_swing() {
        let mut p = Motion::default();
        let cast = Control {
            grapple: true,
            yaw: -0.41,
            pitch: 0.37,
            ..RUN
        };
        advance(&mut p, cast, 12);
        let anchor = p.tether.unwrap();
        assert_eq!(p.reach, 12);
        let mut restored = data::decode::<Motion>(&data::encode(&p)).unwrap();
        for arm in [&mut p, &mut restored] {
            arm.step(Control { jump: true, ..cast });
            assert_eq!(arm.reach, 11);
            assert_eq!(arm.cast_at, anchor);
            assert!(arm.tether.is_none());
            advance(arm, RUN, 11);
            assert_eq!(arm.reach, 0);
            assert_eq!(arm.cast_at, [0.; 3]);
        }
        assert_eq!(p, restored);
    }

    #[test]
    fn wading_slows_travel_and_pads_launch_even_without_jump_held() {
        let mut water = at(-14.0, 21.0);
        advance(&mut water, RUN, 10);
        assert!(water.wet && water.mode() == "WADE" && water.speed() < 8.0);
        let mut p = at(3.0, 26.0);
        let base = p.z;
        p.step(RUN);
        assert!(p.vz > 20.0 && !p.grounded);
        advance(&mut p, RUN, 50);
        assert!((9.0..12.0).contains(&(p.z - base)));
    }

    #[test]
    fn collision_catches_high_speed_dashes_and_preserves_motion_along_the_wall() {
        let mut p = at(3.8, 10.0);
        p.vx = 30.0;
        p.vy = 9.0;
        for _ in 0..20 {
            p.step(Control { side: 1.0, ..RUN });
            assert!(p.x <= 4.5 - RADIUS + 0.001 && p.z < 0.1);
        }
        assert!(p.y > 11.0 && p.vx == 0.0);
    }

    #[test]
    fn tapping_slide_during_touchdown_preserves_incoming_speed() {
        let mut p = Motion::default();
        advance(&mut p, RUN, 18);
        p.step(Control { jump: true, ..RUN });
        for _ in 0..50 {
            p.step(RUN);
            if p.vz < 0.0 && p.z < 0.35 {
                break;
            }
        }
        assert!(!p.grounded);
        p.step(Control { slide: true, ..RUN });
        advance(&mut p, RUN, 6);
        assert!(p.grounded && p.mode() == "SLIDE" && p.speed() > 11.0);
    }

    #[test]
    fn held_slide_catches_the_first_landing_tick_once_at_walk_and_sprint() {
        for sprint in [false, true] {
            let mut p = Motion::default();
            let pace = Control { sprint, ..RUN };
            advance(&mut p, pace, 14);
            p.step(Control {
                jump: true,
                jump_held: true,
                ..pace
            });
            let held = Control {
                jump_held: true,
                slide_held: true,
                ..pace
            };
            p.step(Control {
                slide: true,
                ..held
            });
            advance(&mut p, held, 13);
            assert!(!p.grounded && p.slide_buffer == 0);
            let mut released = p;
            for _ in 0..45 {
                if p.grounded {
                    break;
                }
                p.step(held);
                released.step(Control {
                    slide_held: false,
                    ..held
                });
            }
            assert_eq!(p.mode(), "SLIDE", "held through impact");
            assert!(p.speed() > released.speed() + 3.);
            assert!(
                released.grounded && released.mode() != "SLIDE",
                "expired tap"
            );
            advance(&mut p, held, 75);
            assert!(p.grounded && p.mode() != "SLIDE", "holding must not repeat");
        }
    }

    #[test]
    fn slide_jump_can_land_low_before_impulse_cooldown() {
        let mut p = Motion::default();
        let held = Control {
            slide_held: true,
            ..RUN
        };
        advance(&mut p, RUN, 12);
        p.step(Control {
            slide: true,
            ..held
        });
        p.step(Control { jump: true, ..held });
        let takeoff = p.speed();
        for _ in 0..45 {
            p.step(held);
            if p.grounded {
                break;
            }
        }
        assert_eq!(p.mode(), "SLIDE");
        assert!(p.speed() <= takeoff + 0.01, "no free second impulse");
    }

    #[test]
    fn lift_routes_carry_momentum_over_each_headwall_and_survive_a_restore() {
        for site in [0, 1, 3, 4, 5, 7, 9, 10, 11, 12, 13, 14] {
            let [x, y] = world::FALLS[site];
            let lip = world::floor(x, y + 6.);
            for (dx, speed) in [(-1., 5.6), (0., 9.6), (1., 13.2), (0., 19.)] {
                let mut p = at(x + dx, y + 19.5);
                p.vy = -speed;
                let mut twin = p;
                let mut entry = None;
                let mut above = false;
                let mut high = p.z;
                for tick in 1..=165 {
                    let input = Control {
                        tick,
                        yaw: PI,
                        forward: 1.,
                        sprint: speed >= 9.,
                        tactical: speed >= 13.,
                        ..Control::default()
                    };
                    p.step(input);
                    twin.step(input);
                    assert_eq!(p, twin, "pressure route {site}, frame {tick}");
                    if entry.is_none() && p.vz > 23.5 {
                        // Ordinary ground friction still applies before
                        // contact. Preserve the speed at the turbine.
                        assert!(p.vy < -speed * 0.88);
                        entry = Some(p.vy);
                        twin = data::decode(&data::encode(&p)).unwrap();
                    }
                    high = high.max(p.z);
                    if entry.is_some() && p.z < lip && p.vz > 0. {
                        assert!(p.y > y + 13.9, "pushed into wall at {site}, {tick}");
                    }
                    if p.y < y + 11. && p.z > lip + 1. && !above {
                        assert!(p.vy <= entry.unwrap() + 0.01, "lost speed {site}, {}", p.vy);
                        above = true;
                    }
                    if entry.is_some() && p.grounded {
                        break;
                    }
                }
                assert!(
                    entry.is_some() && above && (4.8..6.8).contains(&(high - lip)),
                    "site {site}, speed {speed}, peak {high}, lip {lip}, at {},{}",
                    p.x,
                    p.y
                );
            }
        }
    }

    #[test]
    fn running_from_the_road_reaches_every_pressure_lift() {
        for lift in world::spillway::lifts() {
            let [x, y, _] = lift.plate;
            for dx in [-1., 0., 1.] {
                for speed in [5.6, 9.6, 13.2] {
                    let mut p = at(x + dx, y + 11.);
                    p.vy = -speed;
                    for tick in 1..=180 {
                        p.step(Control {
                            tick,
                            yaw: PI,
                            forward: 1.,
                            sprint: speed >= 9.,
                            tactical: speed >= 13.,
                            ..Default::default()
                        });
                        if p.updraft.is_some() {
                            break;
                        }
                    }
                    assert!(
                        p.updraft.is_some(),
                        "missed turbine {x},{y} from {dx} at {speed} m/s, ended at {},{},{}",
                        p.x,
                        p.y,
                        p.z
                    );
                }
            }
        }
    }

    #[test]
    fn updrafts_yield_to_grappling_steering_and_air_dodges() {
        for lift in world::spillway::lifts() {
            let [x, y, _] = lift.plate;
            let mut p = at(x, y);
            advance(&mut p, Control::default(), 5);
            assert_eq!(p.mode(), "UPDRAFT");
            let mut swing = p;
            swing.step(Control {
                grapple: true,
                yaw: PI,
                pitch: 0.39,
                ..Control::default()
            });
            assert_eq!(swing.mode(), "GRAPPLE", "cannot hook from {x},{y}");
            assert!(swing.updraft.is_none());
            let mut dash = p;
            dash.step(Control {
                dodge: true,
                side: 1.,
                ..Control::default()
            });
            assert!(dash.vx > 18. && dash.vz > 0. && dash.updraft.is_none());
            let turn = Control {
                side: -1.,
                sprint: true,
                ..Control::default()
            };
            advance(&mut p, turn, 45);
            assert!(p.x < x - 3.9 && p.vx < -8. && p.updraft.is_none());
        }
    }

    #[test]
    fn every_pad_launches_once_then_rearms_after_walking_off() {
        for &[x, y, z] in world::pads() {
            let mut p = at(x, y);
            p.step(Control::default());
            assert!(p.vz > 20.0, "inert plate at {x}, {y}");
            let air_ticks = (p.vz * 120. / 26.).ceil() as usize;
            assert!(air_ticks < 270);
            advance(&mut p, Control::default(), air_ticks + 16);
            assert!(
                p.grounded && (p.z - z).abs() < 0.01,
                "repeated launch at {x}, {y}"
            );
        }
        let mut p = at(3., 26.);
        advance(&mut p, Control::default(), 125);
        advance(&mut p, RUN, 17);
        assert!(p.grounded);
        advance(&mut p, Control { yaw: PI, ..RUN }, 30);
        assert!(!p.grounded && p.vz > 0.0);
    }

    #[test]
    fn every_crossroads_has_multiple_exits_at_walk_and_tactical_speed() {
        for [x, y] in world::STARTS {
            for tactical in [false, true] {
                let mut exits = 0;
                for octant in 0..8 {
                    let mut p = at(x, y);
                    let walk = Control {
                        yaw: octant as f32 * PI * 0.25,
                        forward: 1.,
                        tactical,
                        ..Control::default()
                    };
                    advance(&mut p, walk, if tactical { 63 } else { 126 });
                    if Vec2::new(p.x - x, p.y - y).length() >= 10. {
                        exits += 1;
                    }
                }
                assert!(
                    exits >= 3,
                    "only {exits} exits from {x},{y}, tactical={tactical}"
                );
            }
        }
    }

    #[test]
    fn terrain_and_camera_hold_up_under_mixed_input_at_every_cliff() {
        use exact_game_core::math::atan2;
        for (index, b) in world::blocks().iter().enumerate() {
            let (x, y, z) = (b.x, b.y - b.hy, b.top - 0.2);
            let mut p = at(x, (y - 7.).max(-140.));
            p.z = support(p.x, p.y);
            for n in 0..200 {
                let yaw = if n < 75 {
                    atan2(x - p.x, y - p.y)
                } else {
                    index as f32 + 0.014 * n as f32
                };
                let horizontal = Vec2::new(x - p.x, y - p.y).length();
                let pitch = atan2(z - p.eye(), horizontal);
                let before = p;
                p.step(Control {
                    yaw,
                    pitch,
                    forward: 1.,
                    side: if index % 2 == 0 { 0.3 } else { -0.3 },
                    tactical: true,
                    haste: true,
                    jump: n % 41 == 0,
                    jump_held: n % 41 < 20,
                    dodge: n % 69 == 27,
                    slide: n % 97 == 90,
                    grapple: n < 68,
                    air_jump: true,
                    ..Control::default()
                });
                let travel = Vec2::new(p.x - before.x, p.y - before.y).length();
                assert!(
                    travel <= 32.1 * DT && p.speed() < 32.01,
                    "discontinuity {index} {n} {p:?}"
                );
                assert!(
                    p.z + 0.0002 >= support(p.x, p.y),
                    "penetration {index} {n} {p:?}"
                );
                assert!((0.6..2.1).contains(&(p.eye() - p.z)));
                assert!(p.roll.abs() <= 0.16 && p.fov <= 0.21);
                assert!((-500.0..=500.0).contains(&p.x) && (-140.0..=860.0).contains(&p.y));
            }
        }
    }

    #[test]
    fn spans_catch_descents_allow_walks_and_release_at_the_edges() {
        let mut kinds = [false; 2];
        for s in world::spans() {
            let [x, y, z] = s.center;
            let [u, v] = s.axis;
            let height = if s.arch() {
                z + s.height * 1.16
            } else {
                z - 1.785
            };
            if height < support(x, y) + 6. {
                continue;
            }
            kinds[usize::from(s.arch())] = true;
            let mut p = Motion {
                x,
                y,
                z: height + 0.3,
                vz: -30.,
                grounded: false,
                ..Motion::default()
            };
            p.step(Control::default());
            assert!(
                p.grounded && (p.z - height).abs() < 0.03,
                "landing {s:?} {p:?}"
            );
            for _ in 0..22 {
                p.step(Control {
                    side: u,
                    forward: v,
                    ..RUN
                });
                assert!(p.grounded, "walking {s:?}");
            }
            p.vx = 0.;
            p.vy = 0.;
            // Leaving a town bridge can land us on a rising street before
            // tick 58. Check the release itself and any landing below it.
            let mut released = false;
            for _ in 0..58 {
                p.step(Control {
                    side: -v,
                    forward: u,
                    ..RUN
                });
                released |= !p.grounded && p.vz < 0. && p.z < height - 0.3;
            }
            assert!(released && p.z < height - 0.3, "walking off {s:?} at {p:?}");
            if p.grounded {
                assert!(
                    (p.z - support(p.x, p.y)).abs() < 0.03,
                    "unsupported landing {s:?} {p:?}"
                );
            }
            let mut q = Motion {
                x,
                y,
                z: height - 2.5,
                vz: 2.,
                grounded: false,
                ..Motion::default()
            };
            advance(
                &mut q,
                Control {
                    side: -v,
                    forward: u,
                    ..RUN
                },
                17,
            );
            assert!(!q.grounded && q.z < height - 2., "passing under {s:?}");
        }
        assert_eq!(kinds, [true, true]);
    }
}

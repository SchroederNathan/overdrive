//! Fixed-step motion, animation clocks and target scoring for the practice range.
use exact_game_core::{
    math::{sin, sin_cos, sqrt, tan},
    Data, Input, Player,
};
use exact_game_input::{AxisConfig, Bindings, Composite, POINTER_MOTION};
use std::f32::consts::{PI, TAU};

const CAPACITY: u32 = 24;
const SHOT_PERIOD: u32 = 7;
const NEVER: u32 = 999;
const EYE: f32 = 1.65;
const TARGET_RADIUS: f32 = 0.64;
const MAX_PITCH: f32 = 89.0 * PI / 180.0;

#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct State {
    pub time: u32,
    pub x: f32,
    pub y: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub sway_x: f32,
    pub sway_y: f32,
    pub walk: f32,
    pub stride: f32,
    pub ammo: u32,
    pub shots: u32,
    /// Elapsed ticks since the last shot. Zero is the first visible frame.
    pub flash: u32,
    /// One-based clip positions. Zero means the clip is inactive.
    pub reload: u32,
    pub inspect: u32,
    pub gloves: u32,
    pub recovery: u32,
    queued_reload: bool,
    pub hits: u32,
    pub impact: [u32; 3],
}

impl Default for State {
    fn default() -> Self {
        Self {
            time: 0,
            x: 0.0,
            y: 0.0,
            yaw: 0.0,
            pitch: 0.0,
            sway_x: 0.0,
            sway_y: 0.0,
            walk: 0.0,
            stride: 0.0,
            ammo: CAPACITY,
            shots: 0,
            flash: NEVER,
            reload: 0,
            inspect: 0,
            gloves: 0,
            recovery: 0,
            queued_reload: false,
            hits: 0,
            impact: [NEVER; 3],
        }
    }
}

impl State {
    /// Scoring and drawing use the same centers, including each target's bob.
    pub fn targets(&self) -> [[f32; 3]; 3] {
        let t = self.time as f32 / 60.0;
        [
            [-4.6, 9.0, 2.1 + 0.10 * sin(1.9 * t + 0.5)],
            [0.0, 12.0, EYE + 0.10 * sin(2.2 * t)],
            [4.3, 9.5, 2.45 + 0.10 * sin(2.0 * t + 2.3)],
        ]
    }

    /// All target planes are beyond the +Y edge of the walkable platform.
    fn aimed_target(&self) -> Option<usize> {
        let (right, forward) = sin_cos(self.yaw);
        if forward <= 0.0 {
            return None;
        }
        let rise = tan(self.pitch);
        self.targets().into_iter().position(|[x, y, z]| {
            let distance = (y - self.y) / forward;
            let dx = self.x + distance * right - x;
            let dz = EYE + distance * rise - z;
            dx * dx + dz * dz <= TARGET_RADIUS * TARGET_RADIUS
        })
    }

    fn motion(&mut self, [dx, dy]: [f32; 2], [side, forward]: [f32; 2]) {
        // Keep the angle small across repeated turns, even for a whole
        // revolution's worth of mouse samples delivered in one tick.
        let mut yaw = (self.yaw + dx) % TAU;
        if yaw >= PI {
            yaw -= TAU;
        } else if yaw < -PI {
            yaw += TAU;
        }
        let pitch = (self.pitch + dy).clamp(-MAX_PITCH, MAX_PITCH);
        let lag = |old: f32, delta: f32| old * 0.8 + 0.2 * (delta * 35.0).clamp(-1.0, 1.0);
        self.sway_x = lag(self.sway_x, dx);
        self.sway_y = lag(self.sway_y, pitch - self.pitch);
        self.yaw = yaw;
        self.pitch = pitch;

        // Rotate the walk axes into the room, keeping diagonals at walking speed.
        let (s, c) = sin_cos(yaw);
        let speed = 0.048;
        let scale = speed / sqrt(side * side + forward * forward).max(1.0);
        let x = (self.x + scale * (side * c + forward * s)).clamp(-2.0, 2.0);
        let y = (self.y + scale * (forward * c - side * s)).clamp(-1.5, 1.5);
        let travel = sqrt((x - self.x) * (x - self.x) + (y - self.y) * (y - self.y));
        self.walk += 0.16 * ((travel / speed).min(1.0) - self.walk);
        self.stride = (self.stride + travel * 3.8) % TAU;
        self.x = x;
        self.y = y;
    }

    /// Advance exactly one tick and return the shot and hit cue edges.
    pub fn step(&mut self, input: &Input) -> (bool, bool) {
        let controls = input.player(Player(0));
        self.time = self.time.wrapping_add(1);
        self.motion(controls.axis("look"), controls.axis("move"));
        self.flash = self.flash.saturating_add(1).min(NEVER);
        for age in &mut self.impact {
            *age = age.saturating_add(1).min(NEVER);
        }

        let mut fire = controls.pressed("fire") | controls.held("fire");
        let mut reload = controls.pressed("reload") && self.ammo < CAPACITY;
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
                return (false, false);
            }
            self.recovery = 0;
            reload = self.queued_reload;
            self.queued_reload = false;
            fire = !reload;
        } else if (fire || reload) && (self.inspect > 4 || self.gloves > 4) {
            self.recovery = 1;
            self.queued_reload = reload;
            return (false, false);
        }
        if self.ammo == 0 && self.flash < SHOT_PERIOD {
            return (false, false);
        }
        if self.reload > 0 || self.ammo == 0 || reload {
            self.inspect = 0;
            self.gloves = 0;
            self.reload += 1;
            if self.reload == 72 {
                self.ammo = CAPACITY;
            }
            return (false, false);
        }

        if fire {
            self.inspect = 0;
            self.gloves = 0;
            if self.flash < SHOT_PERIOD {
                return (false, false);
            }
            self.flash = 0;
            self.ammo -= 1;
            self.shots = self.shots.saturating_add(1);
            let target = self.aimed_target();
            if let Some(index) = target {
                self.hits = self.hits.saturating_add(1);
                self.impact[index] = 0;
            }
            return (true, target.is_some());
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
        (false, false)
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
        ("fire", "Space"),
        ("reload", "KeyR"),
        ("inspect", "KeyF"),
        ("gloves", "KeyG"),
    ] {
        keys.bind_action(player, action, key).unwrap();
    }
    keys.validate().unwrap();
    keys
}

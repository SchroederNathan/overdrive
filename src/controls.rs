//! Resolve device preferences before sharing a command. Solo retains full precision.
use crate::preferences::Preferences;
use exact_game_core::{PlayerInput, PointerPhase};
use exact_game_net::Controls;

const BUTTONS: [&str; 26] = [
    "fire", "punch", "grapple", "jump", "sprint", "tactical", "slide", "dodge", "build", "next",
    "cycle", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "deploy",
    "map", "retry", "reload", "inspect", "gloves",
];
pub const ACTIONS: u32 = (1 << BUTTONS.len()) - 1;
pub fn button(action: &str) -> u32 {
    BUTTONS
        .iter()
        .position(|&a| a == action)
        .map_or(0, |bit| 1 << bit)
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Pad {
    pub movement: [f32; 2],
    pub look: [f32; 2],
    held: u32,
    pressed: u32,
}

impl Pad {
    pub fn read(c: PlayerInput<'_>, prefs: Preferences, shopping: bool) -> Self {
        let mut pad = Self {
            movement: c.axis("move"),
            look: c.axis("look"),
            ..Self::default()
        };
        let hook = ["next", "hook_z", "hook_h"][prefs.hook as usize];
        for (bit, name) in BUTTONS.into_iter().enumerate() {
            if c.held(name) || name == "grapple" && c.held(hook) {
                pad.held |= 1 << bit;
            }
            if c.pressed(name) || name == "grapple" && c.pressed(hook) {
                pad.pressed |= 1 << bit;
            }
        }
        if !shopping {
            if c.held("touch_look") || c.pressed("touch_look") {
                for p in c.pointers() {
                    if p.phase == PointerPhase::Move {
                        pad.look[0] +=
                            (p.position[0] as f32 - p.view_size[0] as f32 * 0.5) * (0.006 / 64.);
                        pad.look[1] -=
                            (p.position[1] as f32 - p.view_size[1] as f32 * 0.5) * (0.006 / 64.);
                    }
                }
            }
            let sensitivity = f32::from(prefs.sensitivity) / 100.;
            pad.look[0] *= sensitivity;
            pad.look[1] *= if prefs.invert != 0 {
                -sensitivity
            } else {
                sensitivity
            };
        }
        pad
    }
    pub fn held(self, action: &str) -> bool {
        self.held & button(action) != 0
    }
    pub fn pressed(self, action: &str) -> bool {
        self.pressed & button(action) != 0
    }
    pub fn pack(self) -> Controls {
        Controls {
            held: self.held,
            pressed: self.pressed,
            movement: self
                .movement
                .map(|v| quantize(v.clamp(-1., 1.) * 127.) as i8),
            look: self.look.map(|v| quantize(v * 8192.) as i16),
        }
    }
    pub fn unpack(input: Controls) -> Self {
        Self {
            held: input.held,
            pressed: input.pressed,
            movement: input.movement.map(|v| f32::from(v) / 127.),
            look: input.look.map(|v| f32::from(v) / 8192.),
        }
    }
}

fn quantize(x: f32) -> f32 {
    x + if x < 0. { -0.5 } else { 0.5 }
}

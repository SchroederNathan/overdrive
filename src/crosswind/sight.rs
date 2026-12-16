//! Only the collision silhouettes visible at an authoritative snapshot.
//! A view carries no inputs, score, health, ammo or timers to restore.
use super::{Fighter, Match, MAX};
use exact_game_core::math::Vec3;

/// At 60 Hz this bounds the difference between the view and contact to 200 ms.
pub const MAX_AGE: u32 = 12;

#[derive(Clone, Copy, Debug)]
struct Body {
    position: Vec3,
    height: f32,
    deaths: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct Sight {
    tick: u32,
    bodies: [Option<Body>; MAX],
}

impl Sight {
    pub fn capture(m: &Match) -> Self {
        Self {
            tick: m.tick,
            bodies: std::array::from_fn(|i| {
                let q = &m.players[i];
                (i < m.count as usize && m.present(i) && q.active() && q.shield == 0).then(|| {
                    Body {
                        position: q.pawn.pos,
                        height: q.pawn.eye().z - q.pawn.pos.z,
                        deaths: q.deaths,
                    }
                })
            }),
        }
    }

    /// A returning player does not inherit the previous connection's exposure.
    pub fn forget(&mut self, i: usize) {
        self.bodies[i] = None;
    }

    pub fn tick(&self) -> u32 {
        self.tick
    }

    pub(super) fn recent(&self, now: u32) -> bool {
        now.checked_sub(self.tick)
            .is_some_and(|age| (1..=MAX_AGE).contains(&age))
    }

    pub(super) fn pose(&self, i: usize, live: &Fighter) -> Option<(Vec3, f32)> {
        let q = self.bodies[i]?;
        (q.deaths == live.deaths).then_some((q.position, q.height))
    }
}

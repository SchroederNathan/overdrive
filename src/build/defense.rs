//! The stored shield persists between rounds. The dodge guard is spent
//! first and only the remainder of that temporary layer expires.
use crate::State;
use exact_game_core::Data;

pub const SHIELD_CAP: u32 = 30;

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Defense {
    pub(crate) guard_hp: u32,
    guard_time: u32,
}

impl State {
    pub fn stored_shield(&self) -> u32 {
        self.barrier - self.defense.guard_hp
    }

    pub(super) fn shield(&mut self, amount: u32) {
        self.barrier += amount.min(SHIELD_CAP - self.stored_shield());
    }

    pub(super) fn absorb(&mut self, hit: u32) -> u32 {
        let loss = hit.saturating_sub(self.barrier);
        self.defense.guard_hp = self.defense.guard_hp.saturating_sub(hit);
        self.barrier = self.barrier.saturating_sub(hit);
        loss
    }

    pub(super) fn tick_guard(&mut self) {
        if self.has(4) && self.events & 2 != 0 {
            self.barrier = self.stored_shield() + 8;
            self.defense.guard_hp = 8;
            self.defense.guard_time = 60;
        } else if self.defense.guard_time > 0 {
            self.defense.guard_time -= 1;
            if self.defense.guard_time == 0 {
                self.barrier = self.stored_shield();
                self.defense.guard_hp = 0;
            }
        }
    }
}

//! Link distinct movement actions. All clocks count live simulation ticks.
use crate::{motion::Motion, State};
use exact_game_core::Data;

pub(crate) const WINDOW: u8 = 120;
pub(crate) const DURATION: u8 = 240;
pub(crate) const PULSE: u8 = 30;
const SLIDE: u8 = 1;
const JUMP: u8 = 2;
const WALL: u8 = 4;
const VAULT: u8 = 8;
const HOOK: u8 = 16;
const DODGE: u8 = 32;
const PAD: u8 = 64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Drive {
    moves: u8,
    pub window: u8,
    pub active: u8,
    pub pulse: u8,
}

impl Drive {
    pub fn links(self) -> u32 {
        self.moves.count_ones()
    }

    fn advance(&mut self, action: u8) -> bool {
        self.pulse = self.pulse.saturating_sub(1);
        self.active = self.active.saturating_sub(1);
        if self.active > 0 {
            return false;
        }
        self.window = self.window.saturating_sub(1);
        if self.window == 0 {
            self.moves = 0;
        }
        if action == 0 || self.moves & action != 0 {
            return false;
        }
        self.moves |= action;
        self.window = WINDOW;
        if self.links() == 3 {
            self.active = DURATION;
            self.window = 0;
            self.moves = 0;
            return true;
        }
        false
    }
}

impl State {
    pub(crate) fn link_motion(&mut self, prev: Motion) {
        let p = &self.body;
        // Count the action that actually happened, including buffered slides.
        // A hook's upward pull and a launch plate mustn't also score a jump.
        let action = if self.events & 16 != 0 {
            HOOK
        } else if self.events & 32 != 0 {
            SLIDE
        } else if self.events & 2 != 0 {
            DODGE
        } else if p.mode() == "MANTLE" && prev.mode() != "MANTLE" {
            VAULT
        } else if p.on_wall() && !prev.on_wall() {
            // Turning into a climbing pull during a wall run is one link.
            WALL
        } else if self.events & 1 != 0 && p.tether.is_none() {
            if p.vz > 20. {
                PAD
            } else if p.speed() >= 7. {
                JUMP
            } else {
                0
            }
        } else {
            0
        };
        if self.drive.advance(action) {
            self.events |= 1 << 24;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repeat_neither_scores_nor_keeps_a_chain_alive() {
        let mut d = Drive::default();
        d.advance(SLIDE);
        for _ in 0..WINDOW - 1 {
            assert!(!d.advance(SLIDE));
            assert_eq!(d.links(), 1);
        }
        d.advance(WALL);
        assert_eq!(d.links(), 1);
        d.advance(HOOK);
        assert!(d.advance(PAD));
        assert_eq!(d.active, DURATION);
        for _ in 1..DURATION {
            assert!(!d.advance(DODGE));
            assert_eq!(d.links(), 0);
        }
        assert_eq!(d.active, 1);
        d.advance(0);
        assert_eq!(d, Drive::default());
    }

    #[test]
    fn an_overslop_blast_cannot_pay_or_blast_twice() {
        let mut s = State::run(1, 0);
        s.drive.active = DURATION;
        for (b, y) in s.horde.bots.iter_mut().zip([2., 3., 4., 11.]) {
            b.hp = if y == 4. { 100 } else { 10 };
            b.max_hp = b.hp;
            b.y = y;
            b.kind = 2;
        }
        let before = s.horde;
        s.horde.bots[0].hp = 0;
        s.settle(&before);
        assert_eq!((s.kills, s.earned), (2, 8));
        assert_eq!((s.horde.bots[2].hp, s.horde.bots[3].hp), (74, 10));
        assert_eq!(s.drive.pulse, PULSE);
        assert_eq!(s.effects.iter().filter(|e| e.kind == 5).count(), 1);
    }
}

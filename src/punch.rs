//! A short, free left-hand strike. The clock belongs to the player, so a
//! purchase or swap cannot reset recovery or turn one hit into two.
use crate::{powers, world, State};
use exact_game_core::math::Vec3;

pub(crate) const CONTACT: u8 = 9;
pub(crate) const END: u8 = 24;
const BUFFER: u8 = 8;
const REACH: f32 = 2.1;
const DAMAGE: u32 = 42;

impl State {
    /// Movement and casts have first claim on the left hand. Buffer a tap
    /// during their last few ticks, but never release a line to punch.
    pub(crate) fn punch_tick(&mut self, pressed: bool) -> bool {
        if self.punch == END {
            self.punch = 0;
        }
        if pressed {
            self.punch_buffer = BUFFER;
        }
        if self.body.reach != 0 || self.body.brace().is_some() || powers::casting(self) {
            self.punch = 0;
        } else if self.punch > 0 || self.punch_buffer != 0 {
            if self.punch == 0 {
                self.inspect = 0;
                self.gloves = 0;
                self.recovery = 0;
                self.punch_buffer = 0;
            }
            self.punch += 1;
            if self.punch == CONTACT {
                self.knock();
            }
        }
        self.punch_buffer = self.punch_buffer.saturating_sub(1);
        self.punch > 0
    }

    // Measure to the near side of each torso at the aimed height. A crouched
    // player can catch a high target and a standing player can hit a crawler.
    fn knock(&mut self) {
        let [x, y, z] = self.eye();
        let [dx, dy, dz] = self.direction();
        let origin = Vec3::new(x, y, z);
        let aim = Vec3::new(dx, dy, dz);
        let mut best = REACH;
        let mut target = None;
        for (i, b) in self.horde.bots.iter().enumerate() {
            if b.hp == 0 {
                continue;
            }
            let radius = b.width() * 0.5;
            let flat = Vec3::new(b.x - x, b.y - y, 0.);
            let d = flat.length();
            if d > best + radius {
                continue;
            }
            let side = (d - radius).max(0.);
            let at = (z + dz * side).max(b.z + 0.1).min(b.z + b.height() - 0.1);
            let delta = flat + Vec3::Z * (at - z);
            let along = delta.dot(aim);
            let spread = radius + 0.34 + 0.38 * along;
            if along <= 0. || (delta - aim * along).length_squared() > spread * spread {
                continue;
            }
            let point = flat * (side / d.max(0.001)) + Vec3::Z * (at - z);
            let distance = point.length();
            let mark = origin + flat * (side.max(0.65).min(d) / d.max(0.001)) + Vec3::Z * (at - z);
            let pos = [mark.x, mark.y, mark.z];
            if distance <= best && world::clear(self.eye(), [b.x, b.y, at]) {
                best = distance;
                target = Some((i, pos));
            }
        }
        if let Some((i, pos)) = target {
            let b = &mut self.horde.bots[i];
            let taken = b.hp.min(DAMAGE);
            b.hp -= taken;
            b.flash = 6;
            self.hit_age = 0;
            // Hit markers and kill rewards are shared. Accuracy records
            // still count only attacks from the equipped item.
            self.effect(pos, 1, taken).element = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use exact_game_core::Input;

    fn room(points: &[[f32; 2]]) -> State {
        let mut s = State::run(5, 0);
        for (b, &[x, y]) in s.horde.bots.iter_mut().zip(points) {
            b.kind = 2;
            b.x = x;
            b.y = y;
            b.hp = 100;
            b.max_hp = 100;
            b.freeze = 80;
        }
        s
    }

    #[test]
    fn punch_uses_the_current_aim_and_nearest_visible_machine_on_one_tick() {
        let mut s = room(&[[0., 2.5], [0., 1.7], [0., -1.], [2., 0.1]]);
        s.yaw = 3.;
        for t in 1..=END {
            if t == CONTACT {
                s.yaw = 0.;
            }
            assert!(s.punch_tick(t == 1));
            let hp = s.horde.bots.map(|b| b.hp);
            assert_eq!(
                &hp[..4],
                &[100, if t < CONTACT { 100 } else { 58 }, 100, 100]
            );
        }
        assert!(!s.punch_tick(false));
        assert_eq!(s.effects.iter().filter(|e| e.age == 0).count(), 1);
        assert_eq!((s.hits, s.shots, s.ammo), (0, 0, 24));
    }

    #[test]
    fn punch_respects_cover_range_verticality_and_a_titans_near_edge() {
        let mut s = room(&[[0., 2.85], [0., 1.2], [0., -1.]]);
        s.horde.bots[1].z = 4.;
        s.knock();
        assert!(s.horde.bots[..3].iter().all(|b| b.hp == 100));
        let mut s = room(&[[0., 1.4]]);
        s.horde.bots[0].kind = 0;
        s.knock();
        assert_eq!(s.horde.bots[0].hp, 58);
        let mut s = room(&[[0., 10.]]);
        s.horde.bots[0].kind = 14;
        s.knock();
        assert_eq!(s.horde.bots[0].hp, 58);
        let mut s = room(&[[0., 691.]]);
        s.place_at(0., 689., 18.);
        s.horde.bots[0].z = 18.;
        s.knock();
        assert_eq!(s.horde.bots[0].hp, 100);
    }

    #[test]
    fn punch_settles_eliminations_and_round_rewards_once() {
        let mut s = room(&[[0., 1.7]]);
        s.wave = 1;
        s.wait = 0;
        s.horde.bots[0].hp = 8;
        s.punch = CONTACT - 1;
        s.step(&Input::default());
        assert_eq!((s.kills, s.horde.remaining(), s.hit_age), (1, 0, 0));
        assert_eq!(s.wait, 160);
        let payout = s.earned;
        assert!(payout > 0);
        for _ in 0..30 {
            s.step(&Input::default());
        }
        assert_eq!((s.kills, s.earned), (1, payout));
    }

    #[test]
    fn punch_cannot_repeat_automatically_or_interrupt_a_cast_or_court_transition() {
        let mut s = room(&[[0., 1.5]]);
        s.cast.age = 22;
        assert!(!s.punch_tick(true));
        s.cast.age = 30;
        assert!(s.punch_tick(false));
        for _ in 0..15 {
            s.punch_tick(false);
        }
        assert_eq!(s.horde.bots[0].hp, 58);
        s.punch_tick(true);
        s.gate = 1;
        s.step(&Input::default());
        assert_eq!((s.punch, s.punch_buffer), (0, 0));
    }
}

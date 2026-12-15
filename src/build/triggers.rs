use crate::{enemies::Horde, world, State};

#[cfg(test)]
mod tests {
    use super::*;
    use exact_game_core::Input;

    #[test]
    fn guard_takes_the_hit_first_and_only_its_unspent_part_expires() {
        let mut s = State::run(5, 0);
        s.barrier = 20;
        s.perks = 1 << 4;
        s.events = 2;
        s.apply_mods(false);
        assert_eq!(s.barrier, 28);
        s.take_damage(5);
        assert_eq!((s.barrier, s.health, s.wounded), (23, 100, false));
        s.events = 0;
        for _ in 0..59 {
            s.apply_mods(false);
        }
        assert_eq!(s.barrier, 23);
        s.apply_mods(false);
        assert_eq!(s.barrier, 20);
        s.events = 2;
        s.apply_mods(false);
        s.apply_mods(false);
        assert_eq!(s.barrier, 28);
        s.hurt = 12;
        s.take_damage(17);
        assert_eq!(s.barrier, 11);
        s.events = 0;
        for _ in 0..60 {
            s.apply_mods(false);
        }
        assert_eq!((s.barrier, s.health, s.wounded), (11, 100, false));
    }

    #[test]
    fn reserve_tops_up_the_stored_layer_while_guard_is_active() {
        let mut s = State::run(5, 0);
        s.credits = 500;
        s.perks = 0xff;
        s.barrier = 24;
        s.events = 2;
        s.apply_mods(false);
        assert_eq!(s.barrier, 32);
        assert_eq!(s.offer(4).status, "BUY");
        s.buy(4);
        assert_eq!((s.barrier, s.credits), (38, 390));
        s.events = 0;
        for _ in 0..60 {
            s.apply_mods(false);
        }
        assert_eq!(s.barrier, 30);
    }

    fn ember_pack() -> State {
        let mut s = State::run(1, 0);
        s.wave = 3;
        s.wait = 0;
        s.time = 19;
        s.health = 50;
        for (i, b) in s.horde.bots[..3].iter_mut().enumerate() {
            b.y = 2. + i as f32;
            b.hp = if i == 0 { 4 } else { 12 };
            b.max_hp = 12;
            b.kind = 2;
            b.freeze = 60;
            b.burn = 20;
        }
        s
    }
    #[test]
    fn the_full_wave_pays_once_per_slot_and_keeps_all_death_effects() {
        let mut s = State::run(1, 0);
        for (wave, count, pay) in [(1, 9, 36), (21, 24, 96)] {
            s.horde.spawn(wave, [0.; 3], 7);
            let before = s.horde;
            for b in &mut s.horde.bots {
                b.hp = 0;
            }
            let previous = s.credits;
            s.settle(&before);
            assert_eq!(s.credits - previous, pay);
            assert_eq!(
                s.effects
                    .iter()
                    .filter(|e| e.age == 0 && e.kind == 2)
                    .count(),
                count
            );
            for e in &mut s.effects {
                e.age = 35;
            }
        }
    }

    #[test]
    fn overlapping_frozen_deaths_chain_and_pay_once() {
        let mut s = ember_pack();
        s.perks = (1 << 11) | (1 << 12) | (1 << 13) | (1 << 17);
        s.deploy = 240;
        s.step(&Input::default());
        assert_eq!((s.kills, s.horde.remaining(), s.deploy), (3, 0, 149));
        // Three close kills, clear, flawless and bounty.
        assert_eq!((s.earned, s.round_pay, s.credits), (102, 102, 202));
        assert_eq!(s.health, 56);
        for _ in 0..120 {
            s.step(&Input::default());
        }
        assert_eq!((s.credits, s.health), (202, 56));
    }

    #[test]
    fn fire_jumps_from_a_burning_ko_to_visible_neighbours_only() {
        let mut s = ember_pack();
        for b in &mut s.horde.bots[1..3] {
            b.burn = 0;
        }
        s.horde.bots[2].y = 9.;
        let before = s.horde;
        s.horde.bots[0].hp = 0;
        s.settle(&before);
        assert_eq!(s.horde.bots[1].burn, 60);
        assert_eq!(s.horde.bots[2].burn, 0);
        assert_eq!(s.credits, 104);
        let mut behind_cover = ember_pack();
        for (bot, x) in behind_cover.horde.bots[..2].iter_mut().zip([4., 7.]) {
            bot.x = x;
            bot.y = 12.;
            bot.burn = 0;
        }
        let before = behind_cover.horde;
        behind_cover.horde.bots[0].burn = 60;
        behind_cover.horde.bots[0].hp = 0;
        behind_cover.settle(&before);
        assert_eq!(behind_cover.horde.bots[1].burn, 0);
    }

    #[test]
    fn reactive_mods_pay_for_each_trigger_once_and_respect_cooldowns() {
        let mut s = ember_pack();
        s.perks = (1 << 3) | (1 << 4) | (1 << 5) | (1 << 15);
        s.horde.bots[0].hp = 200;
        for (event, hp) in [(2, 166), (4, 121), (16, 81)] {
            s.events = event;
            s.apply_mods(false);
            assert_eq!(s.horde.bots[0].hp, hp);
            s.apply_mods(false);
            assert_eq!(s.horde.bots[0].hp, hp);
        }
        assert_eq!(s.barrier, 8);
        s.events = 0;
        for _ in 0..60 {
            s.apply_mods(false);
        }
        assert_eq!(s.barrier, 0);
        s.overclock = 3;
        for expected in [200, 200, 200, 400] {
            s.events = 1 << 19;
            s.deploy = 400;
            s.apply_mods(false);
            assert_eq!(s.deploy, expected);
        }
    }

    #[test]
    fn shield_and_last_stand_apply_in_order_and_revive_only_once() {
        let mut s = ember_pack();
        s.perks = 1 << 16;
        s.health = 1;
        s.barrier = 30;
        s.take_damage(28);
        assert_eq!((s.barrier, s.health, s.wounded), (2, 1, false));
        s.hurt = 12;
        s.take_damage(40);
        assert_eq!((s.barrier, s.health, s.wounded), (0, 35, true));
        s.hurt = 12;
        s.take_damage(40);
        assert_eq!(s.health, 0);
    }

    #[test]
    fn trading_health_for_time_costs_the_flawless_bonus() {
        let mut s = ember_pack();
        s.perks = 1 << 17;
        s.wounded = true;
        s.horde.bots[1].hp = 0;
        s.horde.bots[2].hp = 0;
        s.step(&Input::default());
        assert_eq!(s.earned, 24);
    }
}

impl crate::Runner {
    pub(crate) fn credit(&mut self, amount: u32) {
        self.earned = self.earned.saturating_add(amount);
        self.credits = self.credits.saturating_add(amount);
        self.round_pay = self.round_pay.saturating_add(amount);
    }
}
impl State {
    pub(crate) fn payout(&mut self) {
        let flawless = if self.wounded {
            0
        } else if self.has(17) {
            55
        } else {
            15
        };
        self.credit(20 + flawless);
    }

    // Apply reactive damage from the same snapshot as the other attack
    // sources. A slot is settled exactly once, including cascading kills.
    pub(crate) fn settle(&mut self, before: &Horde) {
        let mut paid = 0u32;
        loop {
            let Some(i) =
                before.bots.iter().enumerate().position(|(i, b)| {
                    paid & (1 << i) == 0 && b.hp > 0 && self.horde.bots[i].hp == 0
                })
            else {
                break;
            };
            paid |= 1 << i;
            self.settle_one(i);
        }
    }

    /// Return only the common bounty. Personal modifiers stay on the owner.
    pub(crate) fn settle_one(&mut self, i: usize) -> u32 {
        let b = self.horde.bots[i];
        let value = match b.kind {
            12 => 50,
            13 => 85,
            14 => 125,
            _ => 4,
        };
        let close =
            self.has(12) && self.distance([b.x, b.y]) < 6. && (self.body.z - b.z).abs() < 6.;
        self.credit(value + 5 * u32::from(close));
        self.kills = self.kills.saturating_add(1);
        self.events |= 256;
        let burst = self.effect(b.center(), 2, b.max_hp);
        if b.burn > 0 {
            burst.element = 2;
            // Spread heat, never instant kills. The next generation can
            // only jump when another foe dies while still burning.
            let origin = b.center();
            for target in &mut self.horde.bots {
                if target.hp == 0 || target.burn >= 60 {
                    continue;
                }
                let to = target.center();
                let dist2 = (to[0] - origin[0]) * (to[0] - origin[0])
                    + (to[1] - origin[1]) * (to[1] - origin[1])
                    + (to[2] - origin[2]) * (to[2] - origin[2]);
                if dist2 <= 16. && world::clear(origin, to) {
                    target.burn = 60;
                }
            }
        } else if b.freeze > 0 {
            burst.element = 3;
        }
        // Lock before applying damage. Secondary KOs still pay and trigger
        // purchased mods, but cannot start another blast on this tick.
        if self.drive.active > 0 && self.drive.pulse == 0 {
            self.drive.pulse = crate::drive::PULSE;
            self.discharge(b.center(), 6., 26, 1);
        }
        if self.has(13) && b.freeze > 0 {
            self.discharge(b.center(), 6., 32, 3);
        }
        if self.has(11) {
            self.deploy = self.deploy.saturating_sub(30);
        }
        if self.has(1) && self.body.speed() > 8. && self.health > 0 {
            self.heal(2);
        }
        self.siphon();
        value
    }
    pub(crate) fn take_damage(&mut self, damage: u32) {
        if damage == 0 || self.body.dodging() || self.hurt < 12 {
            return;
        }
        let hit = damage.min(40);
        let loss = self.absorb(hit);
        self.health = self.health.saturating_sub(loss);
        if loss > 0 {
            self.wounded = true;
            self.emergency_shield();
        }
        self.hurt = 0;
        self.events |= 512;
        if self.health == 0 && self.has(16) && !self.revive {
            self.revive = true;
            self.health = 35;
            self.events |= 128;
            self.discharge([self.body.x, self.body.y, self.body.z + 1.], 10., 0, 3);
        }
    }

    // A short, unobstructed radial burst. Freeze is a movement effect and
    // doesn't interrupt a boss warning that the player has already seen.
    fn discharge(&mut self, from: [f32; 3], radius: f32, damage: u32, element: u8) {
        self.events |= 2048;
        let origin = exact_game_core::math::Vec3::new(from[0], from[1], from[2]);
        for i in 0..self.horde.bots.len() {
            let b = &mut self.horde.bots[i];
            if b.hp == 0 {
                continue;
            }
            let mut target = b.center();
            target[2] = from[2].max(b.z + 0.25).min(b.z + b.height());
            if (origin - exact_game_core::math::Vec3::new(target[0], target[1], target[2]))
                .length_squared()
                > radius * radius
                || !world::clear(from, target)
            {
                continue;
            }
            b.hp = b.hp.saturating_sub(damage);
            b.flash = 4;
            if element == 3 {
                b.freeze = b.freeze.max(90);
            }
            let pos = b.center();
            self.effect(pos, if damage == 0 { 0 } else { 1 }, damage)
                .element = element;
        }
        self.effect(from, 5, radius as u32).element = element;
    }

    pub(crate) fn apply_mods(&mut self, was_running: bool) {
        for clock in [
            &mut self.runner.arc_lock,
            &mut self.runner.slam_lock,
            &mut self.runner.trail_lock,
            &mut self.runner.vault_lock,
            &mut self.runner.swap_lock,
            &mut self.runner.hot_swap,
        ] {
            *clock = clock.saturating_sub(1);
        }
        self.tick_guard();
        if self.overclock > 0 && self.events & (1 << 19) != 0 {
            self.deploy /= 2;
            self.overclock -= 1;
        }
        let p = self.body;
        let at = [p.x, p.y, p.z + 0.65];
        if self.events & 2 != 0 {
            if self.has(3) && self.arc_lock == 0 {
                self.arc_lock = 75;
                self.discharge(at, 8., 34, 1);
            }
        }
        if self.has(5) && self.events & 4 != 0 && self.slam_lock == 0 {
            self.slam_lock = 90;
            self.discharge(at, 8., 45, 2);
        }
        if self.has(6) && p.mode() == "SLIDE" && self.trail_lock == 0 {
            self.trail_lock = 15;
            self.discharge(at, 5., 0, 3);
        }
        if self.has(7) && !was_running && p.mode() == "WALL RUN" {
            self.body.dodge_cooldown = 0;
        }
        if self.has(15) && self.events & 16 != 0 && self.vault_lock == 0 {
            self.vault_lock = 120;
            self.discharge(at, 14., 40, 1);
        }
    }
}

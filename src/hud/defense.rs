//! Fixed defensive modules and rotating offers share the same Mods grid.
use super::*;
use crate::build::defense::*;

impl Hud<'_> {
    // Share the slant and width of the momentum meter immediately below.
    // Only show installed modules. The small rails advance from game ticks,
    // just like the cooldowns themselves.
    pub(super) fn defense_strip(&mut self, s: &State, y: f32) {
        let d = &s.defense;
        let shield = s.barrier > 0 || d.active().any(|id| id >= DYNAMO);
        let cells = d.count() + u32::from(shield);
        if cells == 0 {
            return;
        }
        let width = match cells {
            1 => 149.,
            2 => 254.,
            _ => 324.,
        };
        let face = Slab::within([57.5, y, width, 30.]);
        self.paint(face, INK, 1.);
        let span = face.w / cells as f32;
        let cell = |hud: &mut Self, i: u32, label: &str, tint: u32, fraction: f32| {
            let dx = i as f32 * span;
            let field = face.part(dx + 2., 2., span - 4., 26.);
            hud.paint(field, NAVY, 1.);
            hud.fit(
                field.left_at(11.) + field.w * 0.5,
                y + 5.,
                15.,
                field.w - 9.,
                tint,
                label,
            );
            let rail = field.part(0., 22., field.w, 4.);
            hud.paint(rail, STEEL, 1.);
            if fraction > 0. {
                hud.paint(rail.part(0., 0., rail.w * fraction.min(1.), 4.), tint, 1.);
            }
        };
        if shield {
            let total = s.stored_shield();
            let (label, tint, fraction) = if d.guard_hp > 0 {
                let label = if total > 0 {
                    format!("{total} +{} GUARD", d.guard_hp)
                } else {
                    format!("+{} GUARD", d.guard_hp)
                };
                (label, GOLD, d.guard_time as f32 / 60.)
            } else {
                let color = if d.charging > 18 { WHITE } else { CYAN };
                (
                    format!("{total} SHIELD"),
                    color,
                    total as f32 / SHIELD_CAP as f32,
                )
            };
            cell(self, 0, &label, tint, fraction);
        }
        for (n, id) in d.active().enumerate() {
            let (label, progress) = match id {
                MEND | DYNAMO => {
                    let (wait, full) = if id == MEND {
                        (240u32, s.health >= d.heal_cap())
                    } else {
                        (180u32, s.stored_shield() >= d.shield_cap())
                    };
                    let name = MODULES[id].name;
                    if full {
                        (name.to_owned(), 1.)
                    } else if d.quiet < wait {
                        (
                            format!("{name} {}S", (wait - d.quiet).div_ceil(60)),
                            d.quiet as f32 / wait as f32,
                        )
                    } else {
                        (
                            if id == MEND { "HEALING" } else { "CHARGING" }.to_owned(),
                            1.,
                        )
                    }
                }
                PACEMAKER => (format!("PACE {} M", d.distance as u32), d.distance / 30.),
                SIPHON => (format!("SIPHON {}/3", d.kills), d.kills as f32 / 3.),
                BACKFEED => (
                    "BACKFEED".to_owned(),
                    1. - s.deploy as f32 / crate::powers::cooldown(s).max(1) as f32,
                ),
                FAILSAFE if d.cooldown > 0 => (
                    format!("SAFE {}S", d.cooldown.div_ceil(60)),
                    1. - d.cooldown as f32 / d.failsafe_delay() as f32,
                ),
                _ => ("FAILSAFE".to_owned(), 1.),
            };
            cell(
                self,
                n as u32 + u32::from(shield),
                &label,
                if id < DYNAMO { GREEN } else { CYAN },
                progress,
            );
        }
    }

    pub(super) fn mod_offer(
        &mut self,
        s: &State,
        slot: usize,
        [x, y, w, h]: [f32; 4],
        hover: bool,
        narrow: bool,
    ) {
        let card = s.offer(slot);
        let module = crate::build::module_at(slot);
        let rank = module.map_or(0, |id| s.defense.rank[id]);
        let tint = match module {
            Some(id) if id < DYNAMO => GREEN,
            Some(_) => CYAN,
            None => illustration::accent(0, card.id),
        };
        let available = matches!(card.status, "INSTALL" | "UPGRADE" | "BUY");
        let edge = if hover {
            WHITE
        } else if rank > 0 {
            tint
        } else {
            STEEL
        };
        let b = if hover || rank > 0 { 3. } else { 2. };
        self.shape([x + 4., y + 5., w, h], INK, 1., 0, 0.);
        self.shape([x - b, y - b, w + 2. * b, h + 2. * b], edge, 1., 0, 0.);
        self.shape([x, y, w, h], NAVY, 1., 0, 0.);
        let art = if narrow { 77. } else { 89. };
        let cx = x + art * 0.5;
        let cy = y + h * 0.52;
        self.shape(
            [x, y, art, h],
            tint,
            if available || rank > 0 { 0.98 } else { 0.38 },
            7,
            0.,
        );
        if let Some(id) = module {
            let (pulse, _) = sin_cos(s.shop.age as f32 * 0.067 + slot as f32);
            self.defense_badge(id, cx, cy, if narrow { 0.90 } else { 1. }, tint, pulse);
        } else {
            let scale = self.scale;
            self.scale *= 0.46;
            self.illustration(0, card.id, cx / 0.46, cy / 0.46, s.shop.age as f32, narrow);
            self.scale = scale;
        }
        self.slab(x + 5., y + 4., 30., 24., INK);
        self.centered(x + 20., y + 7., 17., WHITE, &(slot + 1).to_string());
        let tag = match module {
            Some(_) if rank == 2 => "RANK II",
            Some(_) if rank == 1 => "RANK I",
            Some(id) if id < DYNAMO => "HEAL",
            Some(_) => "SHIELD",
            None => card.tag,
        };
        self.slab(x + 3., y + h - 25., art - 6., 22., INK);
        self.fit(cx, y + h - 21., 14., art - 15., tint, tag);

        let mid = x + (w + art) * 0.5;
        let room = w - art - 18.;
        self.fit(mid, y + 7., 25., room, WHITE, card.name);
        let (first, second) = if let Some(id) = module {
            let trigger = if id == DYNAMO && rank == 0 {
                "Start at 18. Avoid hits for 3s"
            } else {
                card.tag
            };
            let effect = if rank == 1 {
                format!("II   {}", card.detail)
            } else {
                card.detail.to_owned()
            };
            (trigger, effect)
        } else if card.id < PERKS.len() {
            const PARTNER: [usize; 18] = [5, 2, 1, 7, 3, 0, 13, 4, 10, 8, 9, 10, 5, 6, 13, 3, 1, 4];
            let pair = PARTNER[card.id];
            let note = if card.id == 14 && s.inventory == 1 {
                "NEEDS TWO WEAPONS".to_owned()
            } else if (8..=11).contains(&card.id) && s.power == 0 {
                "NEEDS A POWER".to_owned()
            } else {
                format!(
                    "{}   {}",
                    if s.has(pair) {
                        "PAIRS WITH"
                    } else {
                        "PAIR WITH"
                    },
                    PERKS[pair].0
                )
            };
            (card.detail, note)
        } else {
            (card.detail, "ONCE PER ROUND".into())
        };
        let row = y + 39. + if narrow { 4. } else { 0. };
        self.fit(mid, row, 18., room, COOL, first);
        self.fit(
            mid,
            row + 24.,
            18.,
            room,
            if module.is_some() && rank != 1 {
                WHITE
            } else {
                tint
            },
            &second,
        );
        let label = if card.price > 0 && available {
            format!("{}    {} CR", card.status, card.price)
        } else {
            card.status.into()
        };
        let fill = if !available {
            INK
        } else if hover {
            WHITE
        } else if card.price > s.credits {
            STEEL
        } else if rank == 1 {
            tint
        } else {
            GOLD
        };
        let ink = match fill {
            INK if rank > 0 => tint,
            INK => COOL,
            STEEL => WHITE,
            _ => INK,
        };
        self.slab(x + art + 9., y + h - 42., room, 34., fill);
        self.fit(mid, y + h - 35., 19., room - 28., ink, &label);
    }

    fn defense_badge(&mut self, slot: usize, x: f32, y: f32, k: f32, tint: u32, pulse: f32) {
        let at = |u, v| [x + k * u, y + k * v];
        let stroke = |hud: &mut Self, a: [f32; 2], b: [f32; 2], width, color| {
            hud.line(at(a[0], a[1]), at(b[0], b[1]), k * width, color);
        };
        self.mark(x + 1., y + 3., 70. * k, INK, 2);
        self.mark(x, y, 72. * k, WHITE, 2);
        self.mark(x, y, 65. * k, INK, 2);
        match slot {
            0 => {
                // Cross with a pair of rising sparks.
                let arm = 11. + pulse;
                stroke(self, [-arm, 0.], [arm, 0.], 8., tint);
                stroke(self, [0., -arm], [0., arm], 8., WHITE);
                self.mark(x, y - 18. * k, 6. * k, tint, 2);
                self.mark(x, y + 18. * k, 6. * k, tint, 2);
            }
            1 => {
                let peak = 11. + pulse * 2.;
                let path = [
                    [-20., 1.],
                    [-9., 1.],
                    [-4., -peak],
                    [3., peak],
                    [9., -1.],
                    [20., -1.],
                ];
                for (i, w) in path.windows(2).enumerate() {
                    stroke(self, w[0], w[1], 4.6, if i == 2 { WHITE } else { tint });
                }
            }
            2 => {
                for side in [-1., 1.] {
                    self.mark(x + 6. * side * k, y - 4. * k, (13. + pulse) * k, tint, 1);
                    stroke(self, [side * 8., -3.], [0., 7.], 10., tint);
                }
                for i in -1..=1 {
                    self.mark(
                        x + 7. * i as f32 * k,
                        y + (17. - 4. * (i as f32).abs()) * k,
                        5. * k,
                        WHITE,
                        2,
                    );
                }
            }
            DYNAMO => {
                self.mark(x, y, 32. * k, tint, 4);
                self.bolt(x, y, WHITE, 0.33 * k);
                for side in [-1., 1.] {
                    self.mark(x + side * (20. + pulse) * k, y, 7. * k, WHITE, 2);
                }
            }
            BACKFEED => {
                self.bolt(x, y, WHITE, k * 0.55);
                for side in [-1., 1.] {
                    stroke(self, [side * 18., -6.], [side * 13., 1.], 4., tint);
                    stroke(self, [side * 13., -1.], [side * 18., 6.], 4., tint);
                }
            }
            FAILSAFE => {
                for sign in [-1., 1.] {
                    let path = [[0., -16.], [sign * 14., -9.], [sign * 11., 5.], [0., 17.]];
                    for (i, w) in path.windows(2).enumerate() {
                        stroke(self, w[0], w[1], 4.6, if i == 2 { tint } else { WHITE });
                    }
                }
                stroke(self, [0., -8.], [0., 1.], 4., tint);
                self.mark(x, y + 6. * k, 4.8 * k, tint, 1);
            }
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn installed_defenses_are_visible_in_play_pause_and_the_map() {
        for aspect in [16. / 9., 980. / 900., 9. / 16.] {
            for mode in 0..3 {
                let mut s = State::run(1, 0);
                s.perks = 255;
                s.paused = mode == 1;
                s.map = mode == 2;
                let mut without = Vec::new();
                compose(&s, aspect, false, &mut without);
                s.defense.rank[MEND] = 2;
                s.defense.rank[FAILSAFE] = 1;
                s.defense.cooldown = 1635;
                let mut equipped = Vec::new();
                compose(&s, aspect, false, &mut equipped);
                assert!(
                    equipped.len() > without.len() + 8,
                    "invisible defense in mode {mode}"
                );
                assert!(equipped.len() < crate::render::hud_slots(&s));
            }
        }
    }
}

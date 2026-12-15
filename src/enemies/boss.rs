//! Each titan owns a single hazard. Damage, warnings and the moving stripes
//! share a fixed origin, a target snapshot and one clock, even across a save.
use super::*;
use crate::{render::Item, State};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Data)]
enum Pattern {
    Quake,
    Fault,
    Meteors,
    Collapse,
    Crown,
    Cross,
}

#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub(super) struct Hazard {
    pattern: Pattern,
    rage: bool,
    origin: Vec2,
    mark: Vec2,
    axis: Vec2,
    elevation: f32,
    windup: u32,
    age: u32,
    damage: u32,
    spent: u8,
}

fn normal(v: Vec2) -> Vec2 {
    Vec2::new(-v.y, v.x)
}
fn direction(angle: f32) -> Vec2 {
    let (y, x) = sin_cos(angle);
    Vec2::new(x, y)
}

impl Hazard {
    fn lock(b: &Bot) -> Self {
        let second = b.alternate();
        let pattern = match (b.kind, second) {
            (12, false) => Pattern::Quake,
            (12, true) => Pattern::Fault,
            (13, false) => Pattern::Meteors,
            (13, true) => Pattern::Collapse,
            (_, false) => Pattern::Crown,
            (_, true) => Pattern::Cross,
        };
        let (x, y) = sin_cos(b.yaw);
        Self {
            pattern,
            rage: b.hp <= b.max_hp / 2,
            origin: b.xy(),
            mark: Vec2::new(b.aim[0], b.aim[1]),
            axis: Vec2::new(x, y),
            elevation: b.aim[2] - 1.,
            windup: b.charge,
            age: 0,
            damage: b.attack().damage,
            spent: 0,
        }
    }

    fn duration(self) -> u32 {
        match self.pattern {
            Pattern::Quake => 39,
            Pattern::Collapse => 30,
            Pattern::Crown => 36,
            _ => 0,
        }
    }

    // Sweeps keep a short wake so the next pattern can start at tick 48.
    // Single-frame impacts have time for the ejected debris to land.
    fn last_frame(self) -> u32 {
        (self.duration() + 8).max(26)
    }

    fn low(self) -> bool {
        matches!(
            self.pattern,
            Pattern::Quake | Pattern::Collapse | Pattern::Crown
        )
    }

    // Ground strikes follow the ground at the mark, including a raised deck.
    // A player can jump or swing away without dragging the hazard up too.
    fn floor(self, p: Vec2) -> f32 {
        let z = world::floor(p.x, p.y);
        world::span_support(p.x, p.y, self.elevation + 0.05)
            .unwrap_or(z)
            .max(z)
    }

    fn ring(self, t: u32) -> (Vec2, f32) {
        if self.pattern == Pattern::Quake {
            (self.origin, t as f32 * if self.rage { 0.8 } else { 0.67 })
        } else {
            (
                self.mark,
                (30 - t.min(30)) as f32 * if self.rage { 0.51 } else { 0.39 },
            )
        }
    }

    fn meteors(self) -> impl Iterator<Item = (Vec2, f32)> {
        let count = if self.rage { 6 } else { 4 };
        std::iter::once((self.mark, if self.rage { 4.8 } else { 4. })).chain((0..count).map(
            move |i| {
                (
                    self.mark + direction(TAU * i as f32 / count as f32) * 10.5,
                    3.1,
                )
            },
        ))
    }

    fn lanes(self) -> impl Iterator<Item = (Vec2, Vec2, f32, f32)> {
        // (midpoint, travel axis, half length, half width)
        let cross = self.pattern == Pattern::Cross;
        let center = if cross {
            self.mark
        } else {
            self.origin + self.axis * 13.
        };
        let half = if cross { 21. } else { 14. };
        let gap = if cross { 10. } else { 7.5 };
        let n = if self.rage { 3 } else { 1 };
        [self.axis, normal(self.axis)]
            .into_iter()
            .take(if cross { 2 } else { 1 })
            .flat_map(move |axis| {
                [
                    (center, axis, half, 2.3),
                    (center + normal(axis) * gap, axis, half, 1.15),
                    (center - normal(axis) * gap, axis, half, 1.15),
                ]
                .into_iter()
                .take(n)
            })
    }

    fn spokes(self, t: u32) -> impl Iterator<Item = Vec2> {
        let count = if self.rage { 6 } else { 4 };
        let offset = (t as f32 - 18.) * if self.rage { 0.043 } else { 0.034 };
        (0..count).map(move |i| {
            let angle = offset + TAU * i as f32 / count as f32;
            let (s, c) = sin_cos(angle);
            self.axis * c + normal(self.axis) * s
        })
    }

    fn touches(self, p: Vec2, t: u32) -> bool {
        match self.pattern {
            Pattern::Quake | Pattern::Collapse => {
                let (center, r) = self.ring(t);
                ((p - center).length() - r).abs() <= 0.85
            }
            Pattern::Fault | Pattern::Cross => self.lanes().any(|(center, axis, half, w)| {
                let d = p - center;
                d.dot(axis).abs() <= half && d.dot(normal(axis)).abs() <= w
            }),
            Pattern::Meteors => self
                .meteors()
                .any(|(center, r)| (p - center).length_squared() <= r * r),
            Pattern::Crown => self.spokes(t).any(|axis| {
                let d = p - self.origin;
                let along = d.dot(axis);
                (0. ..=82.).contains(&along) && d.dot(normal(axis)).abs() <= 0.84 + along * 0.024
            }),
        }
    }

    fn can_hit(self, [x, y, z]: [f32; 3], t: u32) -> bool {
        let p = Vec2::new(x, y);
        if !self.touches(p, t) {
            return false;
        }
        let h = z - self.floor(p);
        h >= -0.16 && h <= if self.low() { 0.77 } else { 11. }
    }
}

impl Horde {
    /// Continue the last strike, sparks and sweep on the renderer's copy.
    /// The fallen player cannot be targeted or hit again.
    pub(crate) fn after_hit(&mut self, ticks: u32) {
        for b in &mut self.bots {
            b.strike = b.strike.saturating_sub(ticks);
            b.flash = b.flash.saturating_sub(ticks);
            if b.charge > 0 {
                b.charge = b.charge.saturating_sub(ticks).max(1);
            }
        }
        if let Some(h) = &mut self.hazard {
            if h.age < h.windup {
                h.age = (h.age + ticks).min(h.windup - 1);
            } else {
                h.age += ticks;
                if h.age > h.windup + h.last_frame() {
                    self.hazard = None;
                }
            }
        }
    }

    pub(super) fn advance_hazard(
        &mut self,
        old_sequence: u32,
        players: [Option<[f32; 3]>; MAX_PLAYERS],
    ) -> [u32; MAX_PLAYERS] {
        let mut damage = [0; MAX_PLAYERS];
        let boss = &self.bots[0];
        if boss.kind < 12 || boss.hp == 0 {
            self.hazard = None;
            return damage;
        }
        if old_sequence != boss.sequence {
            self.hazard = Some(Hazard::lock(boss));
            return damage;
        }
        let Some(h) = &mut self.hazard else {
            return damage;
        };
        h.age += 1;
        if let Some(t) = h.age.checked_sub(h.windup) {
            if t > h.last_frame() {
                self.hazard = None;
            } else if t <= h.duration() {
                // A sweep has one clock and one contact per living runner.
                for (i, p) in players.into_iter().enumerate() {
                    if h.spent & (1 << i) == 0 && p.is_some_and(|at| h.can_hit(at, t)) {
                        h.spent |= 1 << i;
                        damage[i] = h.damage;
                    }
                }
            }
        }
        damage
    }

    /// Warning logic reads bit zero. Exchange it with this seat on a view copy.
    pub(crate) fn local_view(&mut self, slot: usize) {
        if let Some(h) = &mut self.hazard {
            let different = (h.spent ^ (h.spent >> slot)) & 1;
            h.spent ^= different | (different << slot);
        }
    }

    fn active_hazard(&self) -> Option<Hazard> {
        self.hazard.filter(|_| self.bots[0].hp > 0)
    }

    /// A cue is one second long at normal pitch. Fit it to the committed
    /// windup even when the titan crosses half health during the charge.
    pub(crate) fn titan_cue(&self) -> Option<(&'static str, f32)> {
        let h = self.active_hazard()?;
        let (rising, impact) = match h.pattern {
            Pattern::Quake => ("pistons", "seismic"),
            Pattern::Fault => ("grind", "rift"),
            Pattern::Meteors => ("reentry", "starfall"),
            Pattern::Collapse => ("vacuum", "crush"),
            Pattern::Crown => ("choir", "sweep"),
            Pattern::Cross => ("verdict", "decree"),
        };
        if h.age == 0 {
            Some((rising, 60. / h.windup as f32))
        } else if h.age == h.windup {
            Some((impact, 1.))
        } else {
            None
        }
    }

    /// Ticks until this position is struck and whether a jump will clear it.
    /// Replays and HUD clocks can predict without mutating or advancing state.
    pub fn danger(&self, player: [f32; 3]) -> Option<(u32, bool)> {
        let h = self.active_hazard()?;
        if h.spent & 1 != 0 {
            return None;
        }
        let start = h.age.saturating_sub(h.windup);
        let t = (start..=h.duration()).find(|&t| h.can_hit(player, t))?;
        Some((h.windup + t - h.age, h.low()))
    }
}

pub(crate) fn warning(s: &State) -> Option<(&'static str, &'static str)> {
    let h = s.horde.active_hazard()?;
    if h.spent & 1 != 0 || h.age > h.windup + h.duration() {
        return None;
    }
    Some(match h.pattern {
        Pattern::Quake => ("SEISMIC SLAM", "JUMP THE WAVE"),
        Pattern::Fault => ("FAULT LINE", "DASH SIDEWAYS"),
        Pattern::Meteors => ("STARFALL", "EXIT THE CIRCLES"),
        Pattern::Collapse => ("CRUSH RING", "JUMP THE RING"),
        Pattern::Crown => ("CROWN SWEEP", "JUMP OR GRAPPLE"),
        Pattern::Cross => ("ROYAL DECREE", "DASH DIAGONALLY"),
    })
}

#[path = "strikes.rs"]
mod strikes;
pub(crate) use strikes::draw_strike;
#[path = "telegraphs.rs"]
mod telegraphs;
pub(crate) use telegraphs::draw_attacks;
#[cfg(test)]
mod tests {
    use super::*;

    fn locked(kind: u8, second: bool, rage: bool) -> (Horde, [f32; 3]) {
        let mut h = Horde::default();
        let y = if kind == 14 { 752. } else { 0. };
        let p = [0., y, world::floor(0., y)];
        let z = world::floor(0., y + 10.);
        h.bots[0] = Bot {
            x: 0.,
            y: y + 10.,
            z,
            chamber: kind == 14,
            kind,
            max_hp: 1000,
            hp: if rage { 200 } else { 1000 },
            sequence: u32::from(second),
            ..Bot::default()
        };
        assert_eq!(h.tick(p, 0), 0);
        assert!(h.bots[0].charge > 0);
        (h, p)
    }

    #[test]
    fn both_players_can_be_hit_once_by_one_sweep() {
        for kind in 12..=14 {
            for second in [true, false] {
                let (mut h, p) = locked(kind, second, false);
                let mut hits = [0; MAX_PLAYERS];
                let hazard = h.hazard.unwrap();
                for _ in 1..=hazard.windup + hazard.duration() {
                    let damage = h.advance_hazard(h.bots[0].sequence, [Some(p); MAX_PLAYERS]);
                    for i in 0..MAX_PLAYERS {
                        hits[i] += u32::from(damage[i] > 0);
                    }
                }
                assert_eq!(hits, [1; MAX_PLAYERS]);
                let (mut offsite, p) = locked(kind, second, false);
                for _ in 1..=hazard.windup + hazard.duration() {
                    assert_eq!(
                        offsite.advance_hazard(
                            offsite.bots[0].sequence,
                            [None, Some(p), None, Some(p)]
                        )[0],
                        0
                    );
                }
            }
        }
    }

    #[test]
    fn six_signatures_have_real_telegraphs_and_physical_counters() {
        for kind in 12..=14 {
            for second in [false, true] {
                for rage in [false, true] {
                    let (mut h, p) = locked(kind, second, rage);
                    let (time, jump) = h
                        .danger(p)
                        .expect("a stationary player must see the incoming attack");
                    assert!((55..=117).contains(&time), "only {time} ticks for {kind}");
                    let mut escaped = h;
                    let hazard = h.hazard.unwrap();
                    let mut runner = crate::motion::Motion::default();
                    [runner.x, runner.y, runner.z] = p;
                    for t in 1..=time {
                        assert_eq!(h.tick(p, t) > 0, t == time, "{kind} {second} {rage} {t}");
                    }
                    // Run a real jump or diagonal ground dodge from the same
                    // start, and check the entire sweep including its tail.
                    for t in 1..=hazard.windup + hazard.duration() {
                        let dodge = !jump && t + 17 >= time;
                        runner.step(crate::motion::Control {
                            jump: jump && t + 13 == time,
                            jump_held: jump,
                            dodge: dodge && t + 17 == time,
                            side: if dodge { 1. } else { 0. },
                            forward: if dodge { -1. } else { 0. },
                            tactical: dodge,
                            ..Default::default()
                        });
                        let at = [runner.x, runner.y, runner.z];
                        assert_eq!(
                            escaped.tick(at, t),
                            0,
                            "{kind} {second} {rage} tick {t} at {at:?}"
                        );
                    }
                    for t in time + 1..time + 20 {
                        assert_eq!(h.tick(p, t), 0, "one hit per hazard");
                    }
                }
            }
        }
    }

    #[test]
    fn a_titan_has_two_distinct_beats_per_attack_even_across_rage() {
        let mut names = std::collections::BTreeSet::new();
        for kind in 12..=14 {
            for second in [false, true] {
                for rage in [false, true] {
                    let (mut h, p) = locked(kind, second, rage);
                    let t = h.bots[0].charge;
                    let (name, rate) = h.titan_cue().unwrap();
                    assert!((t as f32 * rate - 60.).abs() < 0.001);
                    assert_eq!(names.insert(name), !rage);
                    h.bots[0].hp = 1;
                    for tick in 1..=t + 10 {
                        h.tick(p, tick);
                        if tick == t {
                            let (name, rate) = h.titan_cue().unwrap();
                            assert_eq!(rate, 1.);
                            assert_eq!(names.insert(name), !rage);
                        } else {
                            assert!(h.titan_cue().is_none());
                        }
                    }
                }
            }
        }
        assert_eq!(names.len(), 12);
    }

    #[test]
    fn impact_debris_lingers_without_extending_the_hit_or_dodge_warning() {
        for (kind, second) in [(12, true), (13, false), (14, true)] {
            for rage in [false, true] {
                let (mut h, p) = locked(kind, second, rage);
                let t = h.hazard.unwrap().windup;
                let mut s = State::default();
                for tick in 1..=t + 27 {
                    // Return to the point of impact one frame after the blast.
                    let at = if tick <= t {
                        [p[0], p[1], p[2] + 13.]
                    } else {
                        p
                    };
                    assert_eq!(h.tick(at, tick), 0);
                    if tick > t {
                        s.horde = h;
                        assert_eq!(warning(&s), None);
                        assert_eq!(h.danger(p), None);
                        assert_eq!(h.hazard.is_some(), tick <= t + 26, "{kind} {tick}");
                    }
                }
            }
        }
    }

    #[test]
    fn each_regular_attack_has_a_charge_flight_and_impact_with_bounded_cost() {
        let mut out = vec![Vec::new(); 32];
        let mut s = State::default();
        for kind in 0..12 {
            let mut bot = Bot {
                kind,
                hp: 100,
                max_hp: 100,
                y: -4.,
                aim: [0., 0., 1.],
                ..Bot::default()
            };
            let windup = bot.attack().windup;
            for tick in 0..=windup + 9 {
                bot.charge = windup.saturating_sub(tick);
                bot.strike = if tick < windup { 0 } else { windup + 9 - tick };
                s.horde.bots[0] = bot;
                out[30].clear();
                out[31].clear();
                let socket = Vec3::new(-0.35, -3.82, 0.83);
                draw_strike(&s, &bot, socket, &mut out);
                if tick == 0 {
                    assert_eq!(out[30][0].placement().1, point(socket));
                }
                let count = out[30].len() + out[31].len();
                if tick == windup + 9 {
                    assert_eq!(count, 0);
                } else {
                    assert!(
                        (1..=8).contains(&count),
                        "kind {kind} tick {tick} drew {count}"
                    );
                    assert!(!out[30].is_empty());
                }
            }
            s.horde.bots[0].strike = 8;
            s.horde.bots[0].hp = 0;
            draw_strike(&s, &s.horde.bots[0], Vec3::ZERO, &mut out);
            assert!(out[30].is_empty() && out[31].is_empty());
        }
    }

    #[test]
    fn every_attack_has_bounded_world_markers_and_releases_them_on_death() {
        let mut items = vec![Vec::new(); 32];
        let mut state = State::default();
        for kind in 12..=14 {
            for second in [false, true] {
                let (h, _) = locked(kind, second, true);
                state.horde = h;
                let hazard = h.hazard.unwrap();
                for tick in 0..=hazard.windup + hazard.last_frame() {
                    state.horde.hazard.as_mut().unwrap().age = tick;
                    items[30].clear();
                    items[31].clear();
                    draw_attacks(&state, &mut items);
                    assert!(items[31].iter().all(|line| line.style() > 0.));
                    if tick == hazard.windup + 4 {
                        assert!(
                            items[30].iter().any(|item| item.style() >= 43.),
                            "no signature for {kind} {second}"
                        );
                    }
                    assert!(
                        !items[30].is_empty(),
                        "missing accents {kind} {second} {tick}"
                    );
                    assert!(
                        (1..=180).contains(&(items[30].len() + items[31].len())),
                        "markers at {kind}, {second}, {tick}: {}",
                        items[30].len() + items[31].len()
                    );
                }
                state.horde.bots[0].hp = 0;
                items[30].clear();
                items[31].clear();
                draw_attacks(&state, &mut items);
                assert!(items[30].is_empty() && items[31].is_empty());
            }
        }
    }

    #[test]
    fn a_phase_change_cannot_retarget_a_cast_and_a_kill_cancels_it() {
        for kind in 12..=14 {
            let (mut h, p) = locked(kind, false, false);
            let (time, jump) = h.danger(p).expect("missing tell");
            let original = h.bots[0].aim;
            let windup = h.bots[0].charge;
            h.bots[0].hp = 1;
            h.tick([p[0] - 4., p[1], p[2]], 1);
            assert_eq!(h.danger(p), Some((time - 1, jump)));
            assert_eq!(h.bots[0].aim, original);
            assert_eq!(
                h.bots[0].animation()[1],
                2. / windup as f32,
                "rage must not reset the attack pose"
            );
            h.bots[0].hp = 0;
            assert!(h.danger(p).is_none());
            for t in 2..time + 20 {
                assert_eq!(h.tick(p, t), 0);
            }
        }
    }
}

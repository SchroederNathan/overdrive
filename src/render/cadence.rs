//! The game runs at 60 Hz. Exact can request several pictures between two
//! ticks. Follow the display cadence using only the supplied tick and phase.
use super::*;
use crate::{
    crosswind::{map, MAX},
    ArenaView,
};
use exact_game_core::math::Vec3;

#[derive(Default)]
pub(super) struct Cadence {
    start: Option<f64>,
    last: Option<f64>,
    frames: u8,
    pub fast: bool,
}

impl Cadence {
    // Measure over several ticks. One late frame and its catch-up must not
    // switch a 60 Hz display into interpolation or add latency to raw input.
    pub fn sample(&mut self, tick: u64, phase: f32) {
        let now = tick as f64 + f64::from(phase);
        if self.last == Some(now) {
            return;
        }
        if self.last.is_some_and(|t| now < t || now - t > 6.) {
            *self = Self::default();
        }
        self.last = Some(now);
        let elapsed = now - *self.start.get_or_insert(now);
        if elapsed == 0. {
            return;
        }
        self.frames += 1;
        if self.frames == 12 {
            self.fast = elapsed < if self.fast { 10.5 } else { 9.6 };
            self.start = Some(now);
            self.frames = 0;
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Track {
    figure: Option<usize>,
    lines: [usize; 2],
    shadows: [usize; 2],
}

#[derive(Default)]
pub(super) struct Motion {
    pub clock: Cadence,
    pub previous: Option<ArenaView>,
    tracks: [Track; MAX],
    pub assist: Option<(usize, [f32; 3])>,
    pub hud: Option<usize>,
}

impl Motion {
    pub fn sync(&mut self, from: Option<ArenaView>, into: Option<ArenaView>) {
        self.tracks = Default::default();
        self.hud = None;
        self.assist = None;
        self.previous = from.zip(into).and_then(|(a, b)| {
            let i = b.slot;
            let old = a.game.players[i];
            let new = b.game.players[i];
            // Predictions, rematches, respawns and corrections may deliberately
            // jump. Never bridge those boundaries with a camera move.
            (self.clock.fast
                && a.practice
                && b.practice
                && a.slot == i
                && a.game.mode == b.game.mode
                && a.game.tick.checked_add(1) == Some(b.game.tick)
                && old.active()
                && new.active()
                && b.game.winner.is_none()
                && (new.pawn.pos - old.pawn.pos).length_squared() < 1.
                && map::clear(old.pawn.eye(), new.pawn.eye()))
            .then_some(a)
        });
    }
    pub fn ranges(&mut self, slot: usize, lines: [usize; 2], shadows: [usize; 2]) {
        self.tracks[slot].lines = lines;
        self.tracks[slot].shadows = shadows;
    }
    pub fn figure(&mut self, slot: usize, start: usize) {
        self.tracks[slot].figure = Some(start);
    }
    pub fn offsets(&mut self, lines: usize, shadows: usize) {
        for t in &mut self.tracks {
            t.lines = t.lines.map(|n| n + lines);
            t.shadows = t.shadows.map(|n| n + shadows);
        }
    }
}

pub(super) fn turn(yaw: f32, old: f32) -> f32 {
    let d = old - yaw;
    d - (d / std::f32::consts::TAU).round() * std::f32::consts::TAU
}

impl Ink {
    // Keep the authoritative poses immutable. Rebuild each moving placement
    // from its unshifted item on every draw, including phase one and retries.
    pub(super) fn sample_practice(&mut self, s: &mut State, aspect: f32, phase: f32) {
        let (Some(prev), Some(mut view), Some(start)) =
            (self.motion.previous, self.arena, self.motion.hud)
        else {
            return;
        };
        let back = 1. - phase;
        for i in 0..usize::from(view.game.count) {
            let old = prev.game.players[i];
            let p = &mut view.game.players[i];
            let delta = old.pawn.pos - p.pawn.pos;
            if !old.active() || !p.active() || delta.length_squared() >= 1. {
                continue;
            }
            let offset = delta * back;
            p.pawn.pos += offset;
            if i == view.slot {
                s.body.x = p.pawn.pos.x;
                s.body.y = p.pawn.pos.y;
                s.body.z = p.pawn.pos.z;
                s.body.height += (old.pawn.eye().z - old.pawn.pos.z - s.body.height) * back;
                s.yaw += turn(s.yaw, old.pawn.yaw) * back;
                s.pitch += (old.pawn.pitch - s.pitch) * back;
            }
            let track = self.motion.tracks[i];
            let mut shift = |index: usize, d: Vec3| {
                let mut item = self.items[index];
                item.0[0] += d.x;
                item.0[1] += d.y;
                item.0[2] += d.z;
                self.bytes[index] = item.packed();
            };
            if let Some(n) = track.figure {
                shift(n, offset);
            }
            for n in track.lines[0]..track.lines[1] {
                shift(n, offset);
            }
            for n in track.shadows[0]..track.shadows[1] {
                let [x, y] = self.items[n].grade();
                shift(
                    n,
                    Vec3::new(offset.x, offset.y, x * offset.x + y * offset.y),
                );
            }
        }
        // Player tags and the assisted contact must follow the camera at
        // exactly the same phase as the figures they point to.
        self.items.truncate(start);
        if let Some((index, at)) = self.motion.assist {
            crate::hud::assist(s, aspect, at, &mut self.items);
            self.bytes[index] = self.items.get(start).map(Item::packed).unwrap_or_default();
            self.items.truncate(start);
        }
        crate::hud::arena_pins(s, aspect, &view, &mut self.items);
        let end = self.bytes.len();
        assert!(
            self.items.len() <= end,
            "arena labels overflow; fix: extend the arena label allowance"
        );
        self.bytes.truncate(start);
        self.bytes
            .extend(self.items[start..].iter().map(Item::packed));
        self.bytes.resize(end, [[0; 4]; 12]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_sustained_fast_displays_interpolate() {
        let mut clock = Cadence::default();
        for i in 0..100 {
            let time = i as f32 + if i % 2 == 0 { 0.99 } else { 0.01 };
            clock.sample(time as u64, time.fract());
            clock.sample(time as u64, time.fract());
            assert!(!clock.fast);
        }
        for i in 200..244 {
            clock.sample(i / 2, (i % 2) as f32 / 2.);
        }
        assert!(clock.fast);
        for i in 122..152 {
            clock.sample(i, 0.);
        }
        assert!(!clock.fast);
        assert!((turn(6.28, 0.03) - 0.033185).abs() < 0.00001);
        assert!((turn(-6.28, -0.03) + 0.033185).abs() < 0.00001);
    }

    #[test]
    fn fast_frames_change_only_projected_labels_after_the_scoreboard() {
        use crate::crosswind::{Match, Mode, COUNTDOWN};
        let mut view = ArenaView {
            game: Match::new(Mode::Teams, 8).unwrap(),
            board: false,
            practice: true,
            slot: 0,
        };
        view.game.tick = COUNTDOWN + 30;
        view.game.players[0].pawn.pos = Vec3::new(0., -12., 0.);
        view.game.players[0].pawn.yaw = 0.;
        view.game.players[1].pawn.pos = Vec3::new(0., -7., 0.);
        let mut old = view;
        old.game.tick -= 1;
        old.game.players[0].pawn.yaw = 0.18;
        let s = State {
            runner: view.game.players[0].runner(),
            ..State::default()
        };
        let aspect = 16. / 9.;
        let mut ink = Ink::default();
        ink.motion.clock.fast = true;
        ink.motion.sync(Some(old), Some(view));
        ink.arena = Some(view);
        let mut static_items = Vec::new();
        crate::hud::arena_panels(aspect, &view, &mut static_items);
        let start = static_items.len();
        assert!(start > 40);
        let target = [0., -7., s.body.eye()];
        ink.motion.assist = Some((0, target));
        ink.motion.hud = Some(start + 1);
        ink.items.push(Item::default());
        ink.items.extend_from_slice(&static_items);
        ink.bytes.extend(ink.items.iter().map(Item::packed));
        ink.bytes.resize(start + 26, [[0; 4]; 12]);
        for phase in [1., 0.25, 1., 0., 0.5] {
            let mut sample = s;
            ink.sample_practice(&mut sample, aspect, phase);
            let mut whole = Vec::new();
            crate::hud::arena(&sample, aspect, view, &mut whole);
            assert!(whole.len() > start && whole.len() <= start + 25);
            assert!(ink.items[1..] == whole);
            let mut hint = Vec::new();
            crate::hud::assist(&sample, aspect, target, &mut hint);
            assert_eq!(
                ink.bytes[0],
                hint.first().map(Item::packed).unwrap_or_default()
            );
            assert!(ink.bytes[1..=start]
                .iter()
                .copied()
                .eq(static_items.iter().map(Item::packed)));
            assert!(ink.bytes[1 + whole.len()..]
                .iter()
                .all(|a| *a == [[0; 4]; 12]));
        }
    }

    #[test]
    fn camera_figures_lines_and_shadows_follow_one_phase_without_drift() {
        use crate::crosswind::{Match, Mode};
        let mut before = ArenaView {
            game: Match::new(Mode::Teams, 8).unwrap(),
            board: false,
            practice: true,
            slot: 0,
        };
        before.game.tick = 270;
        let mut after = before;
        after.game.tick += 1;
        for i in 0..2 {
            after.game.players[i].pawn.pos.x += 0.25;
            after.game.players[i].pawn.yaw += 0.1;
        }
        let mut ink = Ink::default();
        ink.motion.clock.fast = true;
        ink.motion.sync(Some(before), Some(after));
        assert!(ink.motion.previous.is_some());
        ink.arena = Some(after);
        ink.motion.figure(1, 0);
        ink.motion.ranges(1, [0, 1], [0, 1]);
        ink.motion.offsets(1, 2);
        let pos = after.game.players[1].pawn.pos;
        let actor = Item::place(1, [pos.x, pos.y, pos.z], [1.; 3], 0., 0.);
        ink.items = vec![actor, actor, actor.slope(0.25, 0.)];
        ink.motion.hud = Some(3);
        ink.bytes.resize(400, [[0; 4]; 12]);
        let state = State {
            runner: after.game.players[0].runner(),
            ..State::default()
        };
        for phase in [0., 0.5, 0.5, 1., 0., 1.] {
            let mut s = state;
            ink.sample_practice(&mut s, 16. / 9., phase);
            let offset = (1. - phase) * 0.25;
            assert!((s.body.x - (state.body.x - offset)).abs() < 0.0001);
            assert!((s.yaw - state.yaw + 0.1 * (1. - phase)).abs() < 0.0001);
            for n in 0..3 {
                assert_eq!(f32::from_le_bytes(ink.bytes[n][0]), pos.x - offset);
            }
            assert_eq!(f32::from_le_bytes(ink.bytes[2][2]), pos.z - offset * 0.25);
            assert!(ink.arena == Some(after));
        }
        let mut reset = before;
        reset.game.players[0].hp = 0;
        ink.motion.sync(Some(reset), Some(after));
        assert!(ink.motion.previous.is_none());
        ink.motion.sync(Some(after), Some(before));
        assert!(ink.motion.previous.is_none());
        after.game.players[0].pawn.pos.x += 4.;
        ink.motion.sync(Some(before), Some(after));
        assert!(ink.motion.previous.is_none());
    }
}

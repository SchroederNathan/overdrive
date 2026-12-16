//! The host owns scores and sides. The local player sees allies in cyan on either side.
use super::*;
use crate::{
    crosswind::{self as game, Match, Mode, COUNTDOWN, DRAW, LIMIT, SIDES},
    render::pigment,
    ArenaView,
};
use exact_game_core::math::Vec3;

pub(crate) fn arena(s: &State, aspect: f32, view: ArenaView, items: &mut Vec<Item>) {
    arena_panels(aspect, &view, items);
    arena_pins(s, aspect, &view, items);
}

// Only the pins depend on the interpolated camera and player positions.
pub(crate) fn arena_pins(s: &State, aspect: f32, view: &ArenaView, items: &mut Vec<Item>) {
    if !view.board
        && view.game.winner.is_none()
        && view.game.tick >= COUNTDOWN
        && view.game.players[view.slot].active()
    {
        arena_hud(aspect, items).player_pins(s, aspect, &view.game, view.slot);
    }
}

fn arena_hud(aspect: f32, items: &mut Vec<Item>) -> Hud<'_> {
    let scale = (900. * aspect / 760.).min(1.);
    Hud {
        team: None,
        items,
        scale,
        origin: [0.; 2],
        w: 900. * aspect / scale,
        h: 900. / scale,
    }
}

pub(crate) fn arena_panels(aspect: f32, view: &ArenaView, items: &mut Vec<Item>) {
    let mut h = arena_hud(aspect, items);
    let m = &view.game;
    let i = view.slot;
    let me = m.players[i];
    let mid = h.w / 2.;
    let cy = h.h / 2.;
    if view.board || m.winner.is_some() {
        h.standings(view);
        return;
    }
    h.scores(m, i);
    h.instruments(m, i);
    h.feed(m, i);
    if m.tick < COUNTDOWN {
        let t = COUNTDOWN - m.tick;
        let color = pigment(m, i, i);
        h.centered(mid, cy - 170., 45., WHITE, "CROSSWIND");
        h.tag(
            mid,
            cy - 106.,
            color,
            &format!("{}   /   FIRST TO {}", m.mode.label(), m.mode.goal()),
        );
        h.centered(
            mid,
            cy - 47.,
            76. + (t % 60) as f32 * 0.28,
            color,
            &t.div_ceil(60).to_string(),
        );
        let name = if m.mode == Mode::Teams {
            SIDES[i % 2]
        } else {
            game::NAMES[i]
        };
        h.centered(mid, cy + 71., 21., color, &format!("PLAYING AS {name}"));
    } else if !me.active() {
        let tenths = me.respawn.div_ceil(6);
        h.tag(
            mid,
            cy - 46.,
            RED,
            &format!("TAGGED BY {}", game::NAMES[me.last_from as usize]),
        );
        h.centered(
            mid,
            cy + 12.,
            29.,
            WHITE,
            &format!("BACK IN {}.{}", tenths / 10, tenths % 10),
        );
    } else {
        let message =
            if me.shield > 0 {
                Some(("SHIELDED", CYAN))
            } else if me.healed < 48 {
                Some(("HEALTH UP", GREEN))
            } else if let Some(t) = m.feed.iter().find(|t| {
                t.tick != 0 && t.killer as usize == i && m.tick.saturating_sub(t.tick) < 65
            }) {
                h.centered(
                    mid,
                    cy + 104.,
                    21.,
                    WHITE,
                    &format!("TAGGED  {}", game::NAMES[t.victim as usize]),
                );
                None
            } else {
                None
            };
        if let Some((label, color)) = message {
            h.centered(mid, cy + 104., 20., color, label);
        }
    }
}

// A marker needs sight of the rival, even when the space above them is clear.
// Nearby couriers can hide a head too, including teammates in the same lane.
fn visible_head(m: &Match, viewer: usize, slot: usize) -> bool {
    let eye = m.players[viewer].pawn.eye();
    let head = m.players[slot].pawn.eye();
    let ray = head - eye;
    if !game::map::clear(eye, head) {
        return false;
    }
    let distance = ray.length_squared();
    for (k, p) in m.roster().iter().enumerate() {
        if k == viewer || k == slot || !m.present(k) || !p.active() {
            continue;
        }
        let top = p.pawn.eye();
        let t = (top - eye).dot(ray);
        if t > 0. && t < distance {
            let point = eye + ray * (t / distance);
            let z = crate::render::limit(point.z, p.pawn.pos.z + 0.3, top.z);
            let center = Vec3::new(top.x, top.y, z);
            if (point - center).length_squared() < 0.27 * 0.27 {
                return false;
            }
        }
    }
    true
}

fn clock(m: &Match) -> String {
    let t = if m.overtime() {
        (LIMIT + 7200).saturating_sub(m.tick)
    } else {
        LIMIT - m.tick.clamp(COUNTDOWN, LIMIT)
    };
    let s = t.div_ceil(60);
    format!("{}:{:02}", s / 60, s % 60)
}

impl Hud<'_> {
    fn player_pins(&mut self, s: &State, aspect: f32, m: &Match, i: usize) {
        let mut names = buddy::Labels::default();
        names.avoid([self.w * 0.5, self.h * 0.5]);
        // Reserve the small rival pins first. Only ally names can move.
        for rival in [true, false] {
            for (j, p) in m.roster().iter().enumerate() {
                if j == i || m.opponent(i, j) != rival || !m.present(j) || !p.active() {
                    continue;
                }
                let q = p.pawn.eye();
                let Some([x, y]) = project(s, aspect, [q.x, q.y, q.z + 0.34]) else {
                    continue;
                };
                let (x, y) = (x / self.scale, y / self.scale - 8.);
                let tint = pigment(m, i, j);
                if rival {
                    if y > 20. && visible_head(m, i, j) {
                        let y = if (x - self.w * 0.5).abs() < 30.
                            && (y - 10. - self.h * 0.5).abs() < 24.
                        {
                            self.h * 0.5 - 15.
                        } else {
                            y
                        };
                        names.avoid([x, y - 10.]);
                        self.shape([x - 14., y - 20., 28., 20.], tint, 1., 131, 0.);
                    }
                } else {
                    let x = crate::render::limit(x, 48., self.w - 48.);
                    let bottom = crate::render::limit(y - 19., 134., self.h - 148.);
                    let y = names.place([x, bottom], 93., [134., bottom]);
                    let name = game::NAMES[j];
                    let w = width(18., name) + 40.;
                    self.paint(Slab::within([x - w * 0.5, y - 14., w, 28.]), INK, 0.9);
                    self.mark(x - w * 0.5 + 16., y, 14., tint, 2);
                    self.centered(x + 9., y - 9., 18., tint, name);
                }
            }
        }
    }

    fn scores(&mut self, m: &Match, i: usize) {
        let x = self.w / 2.;
        let teams = m.mode == Mode::Teams;
        let rival = (0..m.count as usize)
            .filter(|&j| j != i)
            .max_by_key(|&j| (m.score(j), std::cmp::Reverse(j)))
            .unwrap();
        let sides = if teams {
            [(0, SIDES[0]), (1, SIDES[1])]
        } else {
            [(i, "YOU"), (rival, game::NAMES[rival])]
        };
        self.panel([x - 222., 23., 444., 55.], None);
        for (k, (j, label)) in sides.into_iter().enumerate() {
            let d = if k == 0 { -1. } else { 1. };
            let tint = pigment(m, i, j);
            let local = m.mode.side(i) == m.mode.side(j);
            self.centered(x + d * 159., 40., 21., tint, label);
            self.centered(x + d * 92., 32., 34., WHITE, &m.score(j).to_string());
            let u = x + d * 133.;
            self.slab(u - 67., 74., 134., if local { 7. } else { 4. }, tint);
            if local {
                self.mark(x + d * 201., 50., 12., tint, 2);
            }
        }
        self.slab(x - 68., 17., 136., 67., INK);
        self.centered(
            x,
            34.,
            31.,
            if m.tick + 1800 > LIMIT { GOLD } else { WHITE },
            &clock(m),
        );
        let goal = if m.overtime() {
            "OVERTIME".to_owned()
        } else {
            format!("FIRST TO {}", m.mode.goal())
        };
        self.centered(x, 90., 16., WHITE, &goal);
    }

    fn instruments(&mut self, m: &Match, i: usize) {
        let me = m.players[i];
        let p = me.pawn;
        let location = if p.pos.y.abs() > 29. {
            if p.pos.y < 0. {
                "SUN QUAY"
            } else {
                "SURF QUAY"
            }
        } else if p.pos.x < -10. {
            "GLASSHOUSE"
        } else if p.pos.x > 10. {
            "MARKET"
        } else if p.pos.y.abs() < 6. {
            if p.pos.z > 3. {
                "SUN BRIDGE"
            } else {
                "ARCADE"
            }
        } else {
            "PROMENADE"
        };
        let tint = pigment(m, i, i);
        let y = self.h - 102.;
        if self.w > 1060. {
            self.label(35., 32., 21., WHITE, location);
            self.label(35., 62., 15., COOL, m.mode.label());
        }
        self.panel([26., y, 245., 72.], Some((8., tint)));
        self.label(
            54.,
            y + 12.,
            42.,
            if me.hp < 31 { RED } else { WHITE },
            &me.hp.to_string(),
        );
        self.label(155., y + 13., 18., tint, game::NAMES[i]);
        self.label(
            155.,
            y + 37.,
            15.,
            COOL,
            &format!("{} K   {} D", me.kills, me.deaths),
        );
        self.meter(
            [33., y + 64., 220., 13.],
            me.hp as f32 / 100.,
            if me.hp < 31 { RED } else { GREEN },
            5,
        );
        let x = self.w - 273.;
        let k = usize::from(me.alt);
        self.panel([x, y, 245., 72.], None);
        self.fit(x + 85., y + 13., 18., 114., WHITE, NAMES[k]);
        let (status, ratio) = if me.reload > 0 {
            ("RELOADING", 1. - me.reload as f32 / [104., 92.][k])
        } else {
            ("X   SWAP", me.ammo[k] as f32 / [24., 16.][k])
        };
        self.label(x + 28., y + 40., 15., COOL, status);
        self.centered(
            x + 188.,
            y + 12.,
            42.,
            if me.ammo[k] < 5 { GOLD } else { WHITE },
            &me.ammo[k].to_string(),
        );
        self.meter(
            [x + 5., y + 64., 220., 13.],
            ratio,
            GOLD,
            if me.reload > 0 {
                1
            } else if me.alt {
                4
            } else {
                6
            },
        );
        let x = self.w / 2.;
        let motion = if p.hook.is_some() {
            "TETHER"
        } else if p.boost > 0 {
            "BOOST"
        } else if p.slide > 0 {
            "SLIDE"
        } else if !p.grounded {
            "AIR"
        } else {
            "SPEED"
        };
        let speed = p.vel.length();
        self.centered(
            x,
            y + 6.,
            22.,
            if speed >= 16. { CYAN } else { WHITE },
            &format!("{motion}   {:02} M/S", (speed + 0.5) as u32),
        );
        self.meter(
            [x - 68., y + 38., 136., 6.],
            1. - p.dash as f32 / 50.,
            CYAN,
            1,
        );
        self.centered(
            x,
            y + 52.,
            15.,
            if p.dash > 0 { COOL } else { WHITE },
            "Q   DASH",
        );
    }

    fn feed(&mut self, m: &Match, i: usize) {
        let right = self.w - 29.;
        let top = if self.w > 1050. { 32. } else { 122. };
        for (row, t) in m.feed.iter().enumerate() {
            if t.tick == 0 || m.tick.saturating_sub(t.tick) > 240 {
                continue;
            }
            let y = top + row as f32 * 37.;
            let a = t.killer as usize;
            let b = t.victim as usize;
            self.paint(Slab::within([right - 208., y, 208., 32.]), INK, 0.83);
            for (j, dx) in [(a, -151.), (b, -56.)] {
                self.centered(
                    right + dx,
                    y + 7.,
                    17.,
                    pigment(m, i, j),
                    if j == i { "YOU" } else { game::NAMES[j] },
                );
            }
            self.centered(right - 104., y + 5., 19., WHITE, ">");
        }
    }

    fn standings(&mut self, v: &ArenaView) {
        let m = &v.game;
        let teams = m.mode == Mode::Teams;
        let x = self.w / 2.;
        let h = 306. + 52. * f32::from(m.count);
        let y = (self.h - h) / 2.;
        let tint = pigment(m, v.slot, v.slot);
        self.shape([0., 0., self.w, self.h], INK, 0.53, 0, 0.);
        self.shape([x - 330., y, 660., h], NAVY, 0.97, 0, 0.);
        self.shape([x - 330., y, 660., 5.], tint, 1., 0, 0.);
        let (title, c) = match m.winner {
            Some(DRAW) => ("DRAW", WHITE),
            Some(w) if w as usize == m.mode.side(v.slot) => ("VICTORY", GOLD),
            Some(_) => ("DEFEAT", RED),
            None => ("CROSSWIND", WHITE),
        };
        self.centered(x, y + 25., 44., c, title);
        self.centered(
            x,
            y + 84.,
            19.,
            COOL,
            &format!(
                "{}   /   {}   /   FIRST TO {}",
                m.mode.label(),
                clock(m),
                m.mode.goal()
            ),
        );
        if teams {
            for (k, label) in SIDES.iter().enumerate() {
                let u = x + if k == 0 { -105. } else { 105. };
                self.centered(
                    u,
                    y + 122.,
                    27.,
                    pigment(m, v.slot, k),
                    &format!("{}   {}", label, m.score(k)),
                );
            }
        } else {
            let j = (0..m.count as usize)
                .max_by_key(|&j| (m.score(j), std::cmp::Reverse(j)))
                .unwrap();
            self.centered(
                x,
                y + 122.,
                27.,
                pigment(m, v.slot, j),
                &format!("{}   /   {} TAGS", game::NAMES[j], m.score(j)),
            );
        }
        let top = y + 179.;
        for (dx, txt) in [(-243., "#"), (-125., "PLAYER"), (140., "K"), (240., "D")] {
            self.centered(x + dx, top, 17., COOL, txt);
        }
        let mut order: [usize; game::MAX] = std::array::from_fn(|j| j);
        let order = &mut order[..m.count as usize];
        order.sort_unstable_by_key(|&j| {
            let p = m.players[j];
            (
                if teams { j % 2 } else { 0 },
                std::cmp::Reverse(p.kills),
                p.deaths,
                j,
            )
        });
        for (row, &j) in order.iter().enumerate() {
            let p = m.players[j];
            let y = top + 33. + row as f32 * 52.;
            let color = pigment(m, v.slot, j);
            self.shape(
                [x - 293., y, 586., 47.],
                if j == v.slot { STEEL } else { INK },
                0.89,
                0,
                0.,
            );
            self.shape([x - 293., y, 6., 47.], color, 1., 0, 0.);
            let place = if teams {
                row % (m.count as usize / 2)
            } else {
                row
            };
            self.centered(x - 243., y + 13., 19., COOL, &(place + 1).to_string());
            self.label(x - 163., y + 11., 22., color, game::NAMES[j]);
            let status = if j == v.slot {
                "YOU"
            } else if !m.present(j) {
                "AWAY"
            } else if v.practice {
                "BOT"
            } else {
                ""
            };
            self.label(x - 26., y + 15., 15., WHITE, status);
            self.centered(x + 140., y + 11., 22., WHITE, &p.kills.to_string());
            self.centered(x + 240., y + 11., 22., COOL, &p.deaths.to_string());
        }
        let footer = if m.winner.is_none() {
            "HOLD M OR TAB   /   STANDINGS"
        } else if v.practice {
            "ENTER   /   PLAY AGAIN"
        } else {
            "MATCH COMPLETE"
        };
        self.centered(x, y + h - 59., 19., tint, footer);
    }
}

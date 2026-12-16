//! In-game instruments, event callouts and run screens. Positions are laid
//! out in the same 900-unit space as the overlay, with extra room in portrait.
use crate::{
    build::{PERKS, POWERS},
    render::{project, text, width, Item},
    sim::NAMES,
    world, State,
};
use exact_game_core::math::{atan2, sin_cos, sqrt};
use std::f32::consts::TAU;

mod match_hud;
pub(crate) use match_hud::{arena, arena_panels, arena_pins};
mod boss;
mod buddy;
mod defense;
mod illustration;
#[path = "map.rs"]
mod map;
mod market;
mod preferences;
mod threat;
#[cfg(feature = "handheld")]
pub(crate) mod touch;
pub(crate) const RETRY_DELAY: u32 = 49;
const TOUCH: bool = cfg!(feature = "handheld");
pub(crate) use market::shop_hit;

const INK: u32 = 0x080F1C;
const NAVY: u32 = 0x132337;
const STEEL: u32 = 0x385167;
const WHITE: u32 = 0xFFF8E2;
const COOL: u32 = 0xC5DDE6;
const GOLD: u32 = 0xFFCC31;
const GREEN: u32 = 0x6AF48B;
const CYAN: u32 = 0x46ECFF;
const RED: u32 = 0xFF5048;
const VIOLET: u32 = 0xD5A8FF;

const DISTRICTS: [&str; 4] = ["OASIS FALLS", "CLOUD-REACH", "RUST RIDGE", "TITAN GATE"];
fn wave_label(s: &State) -> String {
    format!("ROUND {:02}", s.wave.max(1))
}

fn installed_perks(s: &State) -> impl Iterator<Item = (&'static str, u32)> + '_ {
    PERKS
        .iter()
        .enumerate()
        .filter(|(id, _)| s.has(*id))
        .map(|(id, (name, _))| {
            if id == 16 && s.revive {
                ("LAST STAND USED", COOL)
            } else {
                (*name, illustration::accent(0, id))
            }
        })
}

fn perks(s: &State) -> impl Iterator<Item = &'static str> + '_ {
    installed_perks(s).map(|(name, _)| name)
}

fn mission_title(s: &State, boss: bool) -> &'static str {
    if s.wave == 0 {
        "SURVIVE THE SWARM"
    } else if s.wait > 0 {
        if crate::arena::royal(s.wave) {
            "THE KING HAS FALLEN"
        } else if crate::arena::royal(s.wave.saturating_add(1)) {
            "THE SEAL IS BREAKING"
        } else if s.wave % 20 == 19 {
            "WORLD-BREAKER INBOUND"
        } else if s.wave % 5 == 4 {
            "TITAN INBOUND"
        } else {
            "ROUND CLEAR"
        }
    } else if s.gate != 0 && !boss {
        "THE SEAL IS BREAKING"
    } else if boss {
        if s.gate != 0 || s.in_court() {
            "BREAK THE CROWN"
        } else if s.wave.is_multiple_of(20) {
            "SLAY WORLD-BREAKER"
        } else {
            "BRING DOWN GOLIATH"
        }
    } else if s.wave.is_multiple_of(5) {
        "CLEAR THE ESCORT"
    } else {
        "THIN THE SWARM"
    }
}

fn boss_rows(width: f32, panel_w: f32) -> (f32, f32, f32) {
    let w = (width * 0.33).clamp(330., 550.);
    if (width - w) * 0.5 < panel_w + 54. {
        (w, 177., 235.)
    } else {
        (w, 30., 119.)
    }
}

// The reticle stays on the gun's sightline. Mark the actual rope contact
// only when the two are far enough apart to read as separate shapes.
pub(crate) fn assist(s: &State, aspect: f32, hit: [f32; 3], items: &mut Vec<Item>) {
    if s.inspect > 0 || s.reload > 0 || s.gloves > 0 {
        return;
    }
    if let Some([x, y]) = project(s, aspect, hit) {
        let dx = x - 450. * aspect;
        let dy = y - 450.;
        let gap = sqrt(dx * dx + dy * dy);
        let opacity = crate::arena::ease(gap, 17., 27.);
        if opacity > 0. {
            items.push(Item::ui(x - 10., y - 10., 20., 20., CYAN, opacity, 130, 0.));
        }
    }
}

#[cfg(test)]
fn compose(s: &State, aspect: f32, reachable: bool, items: &mut Vec<Item>) {
    with_team(s, aspect, reachable, None, items);
}

pub(crate) fn with_team(
    s: &State,
    aspect: f32,
    reachable: bool,
    team: Option<&crate::Team>,
    items: &mut Vec<Item>,
) {
    let scale = (900. * aspect / 760.).min(1.);
    let mut hud = Hud {
        team,
        items,
        scale,
        origin: [0.; 2],
        w: 900. * aspect / scale,
        h: 900. / scale,
    };
    if s.map {
        hud.map(s);
        return;
    }
    if s.health == 0 {
        if let Some(group) = team.filter(|t| t.watch().is_some()) {
            hud.teammates(s, aspect, group);
        } else {
            hud.ending(s);
        }
        return;
    }
    if s.paused || s.choosing {
        hud.shape([0., 0., hud.w, hud.h], INK, 0.71, 0, 0.);
        if s.paused {
            if s.options.open {
                hud.settings(s);
            } else {
                hud.controls(s);
            }
        } else {
            hud.market(s);
        }
        return;
    }
    if s.gate != 0 {
        hud.cinematic(s);
        return;
    }
    hud.targets(s, aspect);
    hud.mission(s);
    hud.radar(s);
    hud.vitals(s);
    hud.loadout(s, reachable);
    hud.prompts(s);
    hud.threat(s);
    if let Some(group) = team {
        hud.teammates(s, aspect, group);
    }
    if crate::arena::royal(s.wave) && s.wait > 0 {
        let fade = 1. - crate::arena::ease((s.wait as f32 - 65.).abs(), 2., 24.);
        if fade > 0. {
            hud.shape([0., 0., hud.w, hud.h], INK, fade, 0, 0.);
        }
    }
}

// A slab is laid out in horizontal rows. Each row starts SLANT units
// farther left per unit of height. Children share the parent's coordinate
// system even if they are only a few pixels wide or tall.
const SLANT: f32 = 0.30;

#[derive(Clone, Copy)]
struct Slab {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Slab {
    fn within([x, y, w, h]: [f32; 4]) -> Self {
        // Keep both extreme corners inside the original layout / hit box.
        let lean = SLANT * h;
        Self {
            x: x + lean,
            y,
            w: w - lean,
            h,
        }
    }

    fn left_at(self, dy: f32) -> f32 {
        self.x - SLANT * dy
    }

    fn part(self, dx: f32, dy: f32, w: f32, h: f32) -> Self {
        Self {
            x: self.left_at(dy) + dx,
            y: self.y + dy,
            w,
            h,
        }
    }
}

struct Hud<'a> {
    team: Option<&'a crate::Team>,
    items: &'a mut Vec<Item>,
    scale: f32,
    origin: [f32; 2],
    w: f32,
    h: f32,
}

impl Hud<'_> {
    fn shape(&mut self, [x, y, w, h]: [f32; 4], color: u32, alpha: f32, kind: u32, angle: f32) {
        let k = self.scale;
        self.items.push(Item::ui(
            x * k + self.origin[0],
            y * k + self.origin[1],
            w * k,
            h * k,
            color,
            alpha,
            kind,
            angle,
        ));
    }

    fn paint(&mut self, face: Slab, color: u32, alpha: f32) {
        self.shape([face.x, face.y, face.w, face.h], color, alpha, 3, SLANT);
    }

    fn slab(&mut self, x: f32, y: f32, w: f32, h: f32, color: u32) {
        self.paint(Slab::within([x, y, w, h]), color, 1.);
    }

    fn panel(&mut self, rect: [f32; 4], accent: Option<(f32, u32)>) -> Slab {
        let face = Slab::within(rect);
        self.paint(face.part(-3., -3., face.w + 6., face.h + 8.), INK, 1.);
        self.paint(face, NAVY, 1.);
        if let Some((width, color)) = accent {
            self.paint(face.part(0., 0., width, face.h), color, 1.);
        }
        face
    }

    fn mark(&mut self, x: f32, y: f32, d: f32, color: u32, kind: u32) {
        self.shape([x - d * 0.5, y - d * 0.5, d, d], color, 1., kind, 0.);
    }

    fn line(&mut self, [x, y]: [f32; 2], [u, v]: [f32; 2], thick: f32, color: u32) {
        let len = sqrt((u - x) * (u - x) + (v - y) * (v - y));
        self.shape(
            [(x + u - len) * 0.5, (y + v - thick) * 0.5, len, thick],
            color,
            1.,
            0,
            atan2(v - y, u - x),
        );
    }

    fn label(&mut self, x: f32, y: f32, size: f32, color: u32, s: &str) {
        let k = self.scale;
        text(
            self.items,
            x * k + self.origin[0],
            y * k + self.origin[1],
            size * k,
            color,
            s,
        );
    }

    fn centered(&mut self, x: f32, y: f32, size: f32, color: u32, s: &str) {
        self.label(x - width(size, s) * 0.5, y, size, color, s);
    }

    fn fit(&mut self, x: f32, y: f32, cap: f32, room: f32, color: u32, s: &str) {
        let size = cap.min(room / width(1., s));
        self.centered(x, y + (cap - size) * 0.5, size, color, s);
    }

    fn tag(&mut self, x: f32, y: f32, color: u32, s: &str) {
        let cap = 19_f32.min((self.w - 80.) / width(1., s));
        let w = width(cap, s) + 42.;
        self.panel([x - w * 0.5, y, w, cap + 20.], Some((7., color)));
        self.centered(x, y + 9., cap, color, s);
    }

    fn meter(&mut self, rect: [f32; 4], ratio: f32, color: u32, ticks: usize) {
        let bar = Slab::within(rect);
        self.paint(bar.part(-3., -3., bar.w + 6., bar.h + 6.), INK, 1.);
        self.paint(bar, STEEL, 1.);
        let fill = bar.w * ratio.clamp(0., 1.);
        if fill > 0. {
            self.paint(bar.part(0., 0., fill, bar.h), color, 1.);
            self.paint(bar.part(0., 0., fill, 2.), WHITE, 0.53);
        }
        for i in 1..ticks {
            let x = bar.w * i as f32 / ticks as f32;
            self.paint(bar.part(x - 1., 0., 2., bar.h), INK, 0.8);
        }
    }

    fn cinematic(&mut self, s: &State) {
        use crate::arena::ease;
        let t = s.gate as f32;
        let bar = 74. * ease(t, 0., 22.) * (1. - ease(t, 316., 350.));
        self.shape([0., 0., self.w, bar], INK, 1., 0, 0.);
        self.shape([0., self.h - bar, self.w, bar], INK, 1., 0, 0.);
        let fade = ease(t, 1., 20.) * (1. - ease(t, 24., 53.));
        self.shape([0., 0., self.w, self.h], 0x050814, fade, 0, 0.);
        if (47. ..154.).contains(&t) {
            let text = format!("ROUND {}     /     THE HOLLOW COURT", s.wave);
            self.centered(self.w * 0.5, self.h - 48., 20., GOLD, &text);
        }
        if (247. ..329.).contains(&t) {
            let size = 34. + 15. * ease(t, 247., 268.);
            let mid = self.w * 0.5;
            let y = self.h - 115.;
            self.paint(Slab::within([mid - 300., y - 14., 600., 78.]), INK, 0.88);
            for dir in [-1., 1.] {
                let x = mid + dir * 266.;
                self.line([x - dir * 35., y + 24.], [x, y + 24.], 3., GOLD);
                self.mark(x, y + 24., 14., RED, 2);
            }
            self.centered(mid, y + (49. - size) * 0.5, size, WHITE, "THE HOLLOW KING");
        }
    }

    fn mission(&mut self, s: &State) {
        let left = s.horde.remaining();
        let sector = s.district();
        let boss = s.horde.bots.iter().find(|b| b.kind >= 12 && b.hp > 0);
        let title = mission_title(s, boss.is_some());
        let detail = if s.wave == 0 {
            "HOSTILES INBOUND".to_owned()
        } else if left > 0 {
            format!("{} HOSTILE{} LEFT", left, if left == 1 { "" } else { "S" })
        } else {
            format!(
                "ROUND {} IN {}S",
                s.wave.saturating_add(1),
                s.wait.div_ceil(60)
            )
        };
        let panel_w = 292_f32
            .max(width(16., &detail) + 55.)
            .max(width(24., title) + 60.);
        let mission = self.panel([28., 44., panel_w, 77.], Some((7., GOLD)));
        self.slab(26., 18., 179., 33., INK);
        self.slab(30., 21., 171., 27., GOLD);
        self.fit(116., 26., 17., 150., WHITE, DISTRICTS[sector]);
        self.slab(195., 21., 120., 28., INK);
        self.fit(257., 27., 15., 108., WHITE, &wave_label(s));
        self.label(
            mission.left_at(15.) + 16.,
            mission.y + 15.,
            24.,
            WHITE,
            title,
        );
        self.label(
            mission.left_at(50.) + 16.,
            mission.y + 50.,
            16.,
            if left > 0 { GOLD } else { COOL },
            &detail,
        );

        let prompt = s.time < 480 && s.wave < 2;
        let credit = if prompt { GOLD } else { NAVY };
        if TOUCH {
            let face = self.panel([31., 125., 292., 60.], Some((8., GOLD)));
            self.paint(face.part(124., 0., face.w - 124., 60.), GOLD, 1.);
            self.fit(103., 144., 24., 102., GOLD, &format!("{} CR", s.credits));
            self.fit(239., 140., 29., 126., INK, "BUILD");
        } else {
            let wallet = Slab::within([31., 126., 269., 34.]);
            self.paint(wallet, INK, 1.);
            self.paint(wallet.part(wallet.w - 130., 0., 130., wallet.h), credit, 1.);
            self.fit(100., 133., 18., 116., GOLD, &format!("{} CR", s.credits));
            self.fit(
                230.,
                133.,
                18.,
                120.,
                if prompt { INK } else { WHITE },
                "B    BUILD",
            );
        }
        if let Some(bot) = boss {
            let x = self.w * 0.5;
            let (w, y, top) = boss_rows(self.w, panel_w);
            self.titan_bar(s, bot, w, y, panel_w);
            if let Some((attack, counter)) = crate::enemies::warning(s) {
                let p = s.body;
                // A countdown means the player's position is in the actual
                // damage footprint. Moving out of it clears the clock.
                let danger = s.horde.danger([p.x, p.y, p.z]);
                let tint = if danger.is_some() { RED } else { GOLD };
                let heading = if let Some((ticks, _)) = danger {
                    let t = ticks.div_ceil(6);
                    format!("{attack}    /    {}.{}S", t / 10, t % 10)
                } else {
                    attack.to_owned()
                };
                self.panel([x - 188., top, 376., 67.], Some((9., tint)));
                self.fit(x, top + 8., 20., 334., tint, &heading);
                self.fit(x, top + 35., 22., 334., WHITE, counter);
            }
        }
    }

    fn radar(&mut self, s: &State) {
        let (x, y) = (self.w - 107., 105.);
        let (sn, cs) = sin_cos(s.yaw);
        let map = |u: f32, v: f32| {
            let (dx, dy) = (u - s.body.x, v - s.body.y);
            let r = sqrt(dx * dx + dy * dy).max(38.);
            let k = 63. / r;
            [x + (cs * dx - sn * dy) * k, y - (sn * dx + cs * dy) * k]
        };
        self.mark(x, y, 161., INK, 1);
        self.mark(x, y, 153., STEEL, 1);
        self.mark(x, y, 148., NAVY, 1);
        self.mark(x, y, 93., STEEL, 4);
        for i in 0..12 {
            let (u, v) = sin_cos(i as f32 * TAU / 12.);
            let n = if i % 3 == 0 { 65. } else { 69. };
            self.line([x + u * n, y + v * n], [x + u * 73., y + v * 73.], 2., COOL);
        }
        for side in [-1., 1.] {
            self.line([x, y], [x + side * 43., y - 54.], 1.6, STEEL);
        }
        let (u, v) = sin_cos(s.time as f32 * 0.032);
        self.line([x, y], [x + u * 71., y - v * 71.], 1.5, 0x25778A);
        self.centered(x - sn * 76., y - cs * 76. - 7., 14., WHITE, "N");
        let left = s.horde.remaining();
        if left <= 10 {
            for b in s.horde.bots.iter().filter(|b| b.hp > 0 && b.kind < 12) {
                let [u, v] = map(b.x, b.y);
                self.mark(u, v, 13., INK, 1);
                self.mark(u, v, 10., if b.charge > 0 { WHITE } else { RED }, 1);
            }
        }
        for friend in self.team.into_iter().flat_map(crate::Team::others) {
            let p = friend.runner.body;
            let [u, v] = map(p.x, p.y);
            let r = ((u - x) * (u - x) + (v - y) * (v - y)).sqrt();
            let scale = (14. / r.max(0.001)).max(1.);
            self.friend_pin(friend, [x + (u - x) * scale, y + (v - y) * scale], 15.);
        }
        let boss = &s.horde.bots[0];
        let active = boss.kind >= 12 && boss.hp > 0;
        if active {
            self.titan_blip(boss, map(boss.x, boss.y));
        }
        for side in [-1., 1.] {
            self.line([x, y - 6.], [x + side * 5., y + 5.], 4., WHITE);
        }
        let label = if active {
            format!(
                "BOSS   /   {} M",
                s.distance([boss.x, boss.y]).round() as u32
            )
        } else if left > 10 {
            "UAV  /  LAST 10".to_string()
        } else {
            format!("{}   KILLS", s.kills)
        };
        self.slab(x - 74., 187., 148., 29., INK);
        self.fit(x, 193., 16., 130., GOLD, &label);
    }

    fn overslop(&mut self, s: &State, y: f32) {
        use crate::drive::{DURATION, PULSE, WINDOW};
        let d = s.drive;
        let active = d.active > 0;
        // Activation consumes the move chain. Keep all three cells lit
        // throughout the bonus and drain the separate timing rail instead.
        let (lit, time, accent) = if active {
            (3, d.active as f32 / DURATION as f32, GOLD)
        } else {
            (d.links(), d.window as f32 / WINDOW as f32, CYAN)
        };
        let face = Slab::within([47., y, 324., 35.]);
        self.paint(face, INK, 1.);
        self.paint(
            face.part(2., 2., 114., 27.),
            if active { GOLD } else { NAVY },
            1.,
        );
        let x = face.left_at(15.);
        self.centered(
            x + 59.,
            y + 7.,
            16.,
            if active { INK } else { CYAN },
            "OVERSLOP",
        );
        for i in 0..3 {
            let cell = face.part(121. + i as f32 * 20., 6., 16., 19.);
            self.paint(cell, if i < lit { accent } else { STEEL }, 1.);
            if i < lit {
                let flash = if active {
                    d.active > DURATION - 7 || d.pulse > PULSE - 6
                } else {
                    i + 1 == lit && d.window > WINDOW - 6
                };
                self.paint(
                    cell.part(0., 0., cell.w, if flash { cell.h } else { 4. }),
                    WHITE,
                    0.79,
                );
            }
        }
        if active {
            let t = d.active.div_ceil(6);
            self.fit(x + 224., y + 8., 15., 79., WHITE, "KO WAVES");
            self.centered(
                x + 288.,
                y + 8.,
                15.,
                GOLD,
                &format!("{}.{}S", t / 10, t % 10),
            );
        } else {
            self.fit(x + 247., y + 8., 15., 115., COOL, "LINK 3 MOVES");
        }
        let rail = face.part(2., 30., face.w - 4., 3.);
        self.paint(rail, STEEL, 1.);
        if time > 0. {
            self.paint(rail.part(0., 0., rail.w * time, rail.h), accent, 1.);
        }
    }

    fn vitals(&mut self, s: &State) {
        let y = self.h - 92.;
        let p = &s.body;
        let color = if s.health < 28 { RED } else { GREEN };
        let cross = if s.defense.healing > 14 { WHITE } else { color };
        self.panel([26., y, 323., 65.], None);
        self.slab(38., y - 29., 89., 30., INK);
        self.centered(78., y - 23., 17., GOLD, &format!("LV {:02}", s.level()));
        if let Some(left) = p.climb_remaining() {
            let speed = (p.vz + 0.5) as u32;
            self.slab(116., y - 26., 229., 28., NAVY);
            self.fit(
                190.,
                y - 20.,
                15.,
                124.,
                COOL,
                &format!("CLIMB   /   {speed} M/S"),
            );
            self.meter([264., y - 17., 65., 8.], left, CYAN, 1);
        } else {
            let status = format!("{}   /   {} M/S", p.mode(), (p.speed() + 0.5) as u32);
            self.slab(116., y - 26., width(15., &status) + 29., 28., NAVY);
            self.label(128., y - 20., 15., COOL, &status);
        }
        self.mark(63., y + 32., 52., INK, 2);
        self.shape([50., y + 28., 26., 8.], cross, 1., 0, 0.);
        self.shape([59., y + 19., 8., 26.], cross, 1., 0, 0.);
        self.fit(
            124.,
            y + 15.,
            34.,
            66.,
            if s.defense.healing > 0 { GREEN } else { WHITE },
            &s.health.to_string(),
        );
        self.meter(
            [166., y + 12., 161., 17.],
            s.health as f32 / s.max_health() as f32,
            color,
            5,
        );
        self.overslop(s, y - 64.);
        self.defense_strip(s, y - 94.);
        let ready = 1. - p.dodge_cooldown as f32 / 42.;
        self.meter([165., y + 40., 73., 9.], ready, CYAN, 1);
        self.label(
            245.,
            y + 37.,
            15.,
            if p.dodge_cooldown == 0 { CYAN } else { COOL },
            if TOUCH { "DODGE" } else { "Q  DODGE" },
        );
    }

    fn loadout(&mut self, s: &State, reachable: bool) {
        let y = self.h - 92.;
        let x = self.w - 349.;
        let i = s.weapon as usize;
        let color = illustration::accent(1, i);
        self.panel([x, y, 323., 65.], None);
        let low = s.low_ammo();
        let melee = i == crate::arsenal::FANG;
        let banner = if s.reload > 0 {
            "RELOADING".to_owned()
        } else if low {
            "R   RELOAD".to_owned()
        } else if s.weapon != 0 || s.tier[i] > 1 {
            format!("{}   MK {}", NAMES[i], s.tier[i])
        } else {
            NAMES[i].to_owned()
        };
        self.fit(
            x + 98.,
            y + 12.,
            20.,
            159.,
            if low { RED } else { color },
            &banner,
        );
        let fill = if melee {
            s.slash_ready()
        } else if s.reload > 0 {
            s.reload as f32 / 104.
        } else {
            s.ammo as f32 / s.capacity() as f32
        };
        self.meter(
            [x + 18., y + 41., 157., 10.],
            fill,
            if low { RED } else { color },
            if s.reload > 0 || melee {
                1
            } else {
                s.capacity() as usize / 2
            },
        );
        if melee {
            self.centered(
                x + 239.,
                y + 20.,
                22.,
                color,
                if fill < 1. { "SLASH" } else { "READY" },
            );
        } else {
            self.centered(
                x + 221.,
                y + 11.,
                42.,
                if low { RED } else { WHITE },
                &format!("{:02}", s.ammo),
            );
            self.label(x + 251., y + 29., 20., COOL, &format!("/ {}", s.capacity()));
        }
        let power = s.power as usize;
        let gear = if power == 0 {
            if s.inventory > 1 {
                "X   SWAP"
            } else {
                "B   BUILD"
            }
            .to_owned()
        } else if s.deploy > 0 {
            format!("T   {}   {}S", POWERS[power], s.deploy.div_ceil(60))
        } else {
            format!("T   {}", POWERS[power])
        };
        let w = (width(16., &gear) + 32.).clamp(120., 202.);
        let tint = if s.deploy > 0 {
            COOL
        } else {
            [GOLD, VIOLET, 0xFF883E, CYAN][power]
        };
        self.slab(self.w - 32. - w, y - 30., w, 32., INK);
        self.fit(self.w - 32. - w * 0.5, y - 23., 16., w - 20., tint, &gear);
        let room = 323. - w;
        self.slab(x, y - 27., room + 4., 29., NAVY);
        self.fit(
            x + room * 0.5,
            y - 20.,
            15.,
            room - 13.,
            if reachable { CYAN } else { COOL },
            ["E   GRAPPLE", "Z   GRAPPLE", "H   GRAPPLE"][s.prefs.hook as usize],
        );
        if s.overclock > 0 {
            self.slab(x + 145., y - 58., 172., 28., INK);
            self.fit(
                x + 231.,
                y - 52.,
                16.,
                149.,
                CYAN,
                &format!("OVERCLOCK   X{}", s.overclock),
            );
        }
        if s.hot_swap > 0 {
            self.slab(x, y - 58., 144., 28., INK);
            self.fit(x + 72., y - 52., 16., 127., GOLD, "HOT SWAP   3X");
        }
    }

    fn targets(&mut self, s: &State, aspect: f32) {
        let k = self.scale;
        let screen = |p: [f32; 3]| project(s, aspect, p).map(|[x, y]| [x / k, y / k]);
        // Use the hit's world position so numbers stay on the target as the
        // player turns, then rise and shrink during their final few ticks.
        for (i, e) in s.effects.iter().enumerate() {
            if !matches!(e.kind, 1 | 2) || e.age > 26 {
                continue;
            }
            let Some([u, v]) = screen(e.pos) else {
                continue;
            };
            let age = e.age as f32;
            let pop = (1. - age / 8.).max(0.);
            let scale = ((27. - age) / 7.).min(1.);
            if e.kind == 2 {
                let x = u - 55.;
                let y = v - 48. - 1.75 * age;
                self.mark(x, y, (93. + 22. * pop) * scale, INK, 5);
                self.mark(x, y, (81. + 22. * pop) * scale, 0xFF6736, 5);
                self.centered(x, y - 12. * scale, (24. + 8. * pop) * scale, WHITE, "KO!");
            } else {
                let x = u + 32. + (i % 3) as f32 * 12.;
                let y = v - 33. - 2.45 * age;
                self.centered(
                    x,
                    y,
                    (21. + 8. * pop) * scale,
                    GOLD,
                    &format!("+{}", e.amount),
                );
            }
        }
    }

    fn prompts(&mut self, s: &State) {
        let x = self.w * 0.5;
        // At the minimum HUD width, the longest tag can span both stacks.
        // Keep its lower edge clear of the barrier tab even at 900 high.
        let y = if (s.barrier > 0 || s.defense.count() > 0) && self.w < 1200. {
            (self.h * 0.76).min(self.h - 239.)
        } else {
            self.h * 0.76
        };
        let p = &s.body;
        // Boss calls take priority over movement hints. Keep them close
        // enough to the reticle to read while tracking an enemy.
        if crate::enemies::warning(s).is_some() {
            return;
        } else if s.wait > 0 && s.wave > 0 && !crate::arena::royal(s.wave) {
            let bonus = if s.wounded { "" } else { "FLAWLESS   /   " };
            self.tag(
                x,
                y,
                GOLD,
                &format!("{bonus}+{} CR   /   B   BUILD", s.round_pay),
            );
        } else if s.notice > 0 {
            self.tag(
                x,
                y,
                GOLD,
                &format!("{}   /   X TO SWAP", NAMES[s.weapon as usize]),
            );
        } else if p.tether.is_some() {
            self.tag(x, y, CYAN, "SPACE   LAUNCH   /   RELEASE TO COAST");
        } else if p.climbing() {
            self.tag(x, y, CYAN, "TAP SPACE TO KICK OFF");
        } else if p.mode() == "WALL RUN" {
            self.tag(x, y, CYAN, "SPACE   KICK OFF");
        } else if self.team.is_some() && s.wave == 0 && s.time > 0 {
            self.tag(x, y, CYAN, "STAY WITHIN 3 M TO REVIVE");
        } else if s.wave == 0 && s.time > 0 && self.w > 1170. {
            self.tag(
                x,
                self.h - 79.,
                WHITE,
                "WASD   MOVE   /   LMB   FIRE   /   B   BUILD",
            );
        }
    }

    fn title(&mut self, y: f32, kicker: &str, title: &str, sub: &str, color: u32) {
        let x = self.w * 0.5;
        self.tag(x, y, color, kicker);
        self.fit(x, y + 60., 72., self.w - 60., WHITE, title);
        self.fit(x, y + 158., 22., self.w - 60., COOL, sub);
    }

    fn ending(&mut self, s: &State) {
        use crate::arena::ease;
        let t = s.hurt as f32 - crate::sim::FALL_IMPACT as f32;
        if t < 0. {
            return;
        }
        let x = self.w * 0.5;
        let y = self.h * 0.5;
        let span = (self.w - 102.).min(818.);
        let motion = f32::from(s.prefs.motion) / 100.;
        let home = ease(t, 0., 20.);
        let shock = (1. - home) * motion;
        let head = y - 208.;
        for d in [-1., 1.] {
            let anchor = x + d * 107.;
            let k = (span * 0.5 - 107.) * home;
            let mut a = [anchor, head + 12.];
            for (u, v) in [
                (0.18, 0.),
                (0.24, 6.),
                (0.29, -16.),
                (0.33, 11.),
                (0.4, 0.),
                (1., 0.),
            ] {
                let b = [anchor + d * k * u, head + 12. + v * home];
                self.line(a, b, 3., RED);
                a = b;
            }
        }
        self.centered(x, head, 22., RED, "SIGNAL LOST");
        if t < 9. {
            return;
        }
        let entry = (1. - ease(t, 9., 21.)) * motion;
        let cap = (span / width(1., "RUN ENDED")).min(126.) * (1. + entry * 0.20);
        let title = y - 86. - cap * 0.5;
        self.centered(x - 6. - shock * 48., title + 13., cap, RED, "RUN ENDED");
        self.centered(x + shock * 28., title, cap, WHITE, "RUN ENDED");
        if t < 24. {
            return;
        }
        let stats = [
            ("ROUND", format!("{:02}", s.wave)),
            ("KILLS", s.kills.to_string()),
            ("CREDITS", s.earned.to_string()),
            (
                "TIME",
                format!("{:02}:{:02}", s.time / 3600, s.time / 60 % 60),
            ),
        ];
        let w = span * 0.25;
        for (i, (label, value)) in stats.iter().enumerate() {
            let u = t - 24. - i as f32 * 4.;
            if u < 0. {
                continue;
            }
            let cx = x + (i as f32 - 1.5) * w;
            let top = y + 24. + 22. * motion * (1. - ease(u, 0., 11.));
            if i != 0 {
                self.slab(cx - w * 0.5 - 11., top + 6., 24., 70., STEEL);
            }
            self.centered(cx, top, 18., COOL, label);
            self.fit(cx, top + 29., 43., w - 40., WHITE, value);
        }
        let reveal = RETRY_DELAY as f32;
        if t >= reveal {
            let top = y + 166. + (1. - ease(t, reveal, reveal + 14.)) * 18. * motion;
            let prompt = if let Some(team) = self.team {
                let spacing = 226_f32.min((self.w - 64.) / team.count as f32);
                for (i, name) in buddy::NAMES[..team.count].iter().enumerate() {
                    let (tint, value) = if team.votes[i] {
                        (GREEN, "READY")
                    } else {
                        (COOL, "WAITING")
                    };
                    self.fit(
                        x + (i as f32 - (team.count - 1) as f32 * 0.5) * spacing,
                        top - 42.,
                        18.,
                        spacing - 14.,
                        tint,
                        &format!("{name}  /  {value}"),
                    );
                }
                if team.votes[team.local] {
                    "WAITING FOR SQUAD"
                } else if TOUCH {
                    "TAP   /   VOTE TO RETRY"
                } else {
                    "ENTER   /   VOTE TO RETRY"
                }
            } else if TOUCH {
                "TAP   /   NEW RUN"
            } else {
                "ENTER   /   NEW RUN"
            };
            let width = width(26., prompt) + 84.;
            let rect = Slab::within([x - width * 0.5, top, width, 62.]);
            self.paint(rect.part(-4., 7., rect.w, rect.h), 0xA62630, 1.);
            self.paint(rect, GOLD, 1.);
            self.centered(x, top + 17., 26., INK, prompt);
        }
    }

    fn controls(&mut self, s: &State) {
        let x = self.w * 0.5;
        let y = self.h * 0.5 - 330.;
        self.title(
            y,
            "OVERSLOP",
            "PAUSED",
            "JUMP ALONG A WALL TO RUN. FACE IT AND HOLD W + SPACE TO CLIMB.",
            GOLD,
        );
        self.fit(
            x,
            y + 194.,
            19.,
            self.w - 72.,
            GOLD,
            "LINK 3 DIFFERENT MOVES FOR OVERSLOP. KOS TRIGGER SHOCKWAVES.",
        );
        for (n, (key, action)) in [
            ("WASD", "MOVE"),
            ("SHIFT", "SPRINT"),
            ("V", "TACTICAL SPRINT"),
            ("SPACE", "JUMP / CLIMB / MANTLE"),
            ("C", "SLIDE"),
            ("Q", "DODGE"),
            (
                ["E / K", "Z / K", "H / K"][s.prefs.hook as usize],
                "GRAPPLE",
            ),
            ("LMB", "FIRE"),
            ("R", "RELOAD"),
            ("X", "SWAP WEAPON"),
            ("T", "CAST POWER"),
            ("B", "BUILD MENU"),
            ("F / G", "INSPECT"),
            ("M", "BASIN MAP"),
        ]
        .into_iter()
        .enumerate()
        {
            let u = x - 326. + (n / 7) as f32 * 354.;
            let v = y + 233. + (n % 7) as f32 * 46.;
            self.slab(u, v, 88., 32., NAVY);
            self.centered(u + 44., v + 6., 18., CYAN, key);
            self.label(u + 99., v + 6., 18., WHITE, action);
        }
        if s.perks != 0 || s.defense.count() > 0 {
            let build = perks(s)
                .chain(
                    s.defense
                        .active()
                        .map(|i| crate::build::defense::MODULES[i].name),
                )
                .collect::<Vec<_>>()
                .join("   /   ");
            self.fit(x, y + 556., 17., self.w - 90., GOLD, &build);
        }
        self.fit(
            x,
            y + 583.,
            17.,
            self.w - 90.,
            CYAN,
            &format!(
                "{} CR     /     {}     /     {}",
                s.credits, NAMES[s.weapon as usize], POWERS[s.power as usize]
            ),
        );
        self.tag(x, y + 615., GOLD, "O   SETTINGS      P   RESUME");
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reload_prompt_only_appears_in_the_last_quarter_of_a_magazine() {
        let mut s = State::default();
        for weapon in 0..8 {
            s.weapon = weapon;
            s.tier[weapon as usize] = 3;
            s.reload = 0;
            s.ammo = s.capacity() / 4 + 1;
            assert!(!s.low_ammo());
            s.ammo -= 1;
            assert_eq!(s.low_ammo(), weapon != 6);
            s.reload = 1;
            assert!(!s.low_ammo());
        }
    }

    #[test]
    fn slab_accents_follow_the_face_at_every_height_and_width() {
        for (w, h) in [
            (376., 67.),
            (292., 77.),
            (144., 39.),
            (384., 65.),
            (220., 67.),
        ] {
            let face = Slab::within([35., 48., w, h]);
            let stripe = face.part(0., 0., 7., h);
            let foot = face.part(0., h - 4., face.w, 4.);
            assert!((stripe.left_at(h) - 35.).abs() < 0.001);
            assert!((face.x + face.w - (35. + w)).abs() < 0.001);
            assert!(stripe.x > stripe.left_at(h) + 0.25 * h);
            for y in [0., h * 0.5, h] {
                assert_eq!(stripe.left_at(y), face.left_at(y));
            }
            for y in [0., 2., 4.] {
                assert!((foot.left_at(y) - face.left_at(h - 4. + y)).abs() < 0.001);
            }
        }
    }

    #[test]
    fn summaries_distinguish_the_next_boss() {
        let mut s = State::default();
        s.wait = 60;
        for (wave, title) in [
            (4, "TITAN INBOUND"),
            (19, "WORLD-BREAKER INBOUND"),
            (59, "THE SEAL IS BREAKING"),
        ] {
            s.wave = wave;
            assert_eq!(mission_title(&s, false), title);
        }
    }

    #[test]
    fn the_map_names_the_court_during_the_entire_gate_sequence() {
        for wave in [30, 60] {
            let mut s = State::run(1, 0);
            s.wave = wave;
            s.gate = 1;
            s.wait = 0;
            assert_eq!(mission_title(&s, false), "THE SEAL IS BREAKING");
            s.gate = crate::arena::REVEAL + 1;
            assert_eq!(mission_title(&s, true), "BREAK THE CROWN");
            s.gate = 0;
            assert_eq!(mission_title(&s, true), "BREAK THE CROWN");
            assert_eq!(mission_title(&s, false), "CLEAR THE ESCORT");
        }
    }

    #[test]
    fn boss_callouts_follow_the_health_bar_onto_a_second_row() {
        for w in [760., 900., 1169., 1175., 1200., 1600., 1920.] {
            let panel = 60. + width(24., "SLAY WORLD-BREAKER");
            let (bar_w, top, callout) = boss_rows(w, panel);
            // The slanted bar extends ten units above its title. Leave a
            // visible gap below the wallet even on the narrowest screens.
            assert!(top - 10. > 160. || (w - bar_w) * 0.5 > panel + 28.);
            assert!(callout > top + 50.);
            assert!(callout + 67. < 310.);
        }
    }

    #[test]
    fn drive_lights_up_with_each_distinct_move_and_clears_on_expiry() {
        let mut s = State::default();
        let quads = |s: &State| {
            let mut items = Vec::new();
            compose(s, 1., s.grapple(), &mut items);
            items.len()
        };
        let idle = quads(&s);
        s.events = 32;
        s.link_motion(s.body);
        let first = quads(&s);
        assert!(first > idle);
        s.link_motion(s.body);
        assert_eq!(quads(&s), first);
        s.events = 16;
        s.link_motion(s.body);
        assert!(quads(&s) > first);
        s.events = 2;
        s.link_motion(s.body);
        assert!(s.drive.active > 0);
        assert!(quads(&s) > first);
        s.events = 0;
        for _ in 0..crate::drive::DURATION {
            s.link_motion(s.body);
        }
        assert_eq!(quads(&s), idle);
    }

    #[test]
    fn the_map_and_pause_mark_the_spent_revive() {
        let mut s = State::run(1, 0);
        s.perks = (1 << 16) | (1 << 17);
        assert_eq!(perks(&s).collect::<Vec<_>>(), ["LAST STAND", "BOUNTY"]);
        s.revive = true;
        assert_eq!(perks(&s).collect::<Vec<_>>(), ["LAST STAND USED", "BOUNTY"]);
    }

    #[test]
    fn both_shop_layouts_show_partial_health_and_shield_before_buying_supplies() {
        let mut s = State::run(1, 0);
        s.choosing = true;
        for aspect in [390. / 844., 16. / 9.] {
            let mut shop = |health, barrier| {
                s.health = health;
                s.barrier = barrier;
                let mut items = Vec::new();
                compose(&s, aspect, false, &mut items);
                items
            };
            let before = shop(32, 5);
            assert!(before != shop(23, 5), "health at {aspect}");
            assert!(before != shop(32, 9), "shield at {aspect}");
        }
    }

    #[test]
    fn shop_handles_sold_and_maxed_out_cards_at_both_widths() {
        let mut s = State::run(55, 0);
        s.choosing = true;
        s.tier = [1, 3, 2, 3, 1, 2, 3, 1];
        s.power_tier = [0, 3, 2, 3];
        s.inventory = 15;
        s.shop.sold = 0b101;
        let mut items = Vec::new();
        for aspect in [16. / 9., 4. / 3., 1., 390. / 844.] {
            for pointer in [true, false] {
                s.shop.pointer = pointer;
                for (mods, credits, equipped) in [(0, 0, 0), (7, 10, 2), (8, u32::MAX, 3)] {
                    s.credits = credits;
                    s.perks = (1 << mods) - 1;
                    s.weapon = equipped;
                    s.power = equipped;
                    for tab in 0..3 {
                        s.shop.tab = tab;
                        items.clear();
                        compose(&s, aspect, s.grapple(), &mut items);
                        assert!((200..crate::render::hud_slots(&s)).contains(&items.len()));
                    }
                }
            }
        }
    }

    #[test]
    fn map_fits_all_boss_rounds_and_full_inventory() {
        let mut items = Vec::new();
        for aspect in [16. / 9., 4. / 3., 980. / 900., 1., 9. / 16.] {
            for mask in [0, 0b1010_1001, u32::MAX] {
                let mut s = State::default();
                s.map = true;
                for wave in [0, 1, 4, 5, 10, 20, 30, 101] {
                    s.wave = wave;
                    s.horde.spawn(wave, [0.; 3], 74);
                    s.perks = if mask == u32::MAX {
                        // Long labels for all ten slots, with full-width counters.
                        s.credits = u32::MAX;
                        s.kills = u32::MAX;
                        s.earned = u32::MAX;
                        s.power = 3;
                        s.weapon = 0;
                        [3, 4, 5, 6, 7, 10, 12, 15]
                            .into_iter()
                            .fold(0, |mask, i| mask | (1 << i))
                    } else {
                        mask
                    };
                    s.defense.rank = if mask == 0 {
                        [0; 6]
                    } else {
                        [0, 2, 0, 0, 2, 0]
                    };
                    items.clear();
                    compose(&s, aspect, s.grapple(), &mut items);
                    assert!(
                        (350..crate::render::hud_slots(&s)).contains(&items.len()),
                        "map at wave {wave} has {} items",
                        items.len()
                    );
                }
            }
        }
    }

    #[test]
    fn the_team_panel_shows_a_rescue_and_records_each_retry_vote() {
        let mut squad = crate::coop::Squad::new(315, 2, exact_game_net::Seats::Four);
        let render = |d: &crate::coop::Squad| {
            let mut items = Vec::new();
            with_team(
                &d.world,
                16. / 9.,
                false,
                Some(&crate::Team::from_squad(d, 0)),
                &mut items,
            );
            assert!(items.len() < crate::render::hud_slots(&d.world));
            items
        };
        let play = render(&squad);
        squad.runner_mut(1).health = 0;
        assert!(render(&squad) != play);
        let rescue = render(&squad);
        squad.rescue[1] = 39;
        assert!(render(&squad) != rescue);
        squad.world.health = 0;
        squad.world.hurt = 156;
        squad.runner_mut(2).health = 0;
        assert_eq!(crate::Team::from_squad(&squad, 0).watch().unwrap().slot, 3);
        let waiting = render(&squad);
        squad.rescue[0] = 77;
        assert!(render(&squad) != waiting);
        squad.runner_mut(3).health = 0;
        for i in 0..squad.count() {
            let before = render(&squad);
            squad.votes[i] = true;
            assert!(render(&squad) != before, "vote {i} was invisible");
        }
    }

    #[test]
    fn every_encounter_and_run_screen_fits_the_overlay_budget() {
        let mut items = Vec::new();
        for aspect in [16. / 9., 4. / 3., 760. / 900., 9. / 16.] {
            let mut check = |s: &State| {
                items.clear();
                let mut squad = crate::coop::Squad::new(4, 0, exact_game_net::Seats::Four);
                squad.world = *s;
                for down in 0..=3 {
                    if down != 0 {
                        squad.runner_mut(down).health = 0;
                        squad.rescue[down] = 50;
                    }
                    let team = crate::Team::from_squad(&squad, 0);
                    items.clear();
                    with_team(s, aspect, s.grapple(), Some(&team), &mut items);
                    assert!(
                        items.len() < crate::render::hud_slots(s),
                        "party with {down} down needs {} quads at wave {}",
                        items.len(),
                        s.wave
                    );
                }
                items.clear();
                compose(s, aspect, s.grapple(), &mut items);
                assert!(
                    (20..crate::render::hud_slots(s)).contains(&items.len()),
                    "wave {} has {} quads",
                    s.wave,
                    items.len()
                );
            };
            let mut s = State::default();
            check(&s);
            for wave in [1, 5, 7, 10, 20, 30, 35, 101] {
                s.wave = wave;
                s.wait = 0;
                if wave >= 20 {
                    s.perks = 127;
                    s.power = 3;
                    s.deploy = 360;
                    s.hot_swap = 60;
                    s.barrier = 38;
                    s.defense.guard_hp = 8;
                    s.defense.rank = [1, 0, 0, 0, 0, 1];
                    s.defense.cooldown = 1700;
                    s.overclock = 2;
                    s.drive.active = crate::drive::DURATION;
                    s.drive.pulse = crate::drive::PULSE;
                }
                s.horde.spawn(wave, [0.; 3], 42);
                for (i, fx) in s.effects.iter_mut().enumerate() {
                    fx.age = i as u32;
                    fx.kind = if i % 2 == 0 { 1 } else { 2 };
                    fx.amount = 100;
                    fx.pos = [0., 12., 2.];
                }
                check(&s);
                s.map = true;
                check(&s);
                s.map = false;
                s.choosing = true;
                for tab in 0..3 {
                    s.shop.tab = tab;
                    check(&s);
                }
                s.choosing = false;
            }
            s.paused = true;
            check(&s);
            s.paused = false;
            s.health = 0;
            check(&s);
        }
    }
}

#[cfg(test)]
mod arena_tests {
    use super::*;
    use crate::{
        crosswind::{Match, Mode, Tag, COUNTDOWN},
        ArenaView,
    };
    use exact_game_core::math::Vec3;

    fn arena_items(game: Match, slot: usize) -> Vec<Item> {
        let mut s = State::default();
        s.body = game.players[slot].runner().body;
        s.yaw = 0.;
        s.pitch = 0.;
        let mut items = Vec::new();
        arena(
            &s,
            16. / 9.,
            ArenaView {
                game,
                slot,
                board: false,
                practice: false,
            },
            &mut items,
        );
        items
    }

    fn pins(game: Match, slot: usize) -> (usize, usize) {
        let items = arena_items(game, slot);
        let count = |tint: u32, kind: u32| {
            items
                .iter()
                .filter(|item| {
                    let (_, [_, y, _], [color, _, shape], _) = item.placement();
                    y > 120. && color == tint as f32 && shape == kind as f32
                })
                .count()
        };
        (count(0xff4056, 131), count(0x43f4ef, 2))
    }

    #[test]
    fn arena_pins_follow_the_viewer_on_both_sides_and_in_free_for_all() {
        for i in [0, 1] {
            let mut m = Match::new(Mode::Teams, 4).unwrap();
            m.tick = COUNTDOWN + 10;
            m.away = 1 << (i ^ 3);
            m.players[i].pawn.pos = Vec3::new(0., -12., 0.);
            m.players[i ^ 1].pawn.pos = Vec3::new(-1., -5., 0.);
            m.players[i ^ 2].pawn.pos = Vec3::new(1., -5., 0.);
            assert_eq!(pins(m, i), (1, 1));
            m.mode = Mode::FreeForAll;
            assert_eq!(pins(m, i), (2, 0));
            m.players[i ^ 1].hp = 0;
            m.away |= 1 << (i ^ 2);
            assert_eq!(pins(m, i), (0, 0));
        }
    }

    #[test]
    fn rival_pins_respect_cover_other_players_and_the_two_bridge_levels() {
        let mut m = Match::new(Mode::Teams, 4).unwrap();
        m.tick = COUNTDOWN + 10;
        m.away = 0b1100;
        for (x, z, expected) in [(8., 0., 0), (0., 4.7, 0), (0., 0., 1)] {
            m.players[0].pawn.pos = Vec3::new(x, -5., 0.);
            m.players[1].pawn.pos = Vec3::new(x, 2., z);
            assert_eq!(pins(m, 0).0, expected);
        }
        m.away = 0b1000;
        m.players[2].pawn.pos = Vec3::new(0., -2., 0.);
        assert_eq!(pins(m, 0), (0, 1));
    }

    #[test]
    fn clustered_ally_labels_stay_above_the_crowd() {
        let mut m = Match::new(Mode::Teams, 8).unwrap();
        m.tick = COUNTDOWN + 10;
        m.players[0].pawn.pos = Vec3::new(0., -13., 0.);
        for (j, p) in m.players[1..].iter_mut().enumerate() {
            p.pawn.pos = Vec3::new(0.08 * j as f32, -7. + j as f32, 0.);
        }
        let mut badges = 0;
        for item in arena_items(m, 0) {
            let (_, [_, y, _], [color, _, shape], _) = item.placement();
            if shape == 2. && color == 0x43f4ef as f32 && y > 120. {
                assert!(y + 20. < 450., "badge covers a player at {y}");
                badges += 1;
            }
        }
        assert_eq!(badges, 3);
    }

    #[test]
    fn arena_labels_fit_the_full_roster_in_play_and_at_the_buzzer() {
        let s = State::default();
        for mode in [Mode::Teams, Mode::FreeForAll] {
            let mut m = Match::new(mode, 8).unwrap();
            m.feed = [Tag {
                tick: COUNTDOWN + 1,
                killer: 3,
                victim: 7,
            }; 3];
            for (i, p) in m.players.iter_mut().enumerate() {
                p.kills = i as u16 + 11;
                p.deaths = 22;
            }
            for aspect in [0.48, 1., 1.78, 2.34] {
                for tick in [1, COUNTDOWN + 1, 2000] {
                    m.tick = tick;
                    for board in [false, true] {
                        m.winner = (tick == 2000 && board).then_some(0);
                        let mut items = Vec::new();
                        arena(
                            &s,
                            aspect,
                            ArenaView {
                                game: m,
                                slot: 2,
                                board,
                                practice: false,
                            },
                            &mut items,
                        );
                        assert!(
                            items.len() > 45 && items.len() < crate::render::hud_slots(&s),
                            "{} labels",
                            items.len()
                        );
                    }
                }
            }
        }
    }
}

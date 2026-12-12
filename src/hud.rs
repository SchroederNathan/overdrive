//! In-game instruments, event callouts and run screens. Positions are laid
//! out in the same 900-unit space as the overlay, with extra room in portrait.
use crate::{
    render::{project, text, width, Item},
    sim::{NAMES, PERKS},
    world, State,
};
use exact_game_core::math::{atan2, sin_cos, sqrt};
use std::f32::consts::TAU;

#[path = "map.rs"]
mod map;
mod market;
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

fn perks(s: &State) -> impl Iterator<Item = &'static str> + '_ {
    PERKS
        .iter()
        .enumerate()
        .filter_map(|(i, (name, _))| s.has(i).then_some(*name))
}

fn boosts(s: &State) -> impl Iterator<Item = String> + '_ {
    let first = PERKS.len() - s.boosts.len();
    PERKS[first..]
        .iter()
        .zip(s.boosts)
        .filter(|(_, count)| *count > 0)
        .map(|((name, _), count)| format!("{name} X{count}"))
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
    } else if boss {
        if s.in_court() {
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
pub(crate) fn compose(s: &State, aspect: f32, items: &mut Vec<Item>) {
    let scale = (900. * aspect / 760.).min(1.);
    let mut hud = Hud {
        items,
        scale,
        w: 900. * aspect / scale,
        h: 900. / scale,
    };
    if s.map {
        hud.map(s);
        return;
    }
    if s.paused || s.choosing || s.health == 0 {
        hud.shape([0., 0., hud.w, hud.h], INK, 0.71, 0, 0.);
        if s.paused {
            hud.controls(s);
        } else if s.health == 0 {
            hud.ending(s);
        } else {
            hud.upgrade(s);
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
    hud.loadout(s);
    hud.prompts(s);
    if crate::arena::royal(s.wave) && s.wait > 0 {
        let fade = 1. - crate::arena::ease((s.wait as f32 - 65.).abs(), 2., 24.);
        if fade > 0. {
            hud.shape([0., 0., hud.w, hud.h], INK, fade, 0, 0.);
        }
    }
}

struct Hud<'a> {
    items: &'a mut Vec<Item>,
    scale: f32,
    w: f32,
    h: f32,
}

impl Hud<'_> {
    fn shape(&mut self, [x, y, w, h]: [f32; 4], color: u32, alpha: f32, kind: u32, angle: f32) {
        let k = self.scale;
        self.items.push(Item::ui(
            x * k,
            y * k,
            w * k,
            h * k,
            color,
            alpha,
            kind,
            angle,
        ));
    }

    fn slab(&mut self, x: f32, y: f32, w: f32, h: f32, color: u32) {
        self.shape([x, y, w, h], color, 1., 3, 0.);
    }

    fn panel(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.slab(x - 3., y - 3., w + 6., h + 8., INK);
        self.slab(x, y, w, h, NAVY);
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
        text(self.items, x * k, y * k, size * k, color, s);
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
        self.panel(x - w * 0.5, y, w, cap + 20.);
        self.slab(x - w * 0.5 - 3., y, 7., cap + 20., color);
        self.centered(x, y + 9., cap, color, s);
    }

    fn meter(&mut self, [x, y, w, h]: [f32; 4], ratio: f32, color: u32, ticks: usize) {
        let shape = if w > 300. { 0 } else { 3 };
        self.shape([x - 3., y - 3., w + 6., h + 6.], INK, 1., shape, 0.);
        self.shape([x, y, w, h], STEEL, 1., shape, 0.);
        let fill = w * ratio.clamp(0., 1.);
        if fill > 0. {
            self.shape([x, y, fill, h], color, 1., shape, 0.);
            self.shape([x + 1., y, fill, 2.], WHITE, 0.53, shape, 0.);
        }
        for i in 1..ticks {
            self.shape(
                [x + w * i as f32 / ticks as f32 - 1., y, 2., h],
                INK,
                0.8,
                0,
                0.20,
            );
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
            self.shape([mid - 300., y - 14., 600., 78.], INK, 0.88, 3, 0.);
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
            .max(width(24., title) + 48.);
        self.panel(28., 44., panel_w, 77.);
        self.slab(28., 44., 7., 77., GOLD);
        self.slab(26., 18., 179., 33., INK);
        self.slab(30., 21., 171., 27., GOLD);
        self.fit(116., 26., 17., 150., WHITE, DISTRICTS[sector]);
        self.slab(200., 21., 115., 28., INK);
        self.fit(257., 27., 15., 108., WHITE, &wave_label(s));
        self.label(50., 59., 24., WHITE, title);
        self.label(48., 94., 16., if left > 0 { GOLD } else { COOL }, &detail);

        if let Some(bot) = boss {
            let x = self.w * 0.5;
            let w = (self.w * 0.33).clamp(330., 550.);
            // Drop to a second row when a longer objective needs more room.
            let y = if x - w * 0.5 < panel_w + 54. {
                148.
            } else {
                30.
            };
            let name = match bot.kind {
                12 => "MECH-TITAN  /  GOLIATH",
                13 => "WORLD-BREAKER",
                _ => "THE HOLLOW KING",
            };
            self.panel(x - w * 0.5, y - 7., w, 53.);
            self.centered(x, y, 21., WHITE, name);
            self.meter(
                [x - w * 0.5 + 34., y + 28., w - 68., 13.],
                bot.hp as f32 / bot.max_hp as f32,
                if bot.flash > 0 { WHITE } else { RED },
                10,
            );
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
        for (i, &p) in world::CHESTS.iter().enumerate() {
            if s.opened & (1 << i) == 0 && s.distance(p) < 38. {
                let [u, v] = map(p[0], p[1]);
                self.mark(u, v, 9., CYAN, 6);
            }
        }
        let left = s.horde.remaining();
        if left <= 10 {
            for b in s.horde.bots.iter().filter(|b| b.hp > 0) {
                let [u, v] = map(b.x, b.y);
                let d = if b.kind >= 12 { 17. } else { 10. };
                self.mark(u, v, d + 3., INK, 1);
                self.mark(u, v, d, if b.charge > 0 { WHITE } else { RED }, 1);
            }
        }
        for side in [-1., 1.] {
            self.line([x, y - 6.], [x + side * 5., y + 5.], 4., WHITE);
        }
        let label = if left > 10 {
            "UAV  /  LAST 10".to_string()
        } else {
            format!("{}   KILLS", s.kills)
        };
        self.slab(x - 74., 187., 148., 29., INK);
        self.fit(x, 193., 16., 130., GOLD, &label);
    }

    fn vitals(&mut self, s: &State) {
        let y = self.h - 92.;
        let p = &s.body;
        let color = if s.health < 28 { RED } else { GREEN };
        self.panel(26., y, 323., 65.);
        self.slab(38., y - 29., 79., 30., INK);
        self.centered(78., y - 23., 17., GOLD, &format!("LV {:02}", s.level()));
        let status = format!("{}   /   {} M/S", p.mode(), (p.speed() + 0.5) as u32);
        self.slab(116., y - 26., width(15., &status) + 29., 28., NAVY);
        self.label(128., y - 20., 15., COOL, &status);
        self.mark(63., y + 32., 52., INK, 2);
        self.shape([50., y + 28., 26., 8.], color, 1., 0, 0.);
        self.shape([59., y + 19., 8., 26.], color, 1., 0, 0.);
        self.fit(124., y + 15., 34., 66., WHITE, &s.health.to_string());
        self.meter(
            [166., y + 12., 161., 17.],
            s.health as f32 / s.max_health() as f32,
            color,
            5,
        );
        let ready = 1. - p.dodge_cooldown as f32 / 42.;
        self.meter([165., y + 40., 73., 9.], ready, CYAN, 1);
        self.label(
            245.,
            y + 37.,
            15.,
            if p.dodge_cooldown == 0 { CYAN } else { COOL },
            "Q  DODGE",
        );
    }

    fn loadout(&mut self, s: &State) {
        let y = self.h - 92.;
        let x = self.w - 349.;
        let i = s.weapon as usize;
        let color = [GOLD, CYAN, 0xFF803B, VIOLET][i];
        self.panel(x, y, 323., 65.);
        let banner = if s.reload > 0 {
            "RELOADING".to_string()
        } else if s.weapon != 0 {
            format!("{}   MK {}", NAMES[i], s.tier[i])
        } else {
            NAMES[i].to_string()
        };
        self.fit(x + 98., y + 12., 20., 159., color, &banner);
        let fill = if s.reload > 0 {
            s.reload as f32 / 104.
        } else {
            s.ammo as f32 / s.capacity() as f32
        };
        self.meter(
            [x + 18., y + 41., 157., 10.],
            fill,
            color,
            if s.reload > 0 {
                1
            } else {
                s.capacity() as usize / 2
            },
        );
        self.centered(
            x + 221.,
            y + 11.,
            42.,
            if s.ammo <= 3 { RED } else { WHITE },
            &format!("{:02}", s.ammo),
        );
        self.label(x + 251., y + 29., 20., COOL, &format!("/ {}", s.capacity()));
        let gear = if i == 0 {
            if s.inventory > 1 {
                "X   SWAP"
            } else {
                "R   RELOAD"
            }
            .to_owned()
        } else if s.deploy > 0 {
            format!("T   {}S", s.deploy.div_ceil(60))
        } else {
            format!("T   {}", ["", "ARC FIELD", "FIRE FIELD", "CRYO FIELD"][i])
        };
        let w = width(15., &gear) + 32.;
        self.slab(self.w - 32. - w, y - 26., w, 28., INK);
        self.centered(self.w - 32. - w * 0.5, y - 20., 15., color, &gear);
        if s.grapple() {
            self.slab(self.w - w - 188., y - 26., 154., 28., NAVY);
            self.fit(self.w - w - 111., y - 20., 15., 133., CYAN, "RMB   GRAPPLE");
        }
    }

    fn targets(&mut self, s: &State, aspect: f32) {
        let k = self.scale;
        let screen = |p: [f32; 3]| project(s, aspect, p).map(|[x, y]| [x / k, y / k]);
        for (i, &[x, y]) in world::CHESTS.iter().enumerate() {
            if s.opened & (1 << i) != 0 || !(3.0..32.0).contains(&s.distance([x, y])) {
                continue;
            }
            let top = [x, y, world::floor(x, y) + 1.67];
            if let Some([u, v]) = screen(top) {
                if world::clear(s.eye(), top) {
                    self.mark(u, v, 22., INK, 2);
                    self.mark(u, v, 17., CYAN, 6);
                    if s.horde.remaining() == 0 && s.distance([x, y]) < 12. {
                        self.centered(u, v - 35., 16., WHITE, "CACHE");
                    }
                }
            }
        }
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
        let y = self.h * 0.76;
        let p = &s.body;
        if let Some(i) = s.nearby_chest() {
            if s.reload == 0 {
                self.tag(
                    x,
                    y,
                    CYAN,
                    &format!("E   OPEN MK {} CACHE", 1 + (i % 6) / 2),
                );
            }
        } else if s.notice > 0 {
            self.tag(
                x,
                y,
                GOLD,
                &format!("{}   /   X TO SWAP", NAMES[s.weapon as usize]),
            );
        } else if p.tether.is_some() {
            self.tag(x, y, CYAN, "RELEASE RMB TO LAUNCH");
        } else if p.mode() == "WALL RUN" {
            self.tag(x, y, CYAN, "SPACE   KICK OFF");
        } else if s.grapple()
            && s.horde.remaining() == 0
            && world::anchor(p.x, p.y, p.eye(), s.direction()).is_some()
        {
            self.tag(x, y, CYAN, "HOLD RMB TO SWING");
        } else if s.wave == 0 && s.time > 0 && self.w > 1170. {
            self.tag(
                x,
                self.h - 79.,
                WHITE,
                "WASD   MOVE   /   LMB   FIRE   /   M   MAP",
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
        let x = self.w * 0.5;
        let y = self.h * 0.5 - 224.;
        self.title(
            y,
            "SIGNAL LOST",
            "RUN ENDED",
            "DODGE THE FLASH. CHANGE YOUR BUILD. GO AGAIN.",
            RED,
        );
        let minutes = s.time / 3600;
        let seconds = s.time / 60 % 60;
        let line = format!(
            "ROUND {:02}   /   KILLS {}   /   CACHES {}   /   {:02}:{:02}",
            s.wave,
            s.kills,
            s.opened.count_ones(),
            minutes,
            seconds
        );
        self.fit(x, y + 244., 24., self.w - 90., WHITE, &line);
        self.tag(x, y + 338., GOLD, "ENTER   NEW RUN");
    }

    fn controls(&mut self, s: &State) {
        let x = self.w * 0.5;
        let y = self.h * 0.5 - 330.;
        self.title(
            y,
            "OVERDRIVE",
            "PAUSED",
            "JUMP ALONG A WALL TO RUN. FACE A LEDGE AND JUMP TO CLIMB.",
            GOLD,
        );
        for (n, (key, action)) in [
            ("WASD", "MOVE"),
            ("SHIFT", "SPRINT"),
            ("V", "TACTICAL SPRINT"),
            ("SPACE", "JUMP / MANTLE"),
            ("C", "SLIDE"),
            ("Q", "DODGE"),
            ("RMB", "SWING"),
            ("LMB", "FIRE"),
            ("R", "RELOAD"),
            ("X", "SWAP WEAPON"),
            ("T", "DEPLOY FIELD"),
            ("E", "OPEN CACHE"),
            ("F / G", "INSPECT"),
            ("1 2 3", "CHOOSE UPGRADE"),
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
        if s.perks != 0 {
            let build = perks(s).collect::<Vec<_>>().join("   /   ");
            self.fit(x, y + 556., 17., self.w - 90., GOLD, &build);
        }
        if s.boosts != [0; 3] {
            let stacks = boosts(s).collect::<Vec<_>>().join("   /   ");
            self.fit(x, y + 584., 17., self.w - 90., CYAN, &stacks);
        }
        self.tag(x, y + 615., GOLD, "P   RESUME");
    }

    fn upgrade(&mut self, s: &State) {
        let x = self.w * 0.5;
        let y = self.h * 0.5;
        let story = match s.wave {
            1 => "GRAPPLE ONLINE! HOLD RMB ON A BLUE RING TO SWING.",
            2 => "THE SWARM CAN TRACK YOU ACROSS THE BASIN.",
            3 => "EVERY FIFTH ROUND DRAWS A TITAN INTO THE FIGHT.",
            5 => "GOLIATH WAS ONLY THE FIRST. KEEP MOVING.",
            8 => "LOOK FOR BLUE CACHE MARKERS ON YOUR RADAR.",
            12 => "THE KING IS CALLING HIS MACHINES HOME.",
            16 => "WORLD-BREAKER WAKES EVERY 20 ROUNDS.",
            20 => "THE FIRST SEAL IS BROKEN. THE COURT OPENS AT 30.",
            25 => "FIVE ROUNDS UNTIL THE KING OPENS HIS GATES.",
            _ => "OVERCHARGE YOUR BUILD. THESE BONUSES STACK.",
        };
        self.title(
            y - 314.,
            &format!("ROUND {:02} CLEAR   /   LEVEL {:02}", s.wave, s.level() + 1),
            "PICK AN UPGRADE",
            story,
            if s.wave == 1 { CYAN } else { GOLD },
        );
        let stack = self.w < 885.;
        let w = if stack {
            620.
        } else {
            (self.w / 3. - 48.).min(318.)
        };
        let h = if stack { 119. } else { 253. };
        for (i, perk) in s.deck().into_iter().enumerate() {
            let (title, detail) = PERKS[perk];
            let accent = [
                CYAN, GREEN, GOLD, CYAN, GREEN, 0xFF8D43, CYAN, GREEN, VIOLET, GOLD, CYAN, GREEN,
            ][perk];
            let u = if stack {
                x
            } else {
                x + (i as f32 - 1.) * (w + 30.)
            };
            let v = if stack {
                y - 92. + i as f32 * (h + 17.)
            } else {
                y - 70.
            };
            let l = u - w * 0.5;
            self.slab(l - 1., v + 6., w + 6., h + 4., accent);
            self.panel(l, v, w, h);
            self.slab(l + 20., v + 12., 47., 40., INK);
            self.slab(l + 20., v + 12., 5., 40., accent);
            self.centered(l + 44., v + 20., 22., accent, &(i + 1).to_string());
            let count = perk
                .checked_sub(PERKS.len() - s.boosts.len())
                .map_or(0, |j| s.boosts[j]);
            if count > 0 {
                let label = format!("OWNED X{count}");
                let y = v + if stack { 34. } else { 26. };
                self.fit(l + w - 75., y, 16., 104., accent, &label);
            }
            if stack {
                self.emblem(l + 129., v + 59., accent, perk);
                self.label(l + 202., v + 26., 29., WHITE, title);
                self.label(l + 202., v + 69., 20., accent, detail);
            } else {
                self.emblem(u, v + 79., accent, perk);
                self.fit(u, v + 151., 32., w - 42., WHITE, title);
                self.fit(u - 6., v + 205., 20., w - 54., accent, detail);
            }
        }
        self.tag(
            x,
            y + if stack { 354. } else { 240. },
            GOLD,
            &format!(
                "1   /   2   /   3      AUTO-PICK 1 IN {}S",
                s.wait.div_ceil(60)
            ),
        );
    }

    fn emblem(&mut self, x: f32, y: f32, color: u32, perk: usize) {
        self.mark(x, y, 100., INK, 2);
        self.mark(x, y, 95., color, 6);
        match perk {
            0 => {
                for t in [y - 9., y + 7.] {
                    for side in [-1., 1.] {
                        self.line([x, t - 5.], [x + side * 16., t + 6.], 7., color);
                    }
                }
            }
            1 => {
                for dir in [1., -1.] {
                    self.mark(x + dir * 8., y - 6., 22., color, 1);
                    self.line([x + dir * 11., y - 2.], [x, y + 11.], 15., color);
                }
                self.mark(x, y + 24., 8., color, 2);
            }
            4 | 7 => {
                if perk == 4 {
                    self.mark(x, y, 60., color, 6);
                }
                if perk == 7 {
                    self.mark(x, y, 49., color, 4);
                }
                self.shape([x - 16., y - 5., 32., 10.], color, 1., 0, 0.);
                self.shape([x - 5., y - 16., 10., 32.], color, 1., 0, 0.);
            }
            2 => {
                for t in [-14., 0., 14.] {
                    self.shape([x + t - 4., y - 15., 8., 30.], color, 1., 0, 0.45);
                }
            }
            3 | 5 => {
                self.line([x + 7., y - 21.], [x - 10., y + 2.], 8., color);
                self.line([x - 13., y + 1.], [x + 13., y - 1.], 8., color);
                self.line([x + 11., y - 2.], [x - 6., y + 21.], 8., color);
                if perk == 3 {
                    self.mark(x + 19., y - 11., 9., color, 1);
                    self.mark(x - 19., y + 11., 9., color, 1);
                }
            }
            6 => {
                for n in 0..6 {
                    let (a, b) = sin_cos(n as f32 * TAU / 6.);
                    self.line([x, y], [x + a * 21., y + b * 21.], 5., color);
                    self.mark(x + a * 21., y + b * 21., 8., color, 2);
                }
            }
            9 => {
                // Amplifier, three rising signal bars.
                for (i, h) in [13., 23., 33.].into_iter().enumerate() {
                    self.shape(
                        [x - 18. + i as f32 * 12., y + 12. - h, 8., h],
                        color,
                        1.,
                        0,
                        0.,
                    );
                }
            }
            10 => {
                // Plating, two reinforced chevrons under the top plate.
                self.line([x - 17., y - 13.], [x + 17., y - 13.], 6., color);
                for dy in [-3., 9.] {
                    for side in [-1., 1.] {
                        self.line([x + side * 16., y + dy - 3.], [x, y + dy + 6.], 6., color);
                    }
                }
            }
            11 => {
                // Reclaim, a rising plus.
                self.line([x - 11., y - 8.], [x + 11., y - 8.], 7., color);
                self.line([x, y - 19.], [x, y + 3.], 7., color);
                for side in [-1., 1.] {
                    self.line([x + side * 15., y + 9.], [x, y + 18.], 6., color);
                }
            }
            _ => {
                self.mark(x, y, 44., color, 4);
                self.line([x, y], [x, y - 14.], 5., color);
                self.line([x, y], [x + 12., y + 5.], 5., color);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summaries_distinguish_stack_counts_and_the_next_boss() {
        let mut s = State::default();
        s.boosts = [2, 0, 5];
        assert_eq!(
            boosts(&s).collect::<Vec<_>>(),
            ["AMPLIFIER X2", "RECLAIM X5"]
        );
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
    fn map_fits_all_boss_rounds_and_full_inventory() {
        let mut s = State::default();
        s.map = true;
        let mut items = Vec::new();
        for aspect in [16. / 9., 4. / 3., 980. / 900., 1., 9. / 16.] {
            for mask in [0, 0b1010_1001, u32::MAX] {
                for wave in [0, 1, 4, 5, 10, 20, 30, 101] {
                    s.wave = wave;
                    s.horde.spawn(wave, [0.; 3], 74);
                    s.perks = (1u32 << wave.min(7)) - 1;
                    s.boosts = if wave >= 20 { [1000; 3] } else { [0; 3] };
                    s.discovered = mask;
                    s.opened = if wave == 30 { mask } else { mask & 0xa5_5aa5 };
                    items.clear();
                    compose(&s, aspect, &mut items);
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
    fn every_encounter_and_run_screen_fits_the_overlay_budget() {
        let mut items = Vec::new();
        for aspect in [16. / 9., 4. / 3., 9. / 16.] {
            let mut check = |s: &State| {
                items.clear();
                compose(s, aspect, &mut items);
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
                    s.boosts = [1000; 3];
                }
                s.horde.spawn(wave, [0.; 3], 42);
                for (i, fx) in s.effects.iter_mut().enumerate() {
                    fx.age = i as u32;
                    fx.kind = if i % 2 == 0 { 1 } else { 2 };
                    fx.amount = 100;
                    fx.pos = [0., 12., 2.];
                }
                check(&s);
                s.choosing = true;
                check(&s);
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

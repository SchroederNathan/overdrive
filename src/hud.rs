//! In-game instruments, event callouts and run screens. Positions are laid
//! out in the same 900-unit space as the overlay, with extra room in portrait.
use crate::{
    render::{project, text, width, Item},
    sim::{NAMES, PERKS},
    world, State,
};
use exact_game_core::math::{atan2, sin, sin_cos, sqrt};
use std::f32::consts::TAU;

#[path = "map.rs"]
mod map;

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
const RELAYS: [&str; 4] = ["PUMP", "UPLINK", "QUARRY", "GATE"];
const MISSIONS: [&str; 4] = [
    "RETAKE THE PUMP",
    "RELIGHT THE UPLINK",
    "TAKE GOLIATH'S KEY",
    "BREACH TITAN GATE",
];
const DEFEND: [&str; 4] = [
    "PROTECT THE PUMP",
    "HOLD THE UPLINK",
    "BREAK GOLIATH",
    "STOP WORLD-BREAKER",
];

fn wave_label(s: &State) -> String {
    let wave = if s.wait > 0 {
        s.wave + 1
    } else {
        s.wave.max(1)
    };
    format!("WAVE {wave:02}/08")
}

fn mission_title(s: &State, boss: bool) -> &'static str {
    let defending = s.horde.remaining() > 0 && s.wave.is_multiple_of(2);
    let sector = s.objective();
    match (defending, sector, boss) {
        (false, _, _) => MISSIONS[sector],
        (true, 2, false) => "SECURE THE QUARRY",
        (true, 3, false) => "SECURE TITAN GATE",
        _ => DEFEND[sector],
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
    if s.paused || s.choosing || s.won || s.health == 0 {
        hud.shape([0., 0., hud.w, hud.h], INK, 0.71, 0, 0.);
        if s.paused {
            hud.controls(s);
        } else if s.won || s.health == 0 {
            hud.ending(s);
        } else {
            hud.upgrade(s);
        }
        return;
    }
    hud.targets(s, aspect);
    hud.mission(s);
    hud.radar(s);
    hud.vitals(s);
    hud.loadout(s);
    hud.prompts(s);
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

    fn mission(&mut self, s: &State) {
        let left = s.horde.remaining();
        let sector = s.objective();
        let boss = s.horde.bots.iter().find(|b| b.kind >= 12 && b.hp > 0);
        let title = mission_title(s, boss.is_some());
        let detail = if s.wave == 0 {
            "WORLD-BREAKER IS DRAINING THE OASIS".to_owned()
        } else if left > 0 {
            format!("{} HOSTILE{} LEFT", left, if left == 1 { "" } else { "S" })
        } else if s.wait > 0 {
            format!("NEXT WAVE IN {}S", s.wait.div_ceil(60))
        } else {
            [
                "RESTART THE WATER SUPPLY",
                "RESTORE THE SIGNAL",
                "DRAW GOLIATH OUT",
                "OPEN THE GATE",
            ][sector]
                .to_owned()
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
        self.centered(257., 27., 15., WHITE, &wave_label(s));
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
            let name = if bot.kind == 12 {
                "MECH-TITAN  /  GOLIATH"
            } else {
                "WORLD-BREAKER"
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
        let sector = s.objective();
        let goal = world::GOALS[sector];
        let [u, v] = map(goal[0], goal[1]);
        self.mark(u, v, 18., INK, 2);
        self.mark(u, v, 14., GOLD, 6);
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
            format!("{}   {} M", RELAYS[sector], s.distance(goal) as u32)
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
        self.centered(
            78.,
            y - 23.,
            17.,
            GOLD,
            &format!("LV {:02}", s.perks.count_ones() + 1),
        );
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
        let [x, y] = world::GOALS[s.objective()];
        let travel = s.horde.remaining() == 0 || s.wave % 2 == 1;
        if travel && !s.at_relay() && s.body.tether.is_none() {
            if let Some([u, v]) = screen([x, y, world::ground(x, y) + 7.5]) {
                let v = if (v - self.h * 0.5).abs() < 50. && (u - self.w * 0.5).abs() < 60. {
                    self.h * 0.5 - 56.
                } else {
                    v
                };
                if v > 40. && u > 20. && u < self.w - 20. {
                    let d = 28. + 2. * sin(s.time as f32 * 0.07);
                    self.mark(u, v, d + 7., INK, 2);
                    self.mark(u, v, d, GOLD, 6);
                    self.mark(u, v, 8., WHITE, 2);
                    if s.horde.remaining() == 0 && s.wave > 0 {
                        self.centered(
                            u,
                            v - 41.,
                            17.,
                            GOLD,
                            &format!("{} M", s.distance([x, y]) as u32),
                        );
                    }
                }
            }
        }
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
        if s.at_relay() {
            self.tag(
                x,
                y,
                GOLD,
                [
                    "E   RESTART PUMP",
                    "E   LIGHT UPLINK",
                    "E   DRAW OUT GOLIATH",
                    "E   OPEN TITAN GATE",
                ][s.objective()],
            );
        } else if let Some(i) = s.nearby_chest() {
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
        if s.won {
            self.title(
                y,
                "TITAN GATE   /   08 OF 08",
                "CYCLE BROKEN",
                "WORLD-BREAKER FELL. WATER FLOWS THROUGH THE OASIS AGAIN.",
                GREEN,
            );
        } else {
            self.title(
                y,
                "SIGNAL LOST",
                "RUN ENDED",
                "THE PUMPS ARE STILL SILENT. TRY A NEW BUILD.",
                RED,
            );
        }
        let minutes = s.time / 3600;
        let seconds = s.time / 60 % 60;
        let line = format!(
            "WAVE {:02}   /   KILLS {}   /   CACHES {}   /   {:02}:{:02}",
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
            ("E", "INTERACT"),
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
            let build = PERKS
                .iter()
                .enumerate()
                .filter_map(|(i, (name, _))| s.has(i).then_some(*name))
                .collect::<Vec<_>>()
                .join("   /   ");
            self.fit(x, y + 567., 17., self.w - 90., GOLD, &build);
        }
        self.tag(x, y + 615., GOLD, "P   RESUME");
    }

    fn upgrade(&mut self, s: &State) {
        let x = self.w * 0.5;
        let y = self.h * 0.5;
        let story = [
            "THE OASIS IS RUNNING DRY.",
            "GRAPPLE ONLINE! HOLD RMB ON A BLUE RING TO SWING.",
            "PUMP RESTORED. RELIGHT THE SPIRE UPLINK TO TRACE THE DRAIN.",
            "THE UPLINK IS IN REACH. RECONNECT IT.",
            "SIGNAL TRACED TO THE QUARRY. GOLIATH HAS THE GATE KEY.",
            "THE QUARRY IS CLEAR. CALL OUT GOLIATH AT THE RELAY.",
            "KEY RECOVERED. BREACH TITAN GATE TO STOP THE DRAIN.",
            "THE GATE IS EXPOSED. OPEN IT AND BRING DOWN WORLD-BREAKER.",
        ][s.wave.min(7) as usize];
        self.title(
            y - 314.,
            &format!(
                "WAVE {:02} CLEAR   /   LEVEL {:02}",
                s.wave,
                s.perks.count_ones() + 2
            ),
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
                CYAN, GREEN, GOLD, CYAN, GREEN, 0xFF8D43, CYAN, GREEN, VIOLET,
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
            "PRESS   1   /   2   /   3",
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
    fn map_fits_every_route_stage_and_full_inventory() {
        let mut s = State::default();
        s.map = true;
        let mut items = Vec::new();
        for aspect in [16. / 9., 4. / 3., 1., 9. / 16.] {
            for mask in [0, 0b1010_1001, 0xff_ffff] {
                for wave in 0..=8 {
                    s.wave = wave;
                    s.horde.spawn(wave, [0.; 3], 74);
                    s.perks = (1u32 << wave.min(7)) - 1;
                    s.discovered = mask;
                    s.opened = if wave == 8 { mask } else { mask & 0xa5_5aa5 };
                    items.clear();
                    compose(&s, aspect, &mut items);
                    assert!(
                        (350..850).contains(&items.len()),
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
                    (20..850).contains(&items.len()),
                    "wave {} has {} quads",
                    s.wave,
                    items.len()
                );
            };
            let mut s = State::default();
            check(&s);
            for wave in 1..=8 {
                s.wave = wave;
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
            s.won = true;
            check(&s);
            s.won = false;
            s.health = 0;
            check(&s);
        }
    }
}

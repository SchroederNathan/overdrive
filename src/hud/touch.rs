//! Landscape overlays. The active layout is also the hit-test geometry in
//! handheld.rs. The camera and crosshair use the full display at all times.
use super::*;
use crate::handheld::{Button, Overlay, BUTTONS, SETTING_ROWS, SETTING_STEP, SETTING_TOP};

pub(crate) fn compose(
    s: &State,
    aspect: f32,
    reachable: bool,
    opening: bool,
    pad: Overlay,
    items: &mut Vec<Item>,
) {
    let layout = pad.layout;
    let mut h = Hud {
        buddy: None,
        items,
        scale: 1.,
        origin: [0.; 2],
        w: layout.width,
        h: 900.,
    };
    if opening {
        h.start_screen();
        return;
    }
    if s.health == 0 {
        h.ending(s);
        return;
    }
    if s.map {
        h.map(s);
        return;
    }
    if s.paused || s.choosing {
        h.shape([0., 0., h.w, h.h], INK, 0.77, 0, 0.);
        if s.paused {
            if s.options.open {
                h.phone_settings(s);
            } else {
                h.phone_pause(s);
            }
        } else {
            h.origin = [layout.edge, layout.top];
            h.w = layout.usable();
            h.h -= layout.top + layout.bottom;
            h.market(s);
        }
        return;
    }
    if s.gate != 0 {
        h.cinematic(s);
        return;
    }
    h.targets(s, aspect);
    h.threat(s);
    h.origin = [layout.edge, layout.top];
    h.w = layout.usable();
    h.h -= layout.top + layout.bottom;
    h.mission(s);
    h.radar(s);
    h.vitals(s);
    h.ammo(s);
    h.origin = [0.; 2];
    h.w = layout.width;
    h.h = 900.;
    h.thumb_controls(s, pad, reachable);

    let cx = h.w * 0.5;
    let floor = 813. - layout.bottom;
    if s.wave > 0 && s.wait > 0 {
        h.tag(
            cx,
            floor - 5.,
            GOLD,
            &format!("+{} CR   /   TAP BUILD", s.round_pay),
        );
    } else if s.notice > 0 {
        h.tag(cx, floor - 5., GOLD, NAMES[s.weapon as usize]);
    } else if s.body.tether.is_some() {
        h.tag(cx, floor - 5., CYAN, "JUMP TO LAUNCH");
    } else if s.body.climbing() {
        h.tag(cx, floor - 5., CYAN, "TAP JUMP TO KICK OFF");
    } else if s.body.mode() == "WALL RUN" {
        h.tag(cx, floor - 5., CYAN, "JUMP TO KICK OFF");
    }
    if crate::arena::royal(s.wave) && s.wait > 0 {
        let fade = 1. - crate::arena::ease((s.wait as f32 - 65.).abs(), 2., 24.);
        if fade > 0. {
            h.shape([0., 0., h.w, h.h], INK, fade, 0, 0.);
        }
    }
}

impl Hud<'_> {
    fn phone_button(&mut self, x: f32, y: f32, w: f32, h: f32, name: &str, tint: u32) {
        let tab = Slab::within([x - w * 0.5, y - h * 0.5, w, h]);
        self.paint(tab.part(-5., -5., tab.w + 10., h + 15.), INK, 1.);
        self.paint(tab, tint, 1.);
        self.paint(tab.part(0., 0., tab.w, 4.), WHITE, 0.48);
        let sz = (h * 0.45).min(47.);
        self.fit(x, y - sz * 0.5, sz, tab.w - 36., INK, name);
    }

    fn start_screen(&mut self) {
        let x = self.w * 0.5;
        self.shape([0., 0., self.w, self.h], INK, 0.17, 0, 0.);
        let wide = (self.w * 0.66).min(1090.);
        self.shape(
            [x - wide * 0.5, 113., wide, wide * 224. / 1024.],
            0xffffff,
            1.,
            24,
            0.,
        );
        let baseline = 101. + wide * 224. / 1024.;
        self.slab(x - 173., baseline, 346., 51., INK);
        self.centered(x, baseline + 9., 32., WHITE, "ENDLESS ARENA");
        for dir in [-1., 1.] {
            self.shape([x + dir * 202. - 23., baseline, 46., 51.], GOLD, 1., 9, 0.);
        }
        self.phone_button(x, 639., 506., 122., "PLAY", GOLD);
        self.shape([x + 152., 605., 64., 68.], INK, 1., 27, 0.);
        self.slab(x - 362., 748., 724., 57., INK);
        self.fit(
            x,
            763.,
            26.,
            660.,
            WHITE,
            "LEFT THUMB   MOVE     /     RIGHT THUMB   AIM",
        );
    }

    fn phone_pause(&mut self, s: &State) {
        let x = self.w * 0.5;
        self.title(
            78.,
            &format!("ROUND {:02}    /    {} CR", s.wave.max(1), s.credits),
            "PAUSED",
            "PUSH THE STICK FARTHER TO SPRINT. DRAG FIRE TO TRACK A TARGET.",
            GOLD,
        );
        let hints = [
            (Button::Slide, "HOLD TO SLIDE ON LANDING"),
            (Button::Hook, "HOLD TO SWING"),
            (Button::Jump, "HOLD TO CLIMB WALLS"),
        ];
        for (i, (b, text)) in hints.iter().enumerate() {
            let u = x + (i as f32 - 1.) * 321.;
            self.slab(u - 150., 304., 300., 121., NAVY);
            self.shape([u - 29., 318., 58., 58.], CYAN, 1., 25 + *b as u32, 0.);
            self.fit(u, 387., 21., 246., WHITE, text);
        }
        self.phone_button(x, 551., 524., 102., "RESUME", GOLD);
        self.phone_button(x, 677., 524., 94., "SETTINGS", COOL);
        self.fit(
            x,
            786.,
            21.,
            860.,
            COOL,
            "TAP RADAR FOR THE MAP     /     TAP AMMO TO RELOAD",
        );
    }

    fn phone_settings(&mut self, s: &State) {
        let x = self.w * 0.5;
        self.centered(x, 58., 57., WHITE, "SETTINGS");
        for (i, (name, value, min, max, _)) in
            s.prefs.rows().into_iter().take(SETTING_ROWS).enumerate()
        {
            let y = SETTING_TOP + (i as f32 + 0.5) * SETTING_STEP;
            self.panel([x - 311., y - 29., 622., 58.], Some((6., CYAN)));
            let size = 26_f32.min(258. / width(1., name));
            self.label(x - 265., y - size * 0.5, size, WHITE, name);
            let text = match i {
                0 => format!("{value} DEG"),
                1 => ["NEAR", "FAR", "ULTRA"][value as usize].to_string(),
                2 | 5 | 7 => ["OFF", "ON"][value as usize].to_string(),
                _ => format!("{value}%"),
            };
            self.meter(
                [x + 16., y - 6., 125., 12.],
                (value - min) as f32 / (max - min) as f32,
                CYAN,
                0,
            );
            self.fit(x + 213., y - 13., 26., 105., GOLD, &text);
            for (dir, n, ok) in [(-1., "-", value > min), (1., "+", value < max)] {
                self.phone_button(
                    x + dir * 379.,
                    y,
                    128.,
                    56.,
                    n,
                    if ok { GOLD } else { STEEL },
                );
            }
        }
        for (dir, title) in [(-1., "BACK"), (0., "RESET"), (1., "RESUME")] {
            self.phone_button(
                x + dir * 304.,
                792.,
                287.,
                86.,
                title,
                if dir > 0. { GOLD } else { COOL },
            );
        }
    }

    fn ammo(&mut self, s: &State) {
        let i = s.weapon as usize;
        let melee = i == crate::arsenal::FANG;
        let tint = illustration::accent(1, i);
        let low = s.low_ammo();
        let x = self.w - 354.;
        let y = self.h - 119.;
        self.panel([x, y, 328., 92.], Some((8., tint)));
        let title = if s.reload > 0 {
            "RELOADING"
        } else if low {
            "RELOAD"
        } else {
            NAMES[i]
        };
        self.fit(
            x + 115.,
            y + 20.,
            24.,
            154.,
            if low { RED } else { tint },
            title,
        );
        let count = if melee {
            "READY".to_string()
        } else {
            format!("{:02}", s.ammo)
        };
        self.fit(
            x + 250.,
            y + 11.,
            42.,
            98.,
            if low { RED } else { WHITE },
            &count,
        );
        let progress = if s.reload > 0 {
            s.reload as f32 / 104.
        } else if melee {
            s.slash_ready()
        } else {
            s.ammo as f32 / s.capacity().max(1) as f32
        };
        self.meter(
            [x + 30., y + 63., 260., 11.],
            progress,
            if low { RED } else { tint },
            8,
        );
    }

    fn thumb_controls(&mut self, s: &State, pad: Overlay, reachable: bool) {
        let [x, y] = pad.stick;
        let [vx, vy] = pad.travel;
        let engaged = vx != 0. || vy != 0.;
        let edge = if s.body.mode() == "TAC SPRINT" {
            GOLD
        } else {
            CYAN
        };
        let disk = |h: &mut Self, x: f32, y: f32, r: f32, color, alpha, kind| {
            h.shape([x - r, y - r, r * 2., r * 2.], color, alpha, kind, 0.)
        };
        disk(self, x, y, 113., INK, 0.35, 1);
        disk(self, x, y, 110., INK, 0.83, 4);
        disk(
            self,
            x,
            y,
            104.,
            if engaged { edge } else { WHITE },
            0.56,
            4,
        );
        for i in 0..4 {
            let angle = i as f32 * TAU * 0.25;
            let (sn, cs) = sin_cos(angle);
            self.shape(
                [x + sn * 76. - 12., y - cs * 76. - 12., 24., 24.],
                WHITE,
                0.81,
                26,
                angle,
            );
        }
        disk(self, x + vx * 93., y - vy * 93., 46., INK, 0.78, 1);
        disk(
            self,
            x + vx * 93.,
            y - vy * 93.,
            38.,
            if engaged { edge } else { WHITE },
            0.78,
            1,
        );
        if !engaged && s.time < 240 {
            self.centered(x, y + 119., 20., WHITE, "MOVE");
        }
        let pause_x = pad.layout.width - pad.layout.edge - 290.;
        let pause_y = pad.layout.top + 69.;
        disk(self, pause_x, pause_y, 46., INK, 0.82, 1);
        for dir in [-1., 1.] {
            self.shape(
                [pause_x + dir * 10. - 6., pause_y - 18., 12., 36.],
                WHITE,
                1.,
                0,
                0.,
            );
        }
        for button in BUTTONS {
            use Button::*;
            let [u, v, r] = pad.layout.button(button);
            let (label, tint, ready) = match button {
                Fire => ("FIRE", GOLD, s.reload == 0 && s.punch == 0),
                Punch => (
                    "PUNCH",
                    GOLD,
                    s.punch == 0
                        && s.body.reach == 0
                        && s.body.brace().is_none()
                        && !crate::powers::casting(s),
                ),
                Jump => ("JUMP", WHITE, true),
                Dodge => ("DODGE", CYAN, s.body.dodge_cooldown == 0),
                Slide => ("SLIDE", WHITE, true),
                Hook => ("GRAPPLE", CYAN, reachable),
                Power if s.power == 0 => ("POWERS", GOLD, true),
                Power => (
                    "POWER",
                    illustration::accent(2, s.power as usize),
                    s.power != 0 && s.deploy == 0,
                ),
                Swap if s.inventory.count_ones() == 1 => ("ARSENAL", GOLD, true),
                Swap => ("SWAP", WHITE, true),
            };
            let on = pad.active(button);
            let tint = if ready { tint } else { COOL };
            let opacity = if ready { 0.93 } else { 0.54 };
            disk(self, u, v, r + 4., INK, 0.75, 1);
            disk(
                self,
                u,
                v,
                r,
                if on { tint } else { INK },
                if on { 0.99 } else { 0.35 },
                1,
            );
            disk(self, u, v, r, tint, opacity * 0.86, 4);
            let size = if button == Fire { r * 1.22 } else { r * 1.05 };
            self.shape(
                [u - size * 0.5, v - size * 0.5, size, size],
                if on { INK } else { tint },
                opacity,
                // Tile 32 starts the font atlas.
                if button == Punch {
                    131
                } else {
                    25 + button as u32
                },
                0.,
            );
            let time = if button == Power && s.deploy > 0 {
                Some(format!("{}S", s.deploy.div_ceil(60)))
            } else {
                None
            };
            if time.is_some()
                || s.time < 330
                || (button == Power && s.power == 0)
                || (button == Swap && s.inventory.count_ones() == 1)
            {
                let caption = time.as_deref().unwrap_or(label);
                let w = width(18., caption) + 25.;
                self.slab(u - w * 0.5, v + r - 16., w, 27., INK);
                self.centered(u, v + r - 12., 18., tint, caption);
            }
        }
    }
}

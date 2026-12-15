use super::*;
use crate::{arena::ease, enemies::Bot};

fn accent(kind: u8) -> u32 {
    match kind {
        12 => GOLD,
        13 => 0xFF762C,
        _ => VIOLET,
    }
}

impl Hud<'_> {
    // Expand the health bar itself during a drop, then settle into the
    // combat layout before the first tell. Keep the crosshair clear.
    pub(super) fn titan_bar(&mut self, s: &State, b: &Bot, w: f32, y: f32, panel: f32) {
        let name = match b.kind {
            12 => "GOLIATH",
            13 => "WORLD-BREAKER",
            _ => "THE HOLLOW KING",
        };
        let x = 0.5 * self.w;
        let age = s.round_age as f32;
        let expand = if b.kind == 14 || b.charge != 0 {
            0.
        } else {
            ease(age, 0., 10.) * (1. - ease(age, 34., 47.))
        };
        // Below the mission the limiting edge is the radar's distance tab.
        let edge = if y > 160. { 200. } else { panel + 42. };
        let w = w + (self.w - 2. * edge - w).clamp(0., 138.) * expand;
        let h = 53. + 29. * expand;
        let face = self.panel([x - w * 0.5, y - 7., w, h], None);
        let tint = accent(b.kind);
        for side in [false, true] {
            let inset = |d: f32, width: f32| if side { face.w - d - width } else { d };
            self.paint(face.part(inset(0., 7.), 0., 7., h), tint, 1.);
            if expand > 0. {
                for i in 0..3 {
                    let dx = 11. + i as f32 * 9.;
                    let stripe = face.part(inset(dx, 6.), 0., 6., h - 23.);
                    self.paint(stripe, tint, expand * (1. - 0.27 * i as f32));
                }
            }
        }
        self.fit(
            x + 3.,
            y + expand,
            21. + 26. * expand,
            face.w - 88.,
            WHITE,
            name,
        );
        self.meter(
            [x - w * 0.5 + 34., y + h - 25., w - 68., 13.],
            b.hp as f32 / b.max_hp.max(1) as f32,
            if b.flash > 0 { WHITE } else { RED },
            10,
        );
    }

    // The escort pips wait for the last ten. The titan is always trackable,
    // including during its entrance behind the player at a closed basin rim.
    pub(super) fn titan_blip(&mut self, b: &Bot, [x, y]: [f32; 2]) {
        self.mark(x, y, 28., INK, 2);
        self.mark(x, y, 23., accent(b.kind), 2);
        self.mark(x, y, 13., if b.charge > 0 { WHITE } else { INK }, 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_active_titan_gets_an_entrance_and_stays_on_a_crowded_radar() {
        let mut s = State::run(5, 0);
        s.wave = 20;
        s.wait = 0;
        s.horde.spawn(s.wave, [0.; 3], 6);
        assert!(s.horde.remaining() > 11);
        for w in [760., 1080., 1140., 1600., 2320.] {
            let count = |s: &State, radar: bool| {
                let mut items = Vec::new();
                let mut hud = Hud {
                    buddy: None,
                    items: &mut items,
                    w,
                    h: 900.,
                    scale: 1.,
                    origin: [0.; 2],
                };
                if radar {
                    hud.radar(s);
                } else {
                    hud.mission(s);
                }
                items.len()
            };
            s.round_age = 18;
            let arrival = count(&s, false);
            s.round_age = 60;
            assert!(arrival > count(&s, false));
            let mut clear = s;
            clear.horde.bots[0].hp = 0;
            assert!(count(&s, true) > count(&clear, true));
        }
    }
}

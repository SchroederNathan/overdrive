//! Evening lights between the upper storeys. The two ends follow the
//! collision roofs. Lamps hang from the heavy lead and festival kites
//! from the lighter one. Match the pin and crest heights in art/mains.py.
use super::*;
use exact_game_core::math::sqrt;

const BRACKET: usize = strand::STONE + 1;
const LEADS: usize = BRACKET + 1;
pub(super) const LAMP: usize = LEADS + 1;
pub(super) const KITE: usize = LAMP + 1;

type Address = [i16; 2];

// The local lines avoid the air tram, roadsigns and lifts. Pair actual
// street addresses so changing a sill or the terrain preserves the mounts.
// A lateral shift in metres leaves the deck and its two railings open.
const RUNS: &[(Address, Address, f32)] = &[
    ([-377, -41], [-357, -45], 0.00), // Greenwash Ferry
    ([-431, -13], [-433, 8], 0.00),   // Greenwash Ferry
    ([-350, 70], [-376, 70], 0.00),   // The Catch
    ([-237, 125], [-210, 125], 2.66), // The Catch
    ([52, 40], [18, 53], 2.66),       // The Bath Exchange
    ([-46, 10], [-65, -3], 0.00),     // The Bath Exchange
    ([-124, 283], [-103, 279], 0.00), // Kite Market
    ([-269, 320], [-258, 260], 0.00), // Kite Market
    ([319, 317], [351, 301], 2.66),   // Storm Port
    ([241, 328], [242, 288], 1.40),   // Storm Port
    ([-405, 471], [-409, 510], 0.00), // Bellows
    ([-366, 533], [-370, 559], 2.73), // Bellows
    ([-183, 435], [-223, 452], 2.66), // Switchback
    ([79, 483], [70, 455], -2.66),    // Waste Heat
    ([415, 528], [411, 501], 0.00),   // The Siding
    ([360, 506], [347, 467], 2.33),   // The Siding
    ([-289, 722], [-272, 728], 0.00), // Vesper
    ([-118, 751], [-80, 731], 2.66),  // Western Vigil
    ([313, 693], [303, 715], 0.00),   // The Pilgrimage
];

fn rooftop([x, y]: Address) -> &'static Block {
    let (x, y) = (f32::from(x), f32::from(y));
    nearby(x, y, 0.)
        .find(|b| b.x == x && b.y == y && b.kind >= wards::FIRST)
        .expect("missing house on a lamp run; fix: move the attachment to a surveyed address")
}

fn foot(b: &Block, dx: f32, dy: f32, [px, py]: [f32; 2]) -> [f32; 3] {
    let t = ((b.hx - 0.96 - dx.signum() * px) / dx.abs().max(0.001))
        .min((b.hy - 0.96 - dy.signum() * py) / dy.abs().max(0.001));
    [b.x + px + t * dx, b.y + py + t * dy, b.top]
}

impl Scenery {
    pub(super) fn string_lights(&mut self) {
        for (i, &(a, b, shift)) in RUNS.iter().enumerate() {
            let (a, b) = (rooftop(a), rooftop(b));
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let step = shift / sqrt(dx * dx + dy * dy);
            let offset = [-dy * step, dx * step];
            let near = foot(a, dx, dy, offset);
            let far = foot(b, -dx, -dy, offset);
            let [x, y, z] = near;
            let (u, v, rise) = (far[0] - x, far[1] - y, far[2] - z);
            let len = sqrt(u * u + v * v);
            let sag = (len * 0.079).min(3.4);
            let yaw = atan2(-v, u);
            let (s, c) = sin_cos(yaw);
            let mark = sector(x, y) as f32 + (i * 37 % 53) as f32 / 54.;
            for at in [near, far] {
                self.styled(BRACKET, at, [1.; 3], yaw, mark, 219.);
            }
            let center = [x + 0.5 * u, y + 0.5 * v, z + 1.44 + rise * 0.5];
            let leads = Item::place(LEADS, center, [len, 1., 1.], yaw, mark).slope(rise, sag);
            self.0.push(Decor {
                id: LEADS,
                item: leads,
                distance: 154.,
                radius: 0.5 * (len + rise.abs()) + 1.17 * sag + 0.61,
            });
            // Pins lie on rings of the exported lead, including on the
            // long crossing. A tiny loop stays attached as the kite twists.
            let pins: &[(usize, usize)] = if len < 19. {
                &[(KITE, 7), (LAMP, 16), (KITE, 25)]
            } else if len < 35. {
                &[
                    (KITE, 5),
                    (LAMP, 9),
                    (KITE, 13),
                    (KITE, 19),
                    (LAMP, 23),
                    (KITE, 27),
                ]
            } else {
                &[
                    (KITE, 4),
                    (LAMP, 6),
                    (KITE, 10),
                    (KITE, 14),
                    (LAMP, 16),
                    (KITE, 18),
                    (KITE, 22),
                    (LAMP, 26),
                    (KITE, 28),
                ]
            };
            for &(id, pin) in pins {
                let t = pin as f32 / 32.;
                let (across, hang) = if id == LAMP {
                    (-0.402, sag)
                } else {
                    (0.402, sag * 1.17)
                };
                let alt = z + 1.44 + t * rise - 4. * hang * t * (1. - t);
                let at = [x + u * t + across * s, y + v * t + across * c, alt];
                let scale = if id == LAMP {
                    1.
                } else {
                    0.91 + (pin % 3) as f32 * 0.091
                };
                self.styled(id, at, [scale; 3], yaw, mark, 103.);
            }
        }
    }
}

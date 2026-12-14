//! Share the UI atlas with the street signs. RGB stores filtered coverage.
//! The HUD and numbered depot stencils use signed distance in alpha.
use super::{letters, FONT};
use crate::world::wards::NEIGHBORHOODS;

const W: usize = 384;
const H: usize = 48;

// Keep the smaller letters legible as the camera races towards a sign.
// The blue channel holds three smaller copies in each 192 x 48 cell.
fn print(name: &str, strip: &mut [u8]) {
    let width: usize = letters(name).map(|j| FONT[j] as usize).sum();
    assert!(
        width <= W - 8,
        "long sign; fix: shorten the neighborhood name"
    );
    let gap = ((W - 8 - width) / name.len().saturating_sub(1).max(1)).min(5);
    let mut x = (W - width - gap * (name.len() - 1)) / 2;
    for j in letters(name) {
        let advance = FONT[j] as usize;
        for y in 3..45 {
            let start = 96 + (j / 16 * 56 + y) * 768 + j % 16 * 48;
            for k in 2..advance + 7 {
                let dst = &mut strip[y * W + x + k - 4];
                // Reconstruct one texel of coverage around the zero crossing
                // at 128 before making the smaller copies for distant signs.
                let a = FONT[start + k].saturating_sub(112).saturating_mul(8);
                *dst = (*dst).max(a);
            }
        }
        x += advance + gap;
    }
}

pub(super) fn atlas() -> Vec<u8> {
    let mut rgba: Vec<u8> = FONT[96..].iter().flat_map(|v| [0, 0, 0, *v]).collect();
    let mut strip = vec![0; W * H];
    assert!(
        NEIGHBORHOODS.len() <= 28,
        "full atlas; fix: reserve more cells for street signs"
    );
    for (i, place) in NEIGHBORHOODS.iter().enumerate() {
        strip.fill(0);
        print(place.name, &mut strip);
        let u = i % 4 * 192;
        let v = i / 4 * 48;
        for (level, left, top, channel) in [
            (0, i % 2 * W, i % 14 / 2 * H, i / 14),
            (1, u, v, 2),
            (2, u, v + 24, 2),
            (3, u + 96, v + 24, 2),
        ] {
            for y in 0..H >> level {
                let base = 4 * ((y + top) * 768 + left) + channel;
                for x in 0..W >> level {
                    let at = y * W + x;
                    if level > 0 {
                        // Each reduction overwrites pixels only after they were read.
                        let src = 2 * at;
                        let sum = strip[src] as u16
                            + strip[src + 1] as u16
                            + strip[src + W] as u16
                            + strip[src + W + 1] as u16;
                        strip[at] = ((sum + 2) / 4) as u8;
                    }
                    rgba[base + 4 * x] = strip[at];
                }
            }
        }
    }
    rgba
}

#[test]
fn hud_glyphs_have_a_distance_ramp_and_leave_room_for_sampling() {
    for ch in b'!'..=b'~' {
        let j = (ch.to_ascii_uppercase() - 32) as usize;
        let mut ramp = [false; 4];
        for y in 0..56 {
            let start = 96 + (j / 16 * 56 + y) * 768 + j % 16 * 48;
            for (x, &d) in FONT[start..start + 48].iter().enumerate() {
                if x == 0 || x == 47 || y == 0 || y == 55 {
                    assert!(d < 128, "clipped glyph {}", ch as char);
                }
                // Two texels on either side of the shared contour.
                if (64..192).contains(&d) {
                    ramp[((d - 64) / 32) as usize] = true;
                }
            }
        }
        assert_eq!(ramp, [true; 4], "missing distances for {}", ch as char);
    }
}

#[test]
fn street_names_have_clear_borders_at_all_scales_and_leave_every_glyph_intact() {
    let rgba = atlas();
    assert_eq!(rgba.len(), 768 * 336 * 4);
    for (i, &coverage) in FONT[96..].iter().enumerate() {
        assert_eq!(rgba[i * 4 + 3], coverage);
    }
    for (i, place) in NEIGHBORHOODS.iter().enumerate() {
        let u = (i % 4) * 192;
        let v = (i / 4) * 48;
        let mut area = 0;
        for (scale, x, y, c, limit) in [
            (1, (i % 2) * 384, (i % 14 / 2) * 48, i / 14, 0),
            (2, u, v, 2, 0),
            (4, u, v + 24, 2, 24),
            (8, u + 96, v + 24, 2, 162),
        ] {
            let mut lit = 0;
            for j in 0..48 / scale {
                for k in 0..384 / scale {
                    let ink = rgba[4 * ((y + j) * 768 + x + k) + c] as usize;
                    if k == 0 || k == 384 / scale - 1 || j == 0 || j == 48 / scale - 1 {
                        assert!(
                            ink <= limit,
                            "edge {} at {k},{j} / {scale} has {ink}",
                            place.name
                        );
                    }
                    lit += ink;
                }
            }
            if scale == 1 {
                assert!(lit > 100000, "no lettering in {}", place.name);
                area = lit;
            } else {
                assert!(
                    (lit * scale * scale).abs_diff(area) < area / 50,
                    "lost detail in {}",
                    place.name
                );
            }
        }
    }
}

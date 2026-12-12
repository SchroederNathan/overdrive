//! Short-lived ribbons use the same palette and depth limits as field effects.
//! Their geometry is derived entirely from the contacts saved by the simulation.
use super::{Item, State};
use std::f32::consts::TAU;

fn strip(at: [f32; 3], to: [f32; 3], width: f32, element: u8) -> Item {
    Item::place(30, at, to, width, 36.).slope((4 - element) as f32, 0.8)
}

pub(super) fn draw(s: &State, plates: &mut Vec<Item>) {
    // Do not retarget the visible arc when a creature moves, dies or a new
    // one appears behind the wall. Both jumps follow the original contacts.
    if s.flash < 6 {
        for pair in s.arc.windows(2) {
            let [Some(a), Some(b)] = *pair else { break };
            let mut last = a;
            let age = s.flash as f32;
            for i in 1..=8 {
                let t = i as f32 / 8.;
                let phase = i as f32 * 14.5 + (age * 0.5).floor() * 3.9;
                let kick = 1.3 * t * (1. - t);
                let mut p = std::array::from_fn(|j| a[j] + (b[j] - a[j]) * t);
                p[0] += phase.cos() * kick;
                p[1] += phase.sin() * kick;
                p[2] += (phase * 2.2).cos() * kick;
                plates.push(strip(last, p, 0.067 - 0.008 * age, 1));
                last = p;
            }
        }
    }

    // Limit the number of fronts when several frozen enemies shatter at once.
    // Each broken ring rises just above its own surface and fades by thinning.
    let mut rings = 0;
    for e in s.effects.iter().filter(|e| e.age < 21) {
        if e.kind == 5 && rings < 3 {
            rings += 1;
            let t = (e.age + 1) as f32 / 22.;
            let radius = e.amount as f32 * t * (2. - t);
            let mark = |i: usize| {
                let phase = i as f32 * TAU / 30. + t * 0.42;
                let (sn, cs) = phase.sin_cos();
                let x = e.pos[0] + cs * radius;
                let y = e.pos[1] + sn * radius;
                let floor = crate::world::floor(x, y);
                let z = if (floor - e.pos[2]).abs() < 2. {
                    floor + 0.12
                } else {
                    e.pos[2] - 0.4
                };
                [x, y, z + 0.06 * (phase * 9. + t * 3.).sin()]
            };
            let mut a = mark(0);
            for i in 1..=30 {
                let b = mark(i);
                if i % 5 != 0 && (b[2] - a[2]).abs() < 0.85 {
                    plates.push(strip(a, b, 0.078 * (1. - t), e.element));
                }
                a = b;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn even_a_full_chain_reaction_has_a_fixed_cost_and_ends() {
        let mut s = State::default();
        s.arc = [Some([0., 4., 1.]), Some([2., 4., 1.]), Some([3., 4., 1.])];
        s.flash = 0;
        for e in &mut s.effects {
            e.age = 5;
            e.kind = 5;
            e.amount = 8;
            e.element = 1;
        }
        let mut plates = Vec::new();
        draw(&s, &mut plates);
        assert!((17..=88).contains(&plates.len()));
        assert_eq!(&plates[0].0[..3], s.arc[0].as_ref().unwrap());
        assert_eq!(&plates[15].0[4..7], s.arc[2].as_ref().unwrap());
        s.flash = 6;
        for e in &mut s.effects {
            e.age = 21;
        }
        plates.clear();
        draw(&s, &mut plates);
        assert!(plates.is_empty());
    }
}

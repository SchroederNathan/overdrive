//! Sources attached to the baked scenery. A source owns a whole plume so
//! its particles enter and leave the frustum together.
use super::{landscape, Item};
const SMOKE: usize = 1;
const SPRAY: usize = 2;
const CINDER: usize = 3;
const HALO: usize = 4;
const UPDRAFT: usize = 7;

#[derive(Clone, Copy)]
pub(super) struct Source {
    base: Item,
    count: usize,
    bound: f32,
    reach: f32,
}

pub(super) fn survey() -> Vec<Source> {
    let mut fields = Vec::new();
    for d in landscape::scenery() {
        if !matches!(d.id, 55 | 110..=112 | 116 | 137) {
            continue;
        }
        let (id, [x, y, z], [w, _, _], yaw) = d.item.placement();
        let (s, c) = yaw.sin_cos();
        let mut at = |effect, u: f32, v: f32, h: f32, width, count, bound, reach| {
            let pos = [x + u * c + v * s, y + v * c - u * s, z + h];
            fields.push(Source {
                base: Item::place(effect, pos, [width, 1., 1.], 0., 0.),
                count,
                bound,
                reach,
            });
        };
        if id == 55 {
            // Splash ribbons already share the exact pool level.
            at(SPRAY, 0., 0., 0., w * 7.7, 11, 8., 146.);
            continue;
        }
        if id == 137 {
            at(UPDRAFT, 0., 0., 0.18, 0.94, 15, 6., 57.);
            continue;
        }
        for side in [-1., 1.] {
            match id {
                110 | 111 => at(CINDER, 0., 5.27 * side, 0.34, 3.67, 17, 6., 52.),
                112 => {
                    at(CINDER, 0., 6.98 * side, 0.55, 3.26, 20, 6., 58.);
                    for stack in [-1., 1.] {
                        // The two pairs are a half turn apart in wards::kiln.
                        at(
                            SMOKE,
                            side * 6.14,
                            side * stack * 2.81,
                            23.68 + (stack + 1.) * 1.71,
                            1.,
                            16,
                            33.,
                            382.,
                        );
                    }
                }
                116 => at(HALO, 0., side * 6.88, 13.32, 2.83, 1, 3., 143.),
                _ => {}
            }
        }
    }
    fields
}

pub(super) fn fill(
    sources: &[Source],
    eye: [f32; 3],
    visible: impl Fn(Item, f32) -> bool,
    items: &mut Vec<Item>,
) {
    for source in sources {
        let Source {
            mut base,
            count,
            bound,
            reach,
        } = *source;
        let [x, y, z, ..] = base.0;
        let range = (x - eye[0]).powi(2) + (y - eye[1]).powi(2) + (z - eye[2]).powi(2);
        if range >= reach * reach || !visible(base, bound) {
            continue;
        }
        base.0[5] = 1. - crate::arena::ease(range.sqrt(), 0.72 * reach, reach);
        for index in 0..count {
            base.0[3] = index as f32 / count as f32;
            items.push(base);
        }
    }
}

#[test]
fn openings_have_exactly_one_plume_and_no_dry_mist() {
    let emitters = survey();
    let count = |id: usize| {
        emitters
            .iter()
            .filter(|s| s.base.placement().0 == id)
            .count()
    };
    let sites = |id: usize| landscape::scenery().iter().filter(|d| d.id == id).count();
    assert!(sites(112) >= 4 && sites(55) > 18);
    assert_eq!(count(SMOKE), 4 * sites(112));
    assert_eq!(count(SPRAY), sites(55));
    assert_eq!(count(CINDER), 2 * (sites(110) + sites(111) + sites(112)));
    assert_eq!(count(HALO), 2 * sites(116));
    assert_eq!(count(UPDRAFT), crate::world::spillway::lifts().len());
    for plume in emitters {
        let (id, [x, y, z], ..) = plume.base.placement();
        if id == SPRAY {
            assert_eq!(crate::world::water(x, y), Some(z));
        }
    }
}

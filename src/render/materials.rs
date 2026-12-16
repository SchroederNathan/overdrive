//! The paint and glaze sheets are four independent linear masks, with no
//! transparency or colour transfer. Reduce them once at registration so a
//! distant road can filter a whole patch without shipping extra textures.
use exact_game_render_core::Registrar;

pub(super) fn register(r: &mut Registrar<'_>) {
    for (binding, side, data) in [
        (6, 512, &include_bytes!("../../assets/surfaces.rgba")[..]),
        (9, 256, &include_bytes!("../../assets/glaze.rgba")[..]),
        (14, 256, &include_bytes!("../../assets/leaves.rgba")[..]),
    ] {
        r.mip_texture(binding, [side; 2], reduce(side as usize, data));
    }
}

pub(super) fn reduce(mut side: usize, data: &[u8]) -> Vec<Vec<u8>> {
    assert!(
        side.is_power_of_two() && data.len() == side * side * 4,
        "invalid paint sheet; fix: bake a square power-of-two RGBA mask"
    );
    let mut levels = vec![data.to_vec()];
    while side > 1 {
        let src = levels.last().unwrap();
        let row = side * 4;
        side /= 2;
        let mut dst = Vec::with_capacity(side * side * 4);
        for pair in src.chunks_exact(row * 2) {
            for x in (0..row).step_by(8) {
                for i in x..x + 4 {
                    let sum = u16::from(pair[i])
                        + u16::from(pair[i + 4])
                        + u16::from(pair[i + row])
                        + u16::from(pair[i + row + 4]);
                    dst.push(((sum + 2) / 4) as u8);
                }
            }
        }
        levels.push(dst);
    }
    levels
}

#[test]
fn paint_levels_preserve_each_mask_and_average_both_axes() {
    let sheet: Vec<u8> = (0..16)
        .flat_map(|n| [n, n % 4 * 16, 128, 255 - n])
        .collect();
    let mip = reduce(4, &sheet);
    assert_eq!(mip.len(), 3);
    assert_eq!(mip[0], sheet);
    assert_eq!(
        mip[1],
        [3, 8, 128, 253, 5, 40, 128, 251, 11, 8, 128, 245, 13, 40, 128, 243]
    );
    assert_eq!(mip[2], [8, 24, 128, 248]);
}

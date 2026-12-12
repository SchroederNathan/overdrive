//! One shared sheet drives both pointer picking and drawing. Mouse movement is
//! measured in sheet units, independent of the display resolution.
type Rect = [f32; 4];

const CLOSE: Rect = [1050., 48., 179., 65.];
const REROLL: Rect = [954., 728., 277., 60.];

fn tab(i: usize) -> Rect {
    [56. + 392. * i as f32, 153., 384., 65.]
}
fn card(i: usize) -> Rect {
    [52. + 399. * i as f32, 245., 378., 454.]
}

pub(crate) fn shop_hit([x, y]: [f32; 2]) -> Option<u8> {
    let hit = |[u, v, w, h]: Rect| x >= u && x <= u + w && y >= v && y <= v + h;
    for i in 0..3 {
        if hit(tab(i)) {
            return Some(i as u8);
        }
        if hit(card(i)) {
            return Some(i as u8 + 3);
        }
    }
    if hit(REROLL) {
        Some(6)
    } else if hit(CLOSE) {
        Some(7)
    } else {
        None
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_purchases_reroll_and_resume_have_separate_targets() {
        for (i, center) in [
            [200., 187.],
            [575., 187.],
            [940., 187.],
            [205., 455.],
            [643., 540.],
            [1010., 571.],
            [1080., 755.],
            [1150., 85.],
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(
                shop_hit(center),
                Some(i as u8),
                "wrong target at {center:?}"
            );
        }
        for point in [
            [2., 2.],
            [640., 120.],
            [900., 230.],
            [640., 895.],
            [60., 735.],
        ] {
            assert_eq!(shop_hit(point), None);
        }
    }
}

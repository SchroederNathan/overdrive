//! Keep the original eight-byte preferences word shared with Swift and
//! Kotlin. Both toggles originally stored just one bit. Zero in their
//! unused bits restores the old full-volume, unmuted mix.
use game::preferences::Preferences;

pub(super) fn unpack(word: u64) -> Preferences {
    if word == 0 {
        return Preferences::default();
    }
    let [fov, detail, shadows, motion, sensitivity, invert, music, hook] = word.to_le_bytes();
    Preferences {
        fov,
        detail,
        motion,
        sensitivity,
        music,
        hook,
        shadows: shadows & 1,
        invert: invert & 1,
        muted: (invert >> 1) & 1,
        master: 100u8.saturating_sub(shadows >> 1),
    }
}

pub(super) fn pack(p: Preferences) -> u64 {
    let attenuation = 100u8.saturating_sub(p.master);
    u64::from_le_bytes([
        p.fov,
        p.detail,
        p.shadows | (attenuation << 1),
        p.motion,
        p.sensitivity,
        p.invert | (p.muted << 1),
        p.music,
        p.hook,
    ])
}

#[test]
fn remember_both_volumes_and_unmute_legacy_installations() {
    assert_eq!(unpack(0), Preferences::default());
    let old = u64::from_le_bytes([88, 0, 1, 90, 145, 1, 40, 2]);
    let initial = unpack(old);
    assert_eq!((initial.volume(), initial.music), (1., 40));
    assert_eq!(pack(initial), old);
    for master in 0..=100 {
        for flags in 0..8 {
            let p = Preferences {
                master,
                muted: flags & 1,
                shadows: flags >> 1 & 1,
                invert: flags >> 2,
                ..initial
            };
            assert_eq!(unpack(pack(p)), p);
        }
    }
}

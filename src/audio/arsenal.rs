//! Three short cues per reload keep the contacts synchronized to the rig,
//! even if the player opens Build and changes equipment mid-animation.
use super::{play, sample, Audio, SoundId, World};
use crate::State;

macro_rules! parts {
    ($prefix:literal) => {
        &[
            (
                concat!($prefix, "out"),
                include_bytes!(concat!("../../sound/", $prefix, "out.wav")),
            ),
            (
                concat!($prefix, "in"),
                include_bytes!(concat!("../../sound/", $prefix, "in.wav")),
            ),
            (
                concat!($prefix, "ready"),
                include_bytes!(concat!("../../sound/", $prefix, "ready.wav")),
            ),
        ]
    };
}

type Cue = (&'static str, &'static [u8]);
const RELOADS: [&[Cue]; 8] = [
    parts!(""),
    parts!("arc-"),
    parts!("solar-"),
    parts!("void-"),
    parts!("sidewinder-"),
    parts!("wildfire-"),
    &[], // Fang
    parts!("breacher-"),
];

pub(super) fn register(mut bank: Audio) -> Audio {
    for &(name, data) in RELOADS.into_iter().flatten() {
        bank = bank.sound(name, sample(data));
    }
    bank
}

pub(super) fn contacts(w: &World, previous: u32, s: &State) {
    // Some normalized frames occur twice on heavy items and are skipped on
    // faster ones. Only play a part on the first tick that reaches its mark.
    if s.reload > previous {
        for (mark, &(name, _)) in [1, 49, 81].into_iter().zip(RELOADS[s.weapon as usize]) {
            if previous < mark && s.reload >= mark {
                play(w, SoundId::named(name));
            }
        }
    }
}

//! Three short cues per reload keep the contacts synchronized to the rig,
//! even if the player opens Build and changes equipment mid-animation.
use super::{cues::RELOADS, Mix};
use crate::State;

pub(super) fn contacts(mix: &Mix<'_>, previous: u32, s: &State) {
    // Some normalized frames occur twice on heavy items and are skipped on
    // faster ones. Only play a part on the first tick that reaches its mark.
    if s.reload > previous {
        for (mark, &name) in [1, 49, 81].into_iter().zip(RELOADS[s.weapon as usize]) {
            if previous < mark && s.reload >= mark {
                mix.play(name, 1., 1.);
            }
        }
    }
}

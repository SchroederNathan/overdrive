//! Keep the short first-run example in sync with actual wave pacing.
#[path = "../examples/recording/mod.rs"]
mod recording;
use game::preferences::Preferences;
use overslop_mobile::play::Play;

#[test]
fn first_run_buys_a_shield_falls_and_restarts_with_two_thumbs() {
    let size = [1440, 720];
    let mut play = Play::new(
        0,
        size,
        Preferences {
            music: 0,
            detail: 2,
            ..Default::default()
        },
    )
    .unwrap();
    play.resize(size, [1800., 900.], [90., 0., 90., 34.])
        .unwrap();
    let mut track = recording::parse(include_str!("../examples/knockout.touch"), 1544).unwrap();
    let mut death = None;
    let mut retry = None;
    let mut dodged = false;
    for frame in 0..1544 {
        track.apply(frame, &mut play);
        let stereo = play.tick().unwrap();
        assert_eq!(stereo.len(), 1600);
        assert!(stereo.iter().all(|v| v.is_finite()));
        let state = play.state();
        if frame == 135 {
            assert!(state.choosing);
            assert_eq!(
                (state.defense.count(), state.barrier, state.credits),
                (1, 18, 0)
            );
        }
        dodged |= state.events & 2 != 0;
        if state.health == 0 && death.is_none() {
            death = Some((frame, state.kills));
        }
        if death.is_some() && state.health > 0 && retry.is_none() {
            retry = Some(frame);
            assert_eq!(
                (state.health, state.credits, state.kills, state.time),
                (100, 100, 0, 0)
            );
        }
    }
    assert!(dodged);
    assert_eq!(death, Some((1322, 2)));
    assert_eq!(retry, Some(1482));
    assert_eq!(play.state().wave, 1);
}

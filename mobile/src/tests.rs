use exact_game_session::core::{InputEvent, Player, Sim};
use game::handheld::{Controls, Phase::*};

struct Run {
    sim: Sim,
    pad: Controls,
}

impl Run {
    fn new() -> Self {
        let mut r = Self {
            sim: Sim::new::<game::TheGame>(game::Args::default(), game::SEED, game::IDENTITY)
                .unwrap(),
            pad: Controls::new(),
        };
        r.pad.resize(1800., 900., [0.; 4]);
        r.tap(900., 645.);
        assert!(r.pad.started());
        r
    }

    fn state(&self) -> game::State {
        *self.sim.world().resource::<game::State>()
    }

    fn touch(&mut self, id: u64, phase: game::handheld::Phase, x: f32, y: f32) {
        self.pad.touch(&self.state(), id, phase, [x, y]);
    }

    fn tap(&mut self, x: f32, y: f32) {
        self.touch(7, Down, x, y);
        self.touch(7, Up, x, y);
        self.run(1);
    }

    fn run(&mut self, n: u64) -> game::State {
        for _ in 0..n {
            for kind in self.pad.inputs(&self.state()) {
                self.sim
                    .input(InputEvent {
                        at: self.sim.tick(),
                        player: Player(0),
                        kind,
                    })
                    .unwrap();
            }
            self.sim.step(1);
        }
        self.state()
    }
}

#[test]
fn two_thumbs_can_sprint_aim_and_fire_then_release_in_either_order() {
    for first in [1, 2] {
        let mut r = Run::new();
        r.touch(1, Down, 220., 520.);
        r.touch(1, Move, 220., 361.);
        r.touch(2, Down, 1572., 525.);
        r.touch(2, Move, 1616., 555.);
        let s = r.run(18);
        assert!(s.shots >= 3 && s.yaw > 0.1 && s.pitch < 0.);
        assert!(s.body.speed() > 12.);
        r.touch(first, Up, 0., 0.);
        let stop = r.run(24);
        assert_eq!(stop.yaw, s.yaw);
        assert_eq!(stop.shots > s.shots, first == 1);
        assert_eq!(stop.body.speed() > 9., first == 2);
        r.touch(3 - first, Up, 0., 0.);
        let idle = r.run(30);
        assert!(idle.body.speed() < 0.1);
        assert_eq!(idle.shots, stop.shots);
    }
}

#[test]
fn build_touches_buy_from_all_three_tabs_and_never_bleed_into_play() {
    let mut r = Run::new();
    r.touch(1, Down, 1572., 525.);
    r.tap(180., 137.);
    assert!(r.state().choosing);
    let frozen = r.state().time;
    r.tap(900., 187.);
    assert_eq!(r.state().shop.tab, 1);
    r.tap(410., 350.);
    assert_eq!(r.state().weapon, 1);
    r.tap(1270., 187.);
    assert_eq!(r.state().shop.tab, 2);
    r.tap(430., 187.);
    assert_eq!(r.state().shop.tab, 0);
    r.tap(1394., 81.);
    assert!(!r.state().choosing);
    assert_eq!(r.state().time, frozen);
    assert_eq!(r.run(6).shots, 0);
    r.touch(1, Up, 1572., 525.);
    r.tap(1572., 525.);
    assert_eq!(r.state().shots, 1);
    let mut r = Run::new();
    r.tap(180., 137.);
    r.tap(900., 297.);
    assert!(r.state().credits < 100);
    assert!(r.state().choosing);
}

#[test]
fn every_mixed_mod_card_responds_on_inset_phones_and_tablets() {
    use game::build::{defense::*, ROLLING};
    // Tap the purchase strips in platform coordinates. Use independent
    // samples from each screen so regressions in the sheet transform fail.
    for (w, h, safe, xs, ys) in [
        (
            844.,
            390.,
            [47., 0., 47., 21.],
            [265., 430., 594.],
            [137., 197., 257.],
        ),
        (
            2400.,
            1080.,
            [77., 0., 0., 33.],
            [758., 1222., 1686.],
            [388., 558., 729.],
        ),
        (
            1024.,
            768.,
            [0., 0., 0., 20.],
            [210., 530., 850.],
            [280., 398., 516.],
        ),
    ] {
        for (slot, module) in [
            None,
            Some(MEND),
            Some(DYNAMO),
            Some(PACEMAKER),
            None,
            Some(BACKFEED),
            Some(FAILSAFE),
            Some(SIPHON),
            None,
        ]
        .into_iter()
        .enumerate()
        {
            let mut r = Run::new();
            r.pad.resize(w, h, safe);
            r.tap(safe[0] + h * 0.28, h * 0.15);
            let before = r.state();
            assert!(before.choosing && before.shop.tab == 0);
            let offer = before.offer(slot);
            r.tap(xs[slot % 3], ys[slot / 3]);
            let s = r.state();
            assert!(s.choosing && s.shop.tab == 0);
            assert_eq!((s.time, s.shots), (before.time, 0));
            let paid = before.credits - s.credits;
            if let Some(id) = module {
                assert_eq!(offer.name, MODULES[id].name);
                if id == BACKFEED {
                    assert_eq!(s.shop.message(), "EQUIP A POWER FIRST");
                    assert_eq!((s.defense, paid), (before.defense, 0));
                } else {
                    assert_eq!(s.defense.rank[id], 1, "{w}x{h} {}", offer.name);
                    assert_eq!(s.defense.count(), 1);
                    assert_eq!(paid, offer.price);
                }
                assert_eq!(s.perks, 0);
            } else {
                assert!(ROLLING.contains(&slot));
                assert!(s.has(offer.id), "{w}x{h} {}", offer.name);
                assert_eq!((s.defense.count(), paid), (0, offer.price));
            }
        }
    }
}

#[test]
fn background_cancels_a_held_trigger_and_a_new_life_needs_its_own_tap() {
    let mut r = Run::new();
    r.touch(3, Down, 1572., 525.);
    let s = r.run(12);
    assert!(s.shots > 0);
    r.pad.suspend(&s);
    assert!(r.run(1).paused);
    assert_eq!(r.run(60).time, s.time);
    r.tap(900., 565.);
    assert!(!r.state().paused);
    assert_eq!(r.run(60).shots, s.shots);
    let lost = r.run(1500);
    assert_eq!(lost.health, 0);
    r.tap(900., 660.);
    assert_eq!(r.state().health, 100);
    assert_eq!(r.state().shots, 0);
}

#[test]
fn cancellation_orientation_changes_and_settings_are_safe() {
    let mut r = Run::new();
    r.touch(44, Down, 1572., 525.);
    r.touch(44, Cancel, 1572., 525.);
    assert_eq!(r.run(1).shots, 0);
    r.tap(1500., 58.);
    assert!(r.state().paused);
    r.tap(900., 645.);
    assert!(r.state().options.open);
    for (i, value) in [80, 2, 0, 90, 105, 1, 95, 1, 95].into_iter().enumerate() {
        let less = matches!(i, 2 | 3 | 6 | 8);
        r.tap(if less { 580. } else { 1220. }, 171. + i as f32 * 65.);
        let p = r.state().prefs;
        assert_eq!(
            [
                p.fov,
                p.detail,
                p.shadows,
                p.motion,
                p.sensitivity,
                p.invert,
                p.master,
                p.muted,
                p.music
            ][i],
            value
        );
    }
    r.tap(900., 795.);
    assert_eq!(r.state().prefs, Default::default());
    r.tap(1210., 795.);
    assert!(!r.state().paused);
    r.tap(1690., 103.);
    assert!(r.state().map);
    r.pad.back(&r.state());
    assert!(!r.run(1).map);
    r.touch(13, Down, 1572., 525.);
    r.run(6);
    let shots = r.state().shots;
    r.pad.resize(844., 390., [47., 0., 47., 21.]);
    assert_eq!(r.run(12).shots, shots);
    r.tap(108., 60.);
    assert!(r.state().choosing);
    // Buy shield at the right of the first row on an inset screen.
    r.tap(590., 126.);
    assert!(r.state().credits < 100);
}

#[test]
fn a_quick_jump_and_slide_land_even_between_display_refreshes() {
    let mut r = Run::new();
    r.touch(1, Down, 245., 560.);
    r.touch(1, Move, 245., 384.);
    r.run(15);
    r.tap(1715., 403.);
    assert!(r.state().body.vz > 1.);
    r.touch(3, Down, 1689., 681.);
    let mut slide = false;
    for _ in 0..72 {
        if r.run(1).body.mode() == "SLIDE" {
            slide = true;
            break;
        }
    }
    assert!(slide);
    r.touch(3, Up, 1689., 681.);
    r.tap(1720., 543.);
    assert!(r.state().body.dodging());
    r.touch(1, Up, 0., 0.);
}

fn jump_toward_the_exchange() -> Run {
    let mut r = Run::new();
    r.touch(1, Down, 240., 540.);
    r.touch(1, Move, 240., 426.);
    r.run(54);
    r.touch(1, Up, 240., 426.);
    // Turn toward the six-metre roof with a single swipe on the free half.
    let [x, y, z] = r.state().eye();
    let yaw = (20. - x).atan2(8.5 - y);
    let pitch = (8. - z).atan2((20. - x).hypot(8.5 - y));
    r.touch(2, Down, 940., 510.);
    for i in 1..=13 {
        let k = i as f32 / (13. * 0.0036);
        r.touch(2, Move, 940. + k * yaw, 510. - k * pitch);
        r.run(1);
    }
    r.touch(2, Up, 0., 0.);
    r.touch(1, Down, 240., 540.);
    r.touch(1, Move, 240., 426.);
    r.run(15);
    r.touch(2, Down, 1715., 403.);
    r
}

#[test]
fn retapping_jump_between_ticks_kicks_off_the_wall_only_after_the_last_finger_lifts() {
    let mut r = jump_toward_the_exchange();
    for _ in 0..60 {
        if r.run(1).body.mode() == "WALL CLIMB" {
            break;
        }
    }
    assert_eq!(r.state().body.mode(), "WALL CLIMB");
    r.touch(3, Down, 1715., 403.);
    r.touch(2, Up, 1715., 403.);
    assert_eq!(r.run(1).body.mode(), "WALL CLIMB");
    r.touch(2, Down, 1715., 403.);
    r.touch(2, Cancel, 1715., 403.);
    assert_eq!(r.run(1).body.mode(), "WALL CLIMB");
    r.touch(3, Up, 1715., 403.);
    r.touch(3, Down, 1715., 403.);
    let kick = r.run(1).body;
    assert_ne!(kick.mode(), "WALL CLIMB");
    assert!(kick.vz > 8. && kick.speed() > 7.);
}

#[test]
fn a_held_jump_pulls_over_the_exchange_and_leaves_a_thumb_free_to_slide() {
    let mut r = jump_toward_the_exchange();
    let mut climbing = 0;
    for _ in 0..60 {
        match r.run(1).body.mode() {
            "WALL CLIMB" => climbing += 1,
            "MANTLE" => break,
            _ => {}
        }
    }
    assert!((1..=36).contains(&climbing));
    assert_eq!(r.state().body.mode(), "MANTLE");
    r.touch(2, Up, 1715., 403.);
    r.touch(2, Down, 1689., 681.);
    for _ in 0..25 {
        let s = r.run(1);
        if s.body.grounded {
            assert_eq!(s.body.mode(), "SLIDE");
            assert!(s.drive.active > 0 && (s.body.z - 6.).abs() < 0.01);
            return;
        }
    }
    panic!("missed the roof");
}

#[test]
fn dragging_the_hook_from_open_sky_to_a_near_miss_requires_a_fresh_press() {
    let mut r = Run::new();
    let [x, y, z] = r.state().eye();
    let yaw = (4.5 - x).atan2(5.76 - y);
    let pitch = |height: f32| (height - z).atan2((4.5 - x).hypot(5.76 - y));
    let u = 920. + yaw / 0.0036;
    let v = 550. - pitch(21.) / 0.0036;
    r.touch(1, Down, 920., 550.);
    r.touch(1, Move, u, v);
    r.run(1);
    r.touch(1, Up, u, v);
    assert!(!r.state().grapple());
    r.touch(2, Down, 1566., 326.);
    assert!(r.run(10).body.tether.is_none());
    r.touch(2, Move, 1566., 326. + (pitch(21.) - pitch(6.77)) / 0.0036);
    assert!(r.run(32).body.tether.is_none());
    r.touch(2, Up, 0., 0.);
    let aim = r.run(12);
    assert!(game::world::anchor(x, y, z, aim.direction()).is_none());
    assert!(aim.grapple());
    r.touch(2, Down, 1566., 326.);
    let swing = r.run(12);
    let p = swing.body.tether.expect("assist at the lip");
    assert!((p[0] - 4.5).abs() < 0.1 && (p[2] - 6.).abs() < 0.3);
    assert_eq!(swing.direction(), aim.direction());
    r.touch(2, Cancel, 0., 0.);
    assert!(r.run(1).body.tether.is_none());
}

#[test]
fn the_hook_button_aims_and_grips_a_real_cliff() {
    let mut r = Run::new();
    let yaw = (-13f32).atan2(30.);
    let pitch = (14. - r.state().body.eye()).atan2(13f32.hypot(30.));
    r.touch(9, Down, 1566., 326.);
    r.touch(9, Move, 1566. + yaw / 0.0036, 326. - pitch / 0.0036);
    let aimed = r.run(1);
    let anchor = aimed.body.tether.expect("cliff grip");
    for (got, expected) in anchor.into_iter().zip([-13., 30., 14.]) {
        assert!((got - expected).abs() < 0.35);
    }
    r.touch(9, Up, 1566., 326.);
    r.run(30);
    assert!(r.state().body.tether.is_none());
}

#[test]
fn empty_gesture_slots_open_the_right_store_and_switch_to_the_purchased_action() {
    for (x, y, tab) in [(1429., 673., 2), (1372., 819., 1)] {
        let mut r = Run::new();
        r.tap(x, y);
        let store = r.run(1);
        assert!(store.choosing);
        assert_eq!(store.shop.tab, tab);
        r.tap(422., 355.);
        r.tap(1394., 81.);
        assert!(!r.state().choosing);
        r.tap(x, y);
        let s = r.run(1);
        assert!(!s.choosing);
        if tab == 2 {
            assert!(s.deploy > 0 || s.cast.age > 0);
        } else {
            assert_eq!(s.weapon, 0);
        }
    }
}

#[test]
fn held_menus_keep_their_image_without_stopping_audio_or_hiding_new_input() {
    use crate::play::Play;
    let mut play = Play::new(0, [1800, 900], Default::default()).unwrap();
    let tap = |play: &mut Play, x, y| {
        play.touch(3, Down, [x, y]);
        play.touch(3, Up, [x, y]);
        assert_eq!(play.tick().unwrap().len(), 1600);
    };
    tap(&mut play, 900., 640.);
    assert!(play.still().is_none());
    tap(&mut play, 1510., 69.);
    let pause = play.still().unwrap();
    for _ in 0..5 {
        assert_eq!(play.tick().unwrap().len(), 1600);
        assert_eq!(play.still(), Some(pause));
    }
    tap(&mut play, 900., 680.);
    let settings = play.still().unwrap();
    assert_ne!(settings, pause);
    tap(&mut play, 1279., 195.);
    assert_ne!(play.still(), Some(settings));
    tap(&mut play, 1204., 792.);
    assert!(play.still().is_none());
    tap(&mut play, 1680., 75.);
    let map = play.still().unwrap();
    assert_ne!(map, pause);
    play.tick().unwrap();
    assert_eq!(play.still(), Some(map));
    tap(&mut play, 700., 400.);
    for _ in 0..1500 {
        if play.state().health == 0 {
            break;
        }
        play.tick().unwrap();
    }
    let hit = play.still().unwrap();
    play.tick().unwrap();
    assert_ne!(play.still(), Some(hit));
    for _ in 0..180 {
        play.tick().unwrap();
    }
    let end = play.still().unwrap();
    play.tick().unwrap();
    assert_eq!(play.still(), Some(end));
    tap(&mut play, 900., 650.);
    assert!(play.still().is_none());
}

#[test]
fn punch_button_taps_cancel_and_drags_aim_without_changing_sprint_or_fire() {
    let mut r = Run::new();
    r.touch(4, Down, 1421., 461.);
    r.touch(4, Cancel, 1421., 461.);
    assert_eq!(r.run(1).punch, 0);
    r.touch(2, Down, 195., 545.);
    r.touch(2, Move, 195., 390.);
    r.touch(4, Down, 1421., 461.);
    r.touch(4, Move, 1490., 468.);
    let jab = r.run(9);
    assert_eq!((jab.punch, jab.ammo, jab.shots), (9, 24, 0));
    assert!(jab.yaw > 0. && jab.pitch < 0.);
    r.touch(4, Up, 1490., 468.);
    let run = r.run(24);
    assert!(run.body.speed() > 12. && run.punch == 0);
    r.tap(1421., 461.);
    assert_eq!(r.state().punch, 1);
}

#[test]
fn master_volume_scales_stereo_including_ambience_music_and_transients() {
    use crate::play::Play;
    use game::preferences::Preferences;
    let mix = |master, muted, music| {
        let mut game = Play::new(
            0,
            [1800, 900],
            Preferences {
                master,
                muted,
                music,
                ..Default::default()
            },
        )
        .unwrap();
        let mut samples = Vec::new();
        for tick in 0..90 {
            let mut tap = |x, y| {
                game.touch(1, Down, [x, y]);
                game.touch(1, Up, [x, y]);
            };
            match tick {
                0 => tap(900., 640.),
                7 => tap(1572., 525.),
                22 => tap(1700., 820.),
                32 => tap(1421., 461.),
                _ => {}
            }
            samples.extend_from_slice(game.tick().unwrap());
        }
        assert_eq!(game.state().shots, 1);
        samples
    };
    let full = mix(100, 0, 80);
    let half = mix(50, 0, 80);
    let effects = mix(100, 0, 0);
    assert_ne!(full, effects);
    for (lo, hi) in half.iter().zip(&full) {
        assert!((lo - 0.5 * hi).abs() < 0.0001);
    }
    assert!(effects.iter().any(|s| s.abs() > 0.1));
    for silent in [mix(0, 0, 80), mix(65, 1, 80)] {
        assert!(silent.iter().all(|&s| s == 0.));
    }
}

#[test]
fn changing_volume_during_a_pause_scales_an_existing_sound_once() {
    use crate::play::Play;
    let mut reference = Play::new(0, [1800, 900], Default::default()).unwrap();
    let mut adjusted = Play::new(0, [1800, 900], Default::default()).unwrap();
    let tap = |game: &mut Play, at| {
        game.touch(1, Down, at);
        game.touch(1, Up, at);
    };
    for tick in 0..26 {
        for game in [&mut reference, &mut adjusted] {
            match tick {
                0 => tap(game, [900., 640.]),
                4 => tap(game, [1572., 525.]),
                6 => tap(game, [1500., 58.]),
                7 => tap(game, [900., 645.]),
                15 => tap(game, [1210., 795.]),
                _ => {}
            }
        }
        match tick {
            8 | 9 => tap(&mut adjusted, [580., 561.]),
            10 => tap(&mut adjusted, [1220., 626.]),
            13 => tap(&mut adjusted, [580., 626.]),
            _ => {}
        }
        let level = match tick {
            0..=7 => 1.,
            8 => 0.95,
            10..=12 => 0.,
            _ => 0.90,
        };
        let full = reference.tick().unwrap();
        let samples = adjusted.tick().unwrap();
        assert_eq!(samples.len(), full.len());
        assert!(full.iter().any(|s| s.abs() > 0.001), "no audio at {tick}");
        assert!(
            samples
                .iter()
                .zip(full)
                .all(|(a, b)| (*a - level * *b).abs() < 1e-6),
            "wrong level at {tick}"
        );
    }
    assert_eq!(adjusted.state().prefs.master, 90);
    assert_eq!(adjusted.state().shots, 1);
}

#[test]
fn moving_the_other_thumb_during_a_store_shortcut_cannot_redirect_the_purchase() {
    for (x, y, tab) in [(1429., 673., 2), (1372., 819., 1)] {
        for phase in [Move, Up, Cancel] {
            let mut r = Run::new();
            r.touch(1, Down, 220., 520.);
            r.tap(x, y);
            r.touch(1, phase, 220., 365.);
            r.tap(900., 297.);
            let s = r.state();
            assert!(s.choosing);
            assert_eq!((s.shop.tab, s.credits), (tab, 100));
            r.tap(422., 355.);
            assert!(r.state().credits < 100);
        }
    }
}

#[test]
fn a_confirmed_store_shortcut_survives_resize_and_suspend_until_back() {
    for (x, y, tab) in [(1429., 673., 2), (1372., 819., 1)] {
        let mut r = Run::new();
        r.tap(x, y);
        r.pad.resize(1600., 900., [0.; 4]);
        assert_eq!(r.run(1).shop.tab, tab);

        let mut r = Run::new();
        r.tap(x, y);
        r.pad.suspend(&r.state());
        assert_eq!(r.run(1).shop.tab, tab);

        let mut r = Run::new();
        r.tap(x, y);
        r.pad.back(&r.state());
        assert!(!r.run(1).choosing);
    }
}

#[test]
fn settings_taps_between_frames_apply_in_order_before_leaving() {
    let mut r = Run::new();
    r.tap(1500., 58.);
    r.tap(900., 645.);
    let quick = |r: &mut Run, x, y| {
        r.touch(2, Down, x, y);
        r.touch(2, Up, x, y);
    };
    quick(&mut r, 1220., 171.);
    quick(&mut r, 1220., 171.);
    assert_eq!(r.run(1).prefs.fov, 82);
    quick(&mut r, 580., 561.);
    quick(&mut r, 900., 795.);
    quick(&mut r, 1220., 171.);
    r.pad.back(&r.state());
    let s = r.run(1);
    assert!(!s.options.open);
    assert_eq!((s.prefs.master, s.prefs.fov), (100, 80));
    r.tap(900., 645.);
    quick(&mut r, 1220., 626.);
    r.pad.suspend(&r.state());
    assert_eq!(r.run(1).prefs.muted, 1);
    quick(&mut r, 580., 561.);
    r.tap(1210., 795.);
    assert!(!r.state().paused);
    assert_eq!(r.state().prefs.master, 95);
}

#[test]
fn new_run_requires_a_fresh_tap_on_the_visible_prompt() {
    let mut r = Run::new();
    while r.sim.tick().0 < 3600 && r.state().health > 0 {
        r.run(1);
    }
    assert_eq!(r.state().health, 0);
    r.run(52);
    r.tap(900., 660.);
    assert_eq!(r.state().health, 0);
    r.touch(2, Down, 900., 660.);
    r.run(48);
    r.touch(2, Up, 900., 660.);
    r.run(1);
    for y in [550., 800.] {
        r.tap(900., y);
        assert_eq!(r.state().health, 0);
    }
    r.tap(900., 660.);
    assert_eq!(r.state().health, 100);
}

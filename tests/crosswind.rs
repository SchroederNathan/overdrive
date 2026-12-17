//! Crosswind's playable solids and anchor lines are the same everywhere.
use exact_game_core::math::Vec3;
use rogue_shooter_exact::crosswind::map::{self, clear};

#[test]
fn short_sight_queries_agree_with_nearest_surface_at_the_edges_of_cover() {
    let mut points = map::anchors().to_vec();
    for b in map::blocks() {
        let c = (b.lo + b.hi) * 0.5;
        points.extend([b.lo, b.hi, c, Vec3::new(c.x, c.y, b.top(c.y))]);
    }
    points.extend([Vec3::ZERO, -Vec3::Z, Vec3::Z]);
    let mut blocked = 0;
    let mut close = 0;
    for &a in &points {
        for &b in &points {
            let t = map::trace(a, b - a, 1.);
            assert_eq!(clear(a, b), t >= 0.9999, "{a:?} to {b:?}, fraction {t}");
            blocked += usize::from(t < 0.9999);
            close += usize::from(t < 1. && t >= 0.9999);
        }
    }
    // Refuse an empty plan and a strict endpoint test that hides a contact.
    assert!(
        blocked > 1000 && close > 0,
        "{blocked} blocked, {close} at endpoints"
    );
}

#[test]
fn routes_and_cover() {
    let eye = |x, y| Vec3::new(x, y, 1.6);
    for sign in [-1., 1.] {
        for (x, y) in [(0., 3.), (-18., 7.), (18., 7.)] {
            assert!(
                clear(eye(x, sign * y), eye(x, -sign * y)),
                "closed lane {x}"
            );
        }
        for y in [13., 24.] {
            assert!(
                clear(eye(-19., sign * y), eye(19., sign * y)),
                "closed connector {y}"
            );
        }
        assert!(
            !clear(eye(0., sign * 36.), eye(0., -sign * 36.)),
            "seeded spawn lane"
        );
    }
    assert!(clear(Vec3::new(-6., 0., 6.), Vec3::new(6., 0., 6.)));
    assert!(!clear(eye(0., 0.), Vec3::new(0., 0., 6.)));
    assert!(!clear(eye(8., -6.), eye(8., 6.)), "tower must occlude");
}

#[test]
fn usable_visible_grips_on_both_approaches() {
    for side in [-1., 1.] {
        for x in [-18., 0., 18.] {
            let eye = Vec3::new(x, side * 25., 1.6);
            let mut found = 0;
            for &pin in map::anchors() {
                let ray = pin - eye;
                if ray.length() < 31.
                    && ray.dot(Vec3::Y) * side < 0.
                    && map::hook(eye, ray.normalize_or_zero()) == Some(pin)
                {
                    found += 1;
                }
            }
            assert!(found >= 2, "only {found} grapple choices at {eye:?}");
            assert_eq!(map::hook(Vec3::new(-1., 0., 15.), Vec3::Z), None);
        }
    }
    let eye = Vec3::new(8., -5., 1.6);
    let hidden = Vec3::new(8., 4., 6.);
    assert!(!clear(eye, hidden));
    assert_ne!(
        map::hook(eye, (hidden - eye).normalize_or_zero()),
        Some(hidden)
    );
}

use exact_game_net::Controls;
use rogue_shooter_exact::{coop::button, crosswind::Pawn};

fn advance_at(x: f32, y: f32) -> Pawn {
    Pawn {
        pos: Vec3::new(x, y, 0.),
        grounded: true,
        ..Default::default()
    }
}

#[test]
fn crossing_is_both_a_tunnel_and_a_rooftop() {
    for (x, height) in [(0., 0.), (5., 4.7), (-5., 4.7)] {
        let mut p = advance_at(x, -14.);
        let mut full = false;
        for _ in 0..145 {
            p.travel(Controls {
                movement: [0, 127],
                ..Controls::default()
            });
            if p.pos.y.abs() < 1. {
                assert!((p.pos.z - height).abs() < 0.05, "{x} {:?}", p.pos);
                full = true;
            }
        }
        assert!(full && p.pos.y > 5.);
    }
}

#[test]
fn hook_carries_momentum_and_releases_in_air() {
    let mut p = advance_at(0., -23.);
    p.pitch = 0.55;
    let hook = button("grapple");
    for i in 0..22 {
        p.travel(Controls {
            held: hook,
            pressed: if i == 0 { hook } else { 0 },
            ..Controls::default()
        });
        assert!(p.hook.is_some());
    }
    let speed = p.vel.length();
    assert!(speed > 15. && p.pos.z > 1.5);
    p.travel(Controls::default());
    assert_eq!(p.hook, None);
    assert!(p.vel.length() > speed * 0.91);
    for _ in 0..200 {
        p.travel(Controls::default());
    }
    assert!(p.grounded);
}

#[test]
fn pads_launch_once_and_walls_stop_a_dash() {
    let mut p = advance_at(-18., -22.);
    p.travel(Controls::default());
    assert!(p.vel.z > 13.);
    for _ in 0..12 {
        p.travel(Controls::default());
    }
    assert!(p.vel.z < 13. && p.pos.z > 2.);
    let mut p = advance_at(8., -4.);
    p.vel = Vec3::Y * 38.;
    for _ in 0..10 {
        p.travel(Controls {
            movement: [0, 127],
            ..Controls::default()
        });
    }
    assert!(p.pos.y <= -2.65 && p.vel.y < 0.001);
    let mut p = advance_at(0., -17.);
    p.travel(Controls {
        movement: [0, 127],
        ..Controls::default()
    });
    assert!(p.vel.y > 16.);
}

use rogue_shooter_exact::crosswind::{
    Difficulty, Match, Mode, Pilot, COUNTDOWN, LIMIT, MAX, RESPAWN,
};
fn firing() -> Controls {
    Controls {
        held: button("fire"),
        ..Controls::default()
    }
}

fn duel(mode: Mode) -> Match {
    let mut m = Match::new(mode, 4).unwrap();
    m.tick = COUNTDOWN;
    for (p, (x, y)) in m
        .players
        .iter_mut()
        .zip([(0., -12.), (1., 12.), (0., -6.), (18., 9.)])
    {
        p.pawn = advance_at(x, y);
        p.shield = 0;
    }
    m
}

#[test]
fn full_health_duels_leave_time_to_react_in_both_modes() {
    for mode in [Mode::Teams, Mode::FreeForAll] {
        for (alt, hits, ticks, left) in [(false, 12, 77, 1), (true, 6, 95, 10)] {
            let mut m = duel(mode);
            m.players[0].alt = alt;
            m.players[1].pawn = advance_at(0., -8.);
            let mut inputs = [Controls::default(); MAX];
            inputs[0] = firing();
            // Count from the first hit at t = 0.
            for t in 0..ticks {
                m.step(inputs);
                assert!(m.players[1].active(), "{mode:?} alt={alt} ended at {t}");
            }
            assert_eq!(m.players[1].hp, left);
            m.step(inputs);
            assert_eq!(m.players[0].shots, hits);
            assert_eq!(m.players[1].respawn, RESPAWN);
            assert_eq!(m.feed[0].tick, COUNTDOWN + 1 + ticks);
        }
    }
}

#[test]
fn match_admission_and_countdown() {
    for n in 0..=10 {
        for mode in [Mode::Teams, Mode::FreeForAll] {
            let allowed = (2..=MAX).contains(&n) && (mode == Mode::FreeForAll || n % 2 == 0);
            let Some(mut m) = Match::new(mode, n) else {
                assert!(!allowed);
                continue;
            };
            assert!(allowed);
            for (i, p) in m.roster().iter().enumerate() {
                assert!(m.roster()[..i]
                    .iter()
                    .all(|other| (other.pawn.pos - p.pawn.pos).length() > 2.));
                assert!(!map::blocks()
                    .iter()
                    .any(|b| b.overlaps(p.pawn.pos, map::RADIUS)));
            }
            let before = m.players;
            for _ in 0..COUNTDOWN {
                m.step(
                    [Controls {
                        movement: [0, 127],
                        ..firing()
                    }; MAX],
                );
            }
            assert_eq!(m.players, before, "no head start or shot during countdown");
        }
    }
}

#[test]
fn same_lane_target_is_a_rival_only_in_free_for_all() {
    for mode in [Mode::Teams, Mode::FreeForAll] {
        let mut m = duel(mode);
        let mut inputs = [Controls::default(); MAX];
        inputs[0] = firing();
        for _ in 0..78 {
            m.step(inputs);
        }
        if mode == Mode::Teams {
            assert_eq!(m.players[2].hp, 100);
            assert_eq!(m.players[0].kills, 0);
            continue;
        }
        assert_eq!(m.players[0].kills, 1);
        assert_eq!(m.players[2].deaths, 1);
        assert!(m.players[2].respawn > 0);
        assert_eq!(m.feed[0].killer, 0);
        for _ in 0..RESPAWN {
            m.step(Default::default());
        }
        assert_eq!(m.players[2].hp, 100);
        assert!(m.players[2].shield > 0);
        assert_ne!(m.players[2].pawn.pos, advance_at(0., -6.).pos);
    }
}

#[test]
fn occlusion_trade_overtime_and_final_score() {
    let mut m = duel(Mode::Teams);
    m.players[0].pawn = advance_at(8., -4.);
    m.players[1].pawn = advance_at(8., 4.);
    for _ in 0..60 {
        m.step([firing(); MAX]);
    }
    assert_eq!(m.players[1].hp, 100);
    let mut m = duel(Mode::FreeForAll);
    m.players[2].pawn.yaw = std::f32::consts::PI;
    for i in [0, 2] {
        m.players[i].hp = 1;
    }
    m.tick = LIMIT - 1;
    let mut c = [Controls::default(); MAX];
    c[0] = firing();
    c[2] = firing();
    m.step(c);
    assert_eq!([m.players[0].kills, m.players[2].kills], [1, 1]);
    assert!(m.overtime() && m.winner.is_none());
    m.players[0].pawn = advance_at(0., -12.);
    m.players[0].respawn = 0;
    m.players[0].hp = 100;
    m.players[1].pawn = advance_at(0., -6.);
    m.players[1].hp = 1;
    for _ in 0..30 {
        m.step(c);
    }
    assert_eq!(m.winner, Some(0));
    let final_score = m;
    for _ in 0..60 {
        m.step(c);
    }
    assert_eq!(m, final_score);
}

#[test]
fn scores_belong_to_the_team_and_heals_use_one_clock() {
    let mut m = duel(Mode::Teams);
    m.players[2].kills = Mode::Teams.goal() - 1;
    m.players[0].hp = 25;
    m.players[0].pawn = advance_at(-23., -12.);
    m.step(Default::default());
    assert_eq!(m.players[0].hp, 60);
    m.step(Default::default());
    assert_eq!(m.players[0].hp, 60);
    m.players[0].pawn = advance_at(0., -12.);
    m.players[1].pawn = advance_at(0., -8.);
    m.players[1].hp = 1;
    m.step([firing(); MAX]);
    assert_eq!(m.winner, Some(0));
    assert_eq!(m.score(0), Mode::Teams.goal());
    assert_eq!(m.score(2), m.score(0));
}

#[test]
fn pilots_need_continuous_sight_before_firing() {
    for mode in [Mode::Teams, Mode::FreeForAll] {
        let mut m = duel(mode);
        m.tick = 240; // An open firing window for the pilot in slot zero.
        m.away = (1 << 2) | (1 << 3);
        m.players[1].pawn = advance_at(0., -6.);
        let mut pilot = Pilot::default();
        let sample = |pilot: &mut Pilot, m: &mut Match| {
            let c = pilot.input(m, 0);
            m.tick += 1;
            c.held & button("fire") != 0
        };
        let reacquire = |pilot: &mut Pilot, m: &mut Match, reason: &str| {
            // Test reaction time independently of the optional rest between bursts.
            m.tick = m.tick.next_multiple_of(120);
            for t in 0..21 {
                if t == 5 {
                    *pilot = data::decode(&data::encode(pilot)).unwrap();
                }
                assert!(!sample(pilot, m), "{mode:?} {reason} fired on tick {t}");
            }
            assert!(sample(pilot, m), "{mode:?} {reason} never fired");
        };
        reacquire(&mut pilot, &mut m, "first sight");

        m.players[0].pawn = advance_at(8., -6.);
        m.players[1].pawn = advance_at(8., 6.);
        assert!(!sample(&mut pilot, &mut m));
        m.players[0].pawn = advance_at(0., -12.);
        m.players[1].pawn = advance_at(0., -6.);
        reacquire(&mut pilot, &mut m, "after cover");

        m.away = 1 << 2;
        m.players[3].pawn = advance_at(0., -7.);
        reacquire(&mut pilot, &mut m, "new rival");

        m.players[0].hp = 0;
        assert!(!sample(&mut pilot, &mut m));
        m.players[0].hp = 100;
        reacquire(&mut pilot, &mut m, "after respawn");
    }
}

#[test]
fn bot_pressure_across_distances_and_burst_phases() {
    let measure = |strafe: bool, difficulty| {
        let mut lost = 0;
        let mut tagged = 0;
        for phase in 0..120 {
            for distance in [6., 10., 14.] {
                let mut m = Match::new(Mode::Teams, 2).unwrap();
                m.tick = COUNTDOWN + 60 + phase;
                m.players[0].pawn = advance_at(0., -12.);
                m.players[1].pawn = advance_at(0., -12. + distance);
                let mut bot = Pilot::default();
                for t in 0..120 {
                    let mut controls = [Controls::default(); MAX];
                    controls[0] = bot.input_at(&m, 0, difficulty);
                    if strafe {
                        controls[1].movement[0] = if t % 60 < 30 { 127 } else { -127 };
                    }
                    m.step(controls);
                    if t == 59 {
                        lost += 100 - u32::from(m.players[1].hp);
                    }
                }
                tagged += u32::from(!m.players[1].active());
            }
        }
        let mean = lost as f32 / 360.;
        println!("{difficulty:?}, strafe {strafe}, mean one-second damage {mean:.2}, two-second tags {tagged}/360");
        (mean, tagged)
    };
    for strafe in [false, true] {
        let (relaxed, easy_tags) = measure(strafe, Difficulty::Relaxed);
        let (mean, tagged) = measure(strafe, Difficulty::Standard);
        let (veteran, hard_tags) = measure(strafe, Difficulty::Veteran);
        // Challenge remains, with time to break line of sight. The previous
        // pilots took 61.9 HP standing or 53 HP strafing in one second.
        assert!((8.0..35.).contains(&mean) && tagged < 45);
        assert!(relaxed > 0. && relaxed < mean && mean < veteran);
        assert!(easy_tags <= tagged && tagged <= hard_tags);
    }
}

#[test]
fn seven_bots_at_each_difficulty_finish_both_modes_with_the_same_player_policy() {
    for mode in [Mode::Teams, Mode::FreeForAll] {
        for difficulty in [
            Difficulty::Relaxed,
            Difficulty::Standard,
            Difficulty::Veteran,
        ] {
            let mut m = Match::new(mode, MAX).unwrap();
            let mut pilots = [Pilot::default(); MAX];
            while m.winner.is_none() && m.tick < LIMIT {
                let controls = std::array::from_fn(|i| {
                    if i == 0 {
                        pilots[i].input(&m, i)
                    } else {
                        pilots[i].input_at(&m, i, difficulty)
                    }
                });
                m.step(controls);
            }
            let player = m.players[0];
            println!(
                "{mode:?} {difficulty:?} tick {}, player tags {}, deaths {}",
                m.tick, player.kills, player.deaths
            );
            assert!(m.winner.is_some(), "{mode:?} {difficulty:?} did not finish");
            assert!(player.kills > 0 && player.deaths > 0);
        }
    }
}

#[test]
fn practice_completes_real_matches_with_canonical_controls() {
    use exact_game_core::data::{decode, encode};
    for mode in [Mode::Teams, Mode::FreeForAll] {
        let mut m = Match::new(mode, 8).unwrap();
        let mut pilots = [Pilot::default(); MAX];
        let mut lanes = 0;
        let mut hooks = 0;
        while m.winner.is_none() && m.tick < LIMIT {
            let c = std::array::from_fn(|i| pilots[i].input(&m, i));
            assert!(c.iter().all(|s| !s.movement.contains(&i8::MIN)));
            if m.tick % 997 == 0 {
                let mut fork: Match = decode(&encode(&m)).unwrap();
                fork.step(c);
                m.step(c);
                assert_eq!(m, fork);
            } else {
                m.step(c);
            }
            for p in m.roster() {
                let v = p.pawn.pos;
                hooks += usize::from(p.pawn.hook.is_some());
                if v.y.abs() < 5. {
                    lanes |= if v.x < -11. {
                        1
                    } else if v.x > 11. {
                        4
                    } else {
                        2
                    };
                }
                assert!(v.x.abs() <= 26. && v.y.abs() <= 39. && v.z >= 0.);
                for b in map::blocks() {
                    if b.overlaps(v, map::RADIUS - 0.001) {
                        assert!(
                            v.z + map::HEIGHT <= b.lo.z + 0.001 || v.z + 0.001 >= b.top(v.y),
                            "embedded at {v:?} {b:?}"
                        );
                    }
                }
            }
        }
        let kills = m.players.map(|p| p.kills);
        println!(
            "{mode:?} at tick {} {kills:?}, {hooks} tether ticks, lanes {lanes}",
            m.tick
        );
        assert_eq!(lanes, 7);
        assert!(hooks > 20);
        assert!(m.winner.is_some() && kills.iter().sum::<u16>() >= mode.goal());
        let recording = match mode {
            Mode::Teams => include_str!("../video/crosswind/teams.script"),
            Mode::FreeForAll => include_str!("../video/crosswind/free.script"),
        };
        let retry = recording
            .lines()
            .find_map(|line| line.strip_suffix(" key Enter down"))
            .unwrap()
            .parse::<u32>()
            .unwrap();
        assert_eq!(
            retry,
            m.tick + 180,
            "fix: record three seconds of results before the {mode:?} rematch"
        );
    }
}

use exact_game_core::{data, Delivery, InputEvent, InputKind, Outbound, Player, Policy, Sim};
use exact_game_net::Sample;
use rogue_shooter_exact::{
    crosswind::session::{self, Session},
    Args, State, TheGame, IDENTITY, SEED,
};

#[test]
fn practice_difficulty_is_local_and_survives_settings_save_and_rematch() {
    for (level, skill, ticks) in [
        (0, Difficulty::Relaxed, 30),
        (1, Difficulty::Standard, 21),
        (2, Difficulty::Veteran, 9),
    ] {
        let mut m = duel(Mode::Teams);
        m.tick = 240;
        m.players[1].pawn = advance_at(0., -7.);
        let mut pilot = Pilot::default();
        for t in 0..=ticks {
            let trigger = pilot.input_at(&m, 0, skill).held & button("fire") != 0;
            assert_eq!(trigger, t == ticks, "{skill:?} on tick {t}");
            m.tick += 1;
        }
        let mut sim = Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap();
        sim.send("arena", vec![1u8, level]).unwrap();
        sim.step(1);
        let peek = |sim: &Sim| *sim.world().query::<&Session>().iter().next().unwrap().1;
        assert_eq!(peek(&sim).difficulty, skill);
        let mut restored = Sim::load::<TheGame>(&sim.save()).unwrap();
        for packet in [vec![0u8, 2], vec![1, 3], vec![1, 0, 2]] {
            restored.send("arena", packet).unwrap();
            restored.step(1);
            assert_eq!(peek(&restored).difficulty, skill);
        }
        restored.send("arena", vec![1u8, 0]).unwrap();
        restored.step(1);
        assert_eq!(peek(&restored).difficulty, Difficulty::Relaxed);
        assert_eq!(peek(&restored).live.tick, 5);
        restored.edit(|w| {
            let id = w.query::<&Session>().iter().next().unwrap().0;
            w.require_mut::<Session>(id).live.winner = Some(0);
        });
        restored
            .input(InputEvent {
                at: restored.tick(),
                player: Player(0),
                kind: InputKind::Pressed("retry".into()),
            })
            .unwrap();
        restored.step(1);
        assert_eq!(peek(&restored).live.tick, 1);
        assert_eq!(peek(&restored).difficulty, Difficulty::Relaxed);
        // A real host join keeps every practice option out of the human match.
        let mut net = Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap();
        net.send("arena", session::join(1, 0, &m)).unwrap();
        net.step(1);
        net.send("arena", vec![0u8, level]).unwrap();
        net.step(1);
        let current = peek(&net);
        assert!(!current.local());
        assert_eq!(current.difficulty, Difficulty::Standard);
    }
}

#[test]
fn practice_runs_in_exact_and_preserves_its_camera_across_a_save() {
    let mut sim = Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap();
    sim.send("arena", vec![0_u8]).unwrap();
    sim.step(510);
    let mut next = Sim::load::<TheGame>(&sim.save()).unwrap();
    sim.step(175);
    next.step(175);
    assert_eq!(sim.hash(), next.hash());
    let snapshot = sim.world();
    let session = *snapshot.query::<&Session>().iter().next().unwrap().1;
    assert_eq!(session.live.tick, 685);
    assert_eq!(session.live.count, 8);
    assert_eq!(
        snapshot.resource::<State>().body.x,
        session.live.players[0].pawn.pos.x
    );
}

#[test]
fn delayed_host_acknowledgments_correct_only_the_pending_suffix() {
    let mut sim = Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap();
    let mut delivery = Delivery::new(sim.lifetime());
    let mut host = Match::new(Mode::Teams, 8).unwrap();
    host.tick = COUNTDOWN + 10;
    let mut pending = Vec::new();
    let mut ack = [0; MAX];
    let slot = 7;
    sim.send("arena", session::join(2, slot, &host)).unwrap();
    sim.input(InputEvent {
        at: sim.tick(),
        player: Player(0),
        kind: InputKind::Axis("move".into(), [0., 1.]),
    })
    .unwrap();
    let mut receipt = 0_u64;
    for step in 0..72 {
        if step == 16 {
            let mut bad = host;
            bad.count = 9;
            sim.send("arena", session::update(2, ack, &bad, 999))
                .unwrap();
        }
        if step > 0 && step % 5 == 0 {
            receipt += 170;
            sim.send("arena", session::update(2, ack, &host, receipt))
                .unwrap();
            sim.send("arena", session::update(1, [u32::MAX; MAX], &host, 444))
                .unwrap();
        }
        sim.step(1);
        let msg = sim
            .deliver(&mut delivery, Policy::Live)
            .unwrap()
            .into_iter()
            .find_map(|o| match o {
                Outbound::Message(m) if m.topic == "command" => Some(m.value::<Vec<u8>>().unwrap()),
                _ => None,
            })
            .unwrap();
        assert_eq!(msg.len(), 31);
        assert_eq!(&msg[23..], &receipt.to_le_bytes());
        let sample: Sample = data::decode(&msg[5..23]).unwrap();
        pending.push(sample.controls);
        let mut expected = host.players[slot];
        for &input in &pending {
            expected.advance(input);
        }
        assert_eq!(
            sim.world()
                .query::<&Session>()
                .iter()
                .next()
                .unwrap()
                .1
                .live
                .players[slot],
            expected
        );
        if pending.len() > 3 {
            let mut inputs = [Controls::default(); MAX];
            inputs[slot] = pending.remove(0);
            host.step(inputs);
            ack[slot] += 1;
        }
    }
}

#[test]
fn results_stop_commands_even_with_a_full_queue_and_a_rematch_starts_fresh() {
    let mut sim = Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap();
    let mut delivery = Delivery::new(sim.lifetime());
    let mut m = Match::new(Mode::FreeForAll, 5).unwrap();
    let mut frame = |bytes: Option<Vec<u8>>| {
        if let Some(packet) = bytes {
            sim.send("arena", packet).unwrap();
        }
        sim.step(1);
        let update = sim
            .deliver(&mut delivery, Policy::Live)
            .unwrap()
            .into_iter()
            .find_map(|o| match o {
                Outbound::Message(m) if m.topic == "command" => Some(m.value::<Vec<u8>>().unwrap()),
                _ => None,
            });
        let session = *sim.world().query::<&Session>().iter().next().unwrap().1;
        (update, session.live)
    };
    assert!(frame(Some(session::join(41, 3, &m))).0.is_some());
    for _ in 1..exact_game_net::WINDOW {
        assert!(frame(None).0.is_some());
    }
    assert!(frame(None).0.is_none());
    m.winner = Some(1);
    m.tick = 4600;
    m.players[1].kills = 20;
    let (cmd, result) = frame(Some(session::update(41, [20; MAX], &m, 210)));
    assert!(cmd.is_none(), "a finished client is still sending samples");
    assert_eq!(result, m);
    let mut stale = m;
    stale.winner = None;
    stale.tick += 2;
    assert_eq!(
        frame(Some(session::update(41, [21; MAX], &stale, 211))).1,
        m
    );
    let next = Match::new(Mode::FreeForAll, 5).unwrap();
    let (cmd, result) = frame(Some(session::join(42, 3, &next)));
    let msg = cmd.unwrap();
    assert_eq!(result.tick, 1);
    assert_eq!(u32::from_le_bytes(msg[1..5].try_into().unwrap()), 42);
    assert_eq!(data::decode::<Sample>(&msg[5..23]).unwrap().sequence, 1);
    assert_eq!(&msg[23..], &[0; 8]);
}

#[test]
fn the_seen_position_can_be_hit_but_never_replaces_the_living_target() {
    use rogue_shooter_exact::crosswind::Sight;
    let mut m = duel(Mode::Teams);
    m.players[1].pawn = advance_at(0., 9.);
    let sight = Sight::capture(&m);
    m.tick += 6;
    m.players[1].pawn = advance_at(2.4, 9.);
    let mut shot = [Controls::default(); MAX];
    shot[0] = firing();
    let mut view = [None; MAX];
    view[0] = Some(&sight);

    let mut current = m;
    current.step(shot);
    assert_eq!(current.players[1].hp, 100, "the target has already crossed");
    let mut delayed = m;
    delayed.step_seen(shot, view);
    assert_eq!(delayed.players[1].hp, 91);
    assert_eq!(delayed.players[1].pawn, current.players[1].pawn);
    assert_eq!(delayed.players[0].ammo, current.players[0].ammo);

    for case in [
        "old", "future", "away", "shield", "new life", "rejoined", "crouch",
    ] {
        let mut next = m;
        let mut seen = sight;
        match case {
            "old" => next.tick = COUNTDOWN + 12,
            "future" => {
                let mut future = m;
                future.players[1].pawn = advance_at(0., 9.);
                future.tick += 2;
                seen = Sight::capture(&future);
            }
            "away" => next.away = 2,
            "shield" => next.players[1].shield = 25,
            "new life" => next.players[1].deaths += 1,
            "rejoined" => seen.forget(1),
            "crouch" => {
                let mut slide = m;
                slide.players[1].pawn = advance_at(0., 9.);
                slide.players[1].pawn.slide = 6;
                seen = Sight::capture(&slide);
            }
            _ => unreachable!(),
        }
        let mut views = [None; MAX];
        views[0] = Some(&seen);
        next.step_seen(shot, views);
        assert_eq!(next.players[1].hp, 100, "{case}");
    }
    // Neither the target nor the shooter can move the bridge's collision.
    let mut wall = m;
    wall.players[0].pawn = advance_at(8., -12.);
    wall.players[1].pawn = advance_at(8., 12.);
    let blocked = Sight::capture(&wall);
    wall.players[1].pawn = advance_at(9., 12.);
    view[0] = Some(&blocked);
    wall.step_seen(shot, view);
    assert_eq!(wall.players[1].hp, 100);
}

#[test]
fn rivals_have_cover_at_start_and_an_open_forward_exit() {
    for mode in [Mode::Teams, Mode::FreeForAll] {
        let m = Match::new(mode, MAX).unwrap();
        let mut exposed = Vec::new();
        for i in 0..MAX {
            let pawn = m.players[i].pawn;
            let a = pawn.eye();
            assert!(clear(a, a + pawn.aim() * 4.), "{mode:?} {i} facing a wall");
            for j in 0..MAX {
                if !m.opponent(i, j) {
                    continue;
                }
                let b = m.players[j].pawn.eye();
                for margin in [
                    Vec3::ZERO,
                    Vec3::X * 0.45,
                    Vec3::X * -0.45,
                    Vec3::Y * 0.45,
                    Vec3::Y * -0.45,
                ] {
                    if clear(a, b + margin) || clear(a, b + margin + Vec3::Z * 0.33) {
                        exposed.push((i, j));
                        break;
                    }
                }
            }
        }
        assert!(
            exposed.is_empty(),
            "{mode:?} exposed starting pairs {exposed:?}"
        );
    }
}

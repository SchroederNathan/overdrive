//! The same two inputs drive the headless authority, prediction and recordings.
use exact_game_core::data;
use exact_game_net::Controls;
use rogue_shooter_exact::{
    arena,
    coop::{button, Squad, REVIVE},
    world,
};

fn tap(action: &str) -> Controls {
    Controls {
        pressed: button(action),
        ..Default::default()
    }
}

const IDLE: Controls = Controls {
    held: 0,
    pressed: 0,
    look: [0; 2],
    movement: [0; 2],
};

fn pair([a, b]: [Controls; 2]) -> [Controls; 4] {
    [a, b, IDLE, IDLE]
}

fn together(guest: Controls) -> bool {
    let mut duo = Squad::new(54, 0, exact_game_net::Seats::Two);
    duo.step(pair([tap("build"), guest]));
    for _ in 0..59 {
        duo.step(pair([IDLE, guest]));
    }
    let a = duo.view(0);
    let b = duo.view(1);
    a.choosing
        && !b.choosing
        && a.wave == 1
        && a.horde == b.horde
        && a.horde.remaining() > 0
        && b.body.y > a.body.y + 2.
}

#[test]
fn one_build_sheet_two_bodies_one_wave() {
    assert!(together(Controls {
        movement: [0, 127],
        ..IDLE
    }));
    assert!(
        !together(IDLE),
        "a dropped guest movement must fail the scenario"
    );
}

#[test]
fn separate_wallets_and_a_deterministic_checkpoint() {
    let mut duo = Squad::new(50, 1, exact_game_net::Seats::Two);
    duo.step(pair([tap("build"), tap("map")]));
    duo.step(pair([tap("one"), IDLE]));
    assert!(duo.view(0).credits < 100);
    assert_eq!(duo.view(1).credits, 100);
    assert!(duo.view(1).map && !duo.view(0).map);
    let mut copy: Squad = data::decode(&data::encode(&duo)).unwrap();
    for _ in 0..360 {
        duo.step([IDLE; 4]);
        copy.step([IDLE; 4]);
    }
    assert_eq!(copy, duo);
    assert_eq!(duo.world.time, 362);
    assert!(duo.world.horde.remaining() > 0);
}

#[test]
fn rescue_requires_continuous_proximity_and_a_wipe_needs_both_votes() {
    let mut duo = Squad::new(9, 0, exact_game_net::Seats::Two);
    duo.world.wait = 500;
    duo.runner_mut(1).health = 0;
    for _ in 1..REVIVE {
        duo.step([IDLE; 4]);
    }
    assert_eq!(duo.runner(1).health, 0);
    let home = duo.world.body.x;
    duo.world.body.x = home + 10.;
    duo.step([IDLE; 4]);
    duo.world.body.x = home;
    duo.step([IDLE; 4]);
    assert_eq!(duo.runner(1).health, 0);
    for _ in 1..REVIVE {
        duo.step([IDLE; 4]);
    }
    assert_eq!(duo.runner(1).health, 50);
    duo.runner_mut(1).health = 0;
    duo.world.health = 0;
    duo.step(pair([tap("retry"), IDLE]));
    assert_eq!(duo.world.health, 0);
    duo.step(pair([IDLE, tap("retry")]));
    assert_eq!(
        (duo.world.health, duo.runner(1).health, duo.world.seed),
        (100, 100, 10)
    );
}

#[test]
fn separated_friends_enter_one_court_and_return_to_their_own_sites() {
    let mut duo = Squad::new(8, 0, exact_game_net::Seats::Two);
    duo.world.wave = 29;
    duo.world.wait = 1;
    duo.runner_mut(1).body.y = -6.;
    duo.runner_mut(1).body.z = world::floor(duo.runner(1).body.x, -6.);
    let positions = [duo.world.body.y, duo.runner(1).body.y];
    for _ in 0..arena::HANDOFF {
        duo.step([IDLE; 4]);
    }
    assert!(duo.world.in_court());
    assert_eq!(
        duo.world
            .horde
            .bots
            .iter()
            .filter(|b| b.kind == 14 && b.hp > 0)
            .count(),
        1
    );
    assert!((duo.world.body.x - duo.runner(1).body.x).abs() > 1.);
    duo.world.wait = 66;
    duo.world.horde = Default::default();
    duo.step([IDLE; 4]);
    assert_eq!([duo.world.body.y, duo.runner(1).body.y], positions);
}

#[test]
fn two_simultaneous_hits_pay_both_players_once_and_return_the_fallen() {
    let mut d = Squad::new(1, 0, exact_game_net::Seats::Two);
    d.world.wait = 0;
    d.world.wave = 1;
    d.runner_mut(1).body = d.world.body;
    let b = &mut d.world.horde.bots[0];
    b.kind = 3;
    b.y = 4.;
    b.hp = 1;
    b.max_hp = 1;
    d.step([tap("fire"); 4]);
    assert_eq!(d.world.kills + d.runner(1).kills, 1);
    assert_eq!(d.world.credits, 139);
    assert_eq!(d.world.credits, d.runner(1).credits);
    assert_eq!(d.world.wait, 160);
    d.runner_mut(1).health = 0;
    for _ in 0..160 {
        d.step(pair([
            Controls {
                movement: [0, -127],
                ..IDLE
            },
            IDLE,
        ]));
    }
    assert!(d.runner(1).health > 0);
    assert_eq!(d.world.wave, 2);
}

#[test]
fn a_regular_impact_hits_everyone_in_the_footprint_once() {
    for both in [true, false] {
        let mut duo = Squad::new(4, 0, exact_game_net::Seats::Two);
        duo.world.wait = 0;
        duo.world.wave = 1;
        duo.runner_mut(1).body = duo.world.body;
        if !both {
            duo.world.body.x = 7.;
        }
        let b = &mut duo.world.horde.bots[0];
        b.kind = 3;
        b.hp = 52;
        b.max_hp = 52;
        b.y = 4.;
        b.aim = [0., 0., 1.];
        b.charge = 1;
        duo.step([IDLE; 4]);
        assert_eq!(duo.world.health, if both { 94 } else { 100 });
        assert_eq!(duo.runner(1).health, 94);
        assert_eq!(duo.world.horde.bots[0].strike, 9);
    }
}

#[test]
fn both_ends_of_a_split_team_get_a_pack() {
    let mut duo = Squad::new(4, 0, exact_game_net::Seats::Two);
    let [x, y] = world::STARTS[3];
    duo.runner_mut(1).body.x = x;
    duo.runner_mut(1).body.y = y;
    duo.runner_mut(1).body.z = world::floor(x, y);
    duo.world.wait = 1;
    duo.step([IDLE; 4]);
    for p in 0..2 {
        let s = duo.view(p);
        assert!(
            s.horde
                .bots
                .iter()
                .filter(|b| b.hp > 0 && s.distance([b.x, b.y]) < 60.)
                .count()
                >= 3
        );
    }
}

#[test]
fn no_rescue_through_a_floor_and_no_shared_shop_inputs() {
    let mut d = Squad::new(4, 0, exact_game_net::Seats::Two);
    d.world.wait = 500;
    d.runner_mut(1).health = 0;
    d.runner_mut(1).body.z += 4.;
    for _ in 0..=REVIVE {
        d.step([IDLE; 4]);
    }
    assert_eq!(d.runner(1).health, 0);
    assert_eq!(d.rescue, [0; 4]);
    d.runner_mut(1).health = 100;
    d.step(pair([tap("build"), tap("fire")]));
    d.step(pair([tap("next"), IDLE]));
    assert_eq!((d.world.shop.tab, d.runner(1).shop.tab), (1, 0));
    assert_eq!((d.world.shots, d.runner(1).shots), (0, 1));
}

#[test]
fn both_starts_fit_the_terrain_at_every_entry_and_delay_fall_is_safe() {
    for entry in 0..world::STARTS.len() {
        let mut d = Squad::new(0, entry as u32, exact_game_net::Seats::Two);
        for _ in 0..12 {
            d.step([IDLE; 4]);
        }
        let a = d.world.body;
        let b = d.runner(1).body;
        assert!(
            (a.z - b.z).abs() < 1. && (a.x - b.x).abs() > 1. && a.grounded && b.grounded,
            "entry {entry}, heights {} {}",
            a.z,
            b.z
        );
    }
}

#[test]
fn a_wipe_freezes_the_arena_and_restarts_from_one_fresh_seed() {
    let mut d = Squad::new(u32::MAX, u32::MAX, exact_game_net::Seats::Two);
    d.world.health = 0;
    d.runner_mut(1).health = 0;
    let h = d.world.horde;
    for _ in 0..360 {
        d.step(pair([tap("retry"), IDLE]));
    }
    assert_eq!(d.world.horde, h);
    assert_eq!(d.world.time, 0);
    d.step(pair([IDLE, tap("retry")]));
    assert_eq!(d, Squad::new(0, 2, exact_game_net::Seats::Two));
}

#[test]
fn every_entry_places_a_visible_partner_on_the_same_level() {
    let together = |duo: &Squad| {
        let a = &duo.world;
        let b = duo.runner(1);
        let distance = a.distance([b.body.x, b.body.y]);
        (1.25..=2.9).contains(&distance)
            && (a.body.z - b.body.z).abs() < 0.38
            && world::clear(a.eye(), b.eye())
    };
    for entry in 0..world::STARTS.len() as u32 {
        let mut duo = Squad::new(31, entry, exact_game_net::Seats::Two);
        for t in 0..32 {
            assert!(
                together(&duo),
                "entry {entry}, tick {t}, eyes {:?} vs {:?}",
                duo.world.eye(),
                duo.runner(1).eye()
            );
            duo.step([IDLE; 4]);
        }
        duo.runner_mut(1).body = duo.world.body;
        assert!(!together(&duo), "a stacked spawn passed");
    }
}

#[test]
fn a_wave_return_does_not_copy_the_survivors_momentum_or_line() {
    for fallen in 0..2 {
        let mut duo = Squad::new(47, 0, exact_game_net::Seats::Two);
        duo.world.wait = 1;
        let down = duo.runner_mut(fallen);
        down.health = 0;
        down.body.y = -20.;
        let live = duo.runner_mut(1 - fallen);
        live.body.vy = 12.;
        live.body.tether = Some([3., 7., 12.]);
        let grapple = Controls {
            held: button("grapple"),
            ..IDLE
        };
        duo.step([grapple; 4]);
        let back = duo.view(fallen);
        let other = duo.runner(1 - fallen);
        assert_eq!(back.health, 50);
        assert_eq!(back.body.speed(), 0.);
        assert!(back.body.tether.is_none());
        assert!((1.0..3.).contains(&back.distance([other.body.x, other.body.y])));
    }
}

#[path = "pilot/party.rs"]
mod party;

#[test]
fn a_complete_pair_run_pays_every_kill_once_and_returns_from_the_hollow_court() {
    use exact_game_core::Player;
    use exact_game_net::{Room, Sample};
    use rogue_shooter_exact::{coop::ACTIONS, online};
    let mut d = Squad::new(47, 0, exact_game_net::Seats::Two);
    let mut pilots = [party::Pilot::default(), party::Pilot::default()];
    let mut room = Room::new(exact_game_net::Seats::Two, 0, ACTIONS);
    let mut seen = 0;
    let mut active = 0;
    let mut entered = false;
    let mut attacks = [0; 2];
    let record = std::env::var_os("OVERSLOP_RECORD").is_some();
    let mut script = online::replay::Tape::new(d.world.seed, d.world.entry, d.seats());
    for tick in 1..=60 * 1200 {
        if d.wiped() {
            break;
        }
        for (i, p) in pilots.iter_mut().enumerate() {
            let sample = Sample {
                sequence: tick,
                controls: p.input(&d, i),
            };
            room.receive(Player(i as u8), &data::encode(&sample))
                .unwrap();
        }
        let frame = room.step().unwrap();
        d.step(frame.controls());
        if record {
            script.push(&frame);
        }
        if tick % 120 == 0 {
            let replay: Squad = data::decode(&data::encode(&d)).unwrap();
            assert_eq!(online::digest(&d), online::digest(&replay));
        }
        for (i, n) in attacks.iter_mut().enumerate() {
            *n += u32::from(d.runner(i).cast.age == 1);
        }
        let s = &d.world;
        if s.wave > active && s.gate == 0 {
            eprintln!(
                "tick {tick} round {} HP {}/{} kills {}/{} levels {}/{}",
                s.wave,
                s.health,
                d.runner(1).health,
                s.kills,
                d.runner(1).kills,
                s.level(),
                d.view(1).level()
            );
            if s.wave == 31 {
                break;
            }
            assert_eq!(s.wave, active + 1);
            active += 1;
            entered |= s.in_court();
            seen += s.horde.remaining();
        }
    }
    assert_eq!(d.world.wave, 31, "team did not survive 30 rounds");
    assert!(entered && !d.world.in_court());
    assert_eq!(d.world.kills + d.runner(1).kills, seen);
    assert!(d.world.kills > 0 && d.runner(1).kills > 0 && attacks.into_iter().all(|a| a > 0));
    assert_eq!((d.world.weapon, d.runner(1).weapon), (1, 2));
    if !script.is_empty() {
        std::fs::create_dir_all("target/duo").unwrap();
        std::fs::write("target/duo/court.duo", script.finish(&d)).unwrap();
    }
}

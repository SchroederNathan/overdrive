//! A run has one world, a frozen roster and independent couriers.
use exact_game_core::data;
use exact_game_net::{Controls, Seats};
use rogue_shooter_exact::{
    coop::{button, Squad, REVIVE},
    online, world,
};

const IDLE: Controls = Controls {
    held: 0,
    pressed: 0,
    movement: [0; 2],
    look: [0; 2],
};
fn tap(action: &str) -> Controls {
    Controls {
        pressed: button(action),
        ..IDLE
    }
}

#[test]
fn a_missing_last_runner_fails_the_shared_world_drive() {
    let drive = |seats: Seats, missing: bool| {
        let mut run = Squad::new(47, 0, seats);
        let n = seats.count();
        let initial = run.runner(n - 1).body.y;
        let mut input = [IDLE; 4];
        input[0] = tap("build");
        if n >= 3 {
            input[1] = tap("map");
        }
        if !missing {
            input[n - 1].movement[1] = 127;
        }
        run.step(input);
        for c in &mut input {
            c.pressed = 0;
        }
        for _ in 0..59 {
            run.step(input);
        }
        assert_eq!(run.world.wave, 1);
        assert!(run.world.choosing);
        assert_eq!(run.runner(1).map, n >= 3);
        assert_eq!(data::decode::<Squad>(&data::encode(&run)).unwrap(), run);
        assert!(online::snapshot(1, (n - 1) as u8, 60, &run).len() <= online::CHECKPOINT_LIMIT);
        run.runner(n - 1).body.y > initial + 2.
    };
    for seats in [Seats::Two, Seats::Three, Seats::Four] {
        assert!(drive(seats, false));
        assert!(!drive(seats, true));
    }
}

#[test]
fn no_two_couriers_stack_at_any_entry_or_at_the_court() {
    fn separated(s: &Squad) -> bool {
        (0..s.count()).all(|i| {
            (0..i).all(|j| {
                let a = s.runner(i).body;
                let b = s.runner(j).body;
                (a.x - b.x) * (a.x - b.x) + (a.y - b.y) * (a.y - b.y) > 1.
            })
        })
    }
    for entry in 0..world::STARTS.len() as u32 {
        let mut s = Squad::new(17, entry, Seats::Four);
        for t in 0..32 {
            assert!(separated(&s), "entry {entry} tick {t}");
            for i in 1..4 {
                assert!(
                    world::clear(s.world.eye(), s.runner(i).eye()),
                    "entry {entry} seat {i}"
                );
                assert!(
                    (s.world.body.z - s.runner(i).body.z).abs() < 0.42,
                    "entry {entry} tick {t} seat {i}"
                );
            }
            s.step([IDLE; 4]);
        }
        s.runner_mut(3).body = s.runner(2).body;
        assert!(!separated(&s));
    }
    for seats in [Seats::Two, Seats::Three, Seats::Four] {
        let mut s = Squad::new(4, 0, seats);
        let starts: Vec<_> = (0..s.count()).map(|i| s.runner(i).body).collect();
        s.world.wave = 29;
        s.world.wait = 1;
        s.step([IDLE; 4]);
        while s.world.gate > 0 {
            s.step([IDLE; 4]);
        }
        assert!(s.world.in_court() && separated(&s));
        s.world.wait = 66;
        s.world.horde = Default::default();
        s.step([IDLE; 4]);
        for (i, a) in starts.into_iter().enumerate() {
            let b = s.runner(i).body;
            assert_eq!([a.x, a.y], [b.x, b.y]);
        }
    }
}

#[test]
fn independent_rescues_use_one_clock_per_fallen_courier_and_retry_needs_every_vote() {
    let mut s = Squad::new(47, 0, Seats::Four);
    s.world.wait = 600;
    for i in 1..4 {
        s.runner_mut(i).body = s.world.body;
    }
    s.runner_mut(1).health = 0;
    s.runner_mut(3).health = 0;
    for _ in 0..REVIVE - 1 {
        s.step([IDLE; 4]);
    }
    assert_eq!(s.rescue, [0, REVIVE - 1, 0, REVIVE - 1]);
    s.runner_mut(3).body.y -= 10.;
    s.step([IDLE; 4]);
    assert_eq!(s.runner(1).health, 50);
    assert_eq!(s.runner(3).health, 0);
    assert_eq!(s.rescue, [0; 4]);
    for i in 0..4 {
        s.runner_mut(i).health = 0;
    }
    for i in [3, 0, 2, 1] {
        assert!(s.wiped());
        let mut votes = [IDLE; 4];
        votes[i] = tap("retry");
        s.step(votes);
    }
    assert_eq!(s, Squad::new(48, 3, Seats::Four));
}

#[test]
fn only_living_players_are_counted_as_rescuers_and_waves_recover_the_whole_team() {
    for live in 0..4 {
        let mut s = Squad::new(11, 0, Seats::Four);
        for i in 0..4 {
            if i != live {
                s.runner_mut(i).health = 0;
            }
        }
        s.world.wait = 1;
        s.step([IDLE; 4]);
        for i in 0..4 {
            let b = s.runner(i);
            assert_eq!(b.health, if i == live { 100 } else { 50 });
            for j in 0..i {
                let a = s.runner(j);
                assert!((a.body.x - b.body.x).abs() > 0.7 || (a.body.y - b.body.y).abs() > 0.7);
            }
        }
    }
}

#[test]
fn one_claim_per_enemy_and_one_bounty_per_wallet_at_all_sizes() {
    for seats in [Seats::Two, Seats::Three, Seats::Four] {
        for priority in 0..seats.count() {
            let mut s = Squad::new(1, 0, seats);
            s.world.wait = 0;
            s.world.wave = 1;
            s.world.time = priority as u32;
            for i in 1..s.count() {
                s.runner_mut(i).body = s.world.body;
            }
            let b = &mut s.world.horde.bots[0];
            b.kind = 3;
            b.y = 4.;
            b.hp = 1;
            b.max_hp = 1;
            s.step([tap("fire"); 4]);
            for i in 0..s.count() {
                assert_eq!(s.runner(i).credits, 139);
                assert_eq!(
                    s.runner(i).kills,
                    u32::from(i == (priority + 1) % s.count())
                );
            }
        }
    }
}

#[test]
fn one_shared_impact_applies_to_every_living_body_in_its_footprint() {
    for outside in 0..4 {
        let mut s = Squad::new(4, 0, Seats::Four);
        s.world.wait = 0;
        s.world.wave = 1;
        for i in 1..4 {
            s.runner_mut(i).body = s.world.body;
        }
        s.runner_mut(outside).body.x = 7.;
        let b = &mut s.world.horde.bots[0];
        b.kind = 3;
        b.hp = 52;
        b.max_hp = 52;
        b.y = 4.;
        b.aim = [0., 0., 1.];
        b.charge = 1;
        s.step([IDLE; 4]);
        for i in 0..4 {
            assert_eq!(s.runner(i).health, if i == outside { 100 } else { 94 });
        }
    }
}

//! Probe the actual director and collisions. A stationary player can be
//! reached with a leap, an attack from a neighbouring roof or a wall climb.
//! A respawn during the approach is a failure, even behind the camera.
use super::*;

fn defend(wave: u32, player: [f32; 3], seed: u32, ticks: u32, strikes: u8) {
    let mut pack = Horde::default();
    pack.spawn(wave, player, seed);
    let mut count = [0; CAPACITY];
    assert!(pack.remaining() > 0);
    for time in 0..=ticks {
        let before = pack.bots;
        pack.tick(player, time);
        let mut done = true;
        for (i, b) in pack.bots.iter().enumerate().filter(|(_, b)| b.hp > 0) {
            let prev = before[i];
            assert!((b.xy()-prev.xy()).length()<=0.25 && (b.z-prev.z).abs()<=0.49,
                "jump toward {player:?} in wave {wave}, seed {seed}, tick {time}, slot {i}: {:?} to {:?}",prev.center(),b.center());
            count[i] += u8::from(b.strike == 9);
            done &= count[i] >= strikes;
        }
        if done {
            return;
        }
    }
    let i = pack
        .bots
        .iter()
        .enumerate()
        .position(|(i, b)| b.hp > 0 && count[i] < strikes)
        .unwrap();
    panic!("stalled heading to {player:?} in wave {wave} seed {seed}, slot {i}, {} strikes in {ticks} ticks: {:?}",count[i],pack.bots[i]);
}

fn terrain([x, y]: [f32; 2]) -> [f32; 3] {
    [x, y, world::floor(x, y)]
}

#[test]
fn openings_on_roofs_beside_walls_and_at_the_map_edge() {
    for wave in 1..=8 {
        for p in [
            [36., 72.],
            world::OUTPOSTS[wave as usize * 2],
            [0., 0.],
            [0., 17.],
            [6., 12.],
            [-123., 212.],
            [17., -2.],
            [-8., 650.],
            [496., -139.],
            [-100., 300.],
        ] {
            defend(wave, terrain(p), 0xdee_dee, 720, 1);
        }
    }
    // Ledges that used to strand one of the late ranged machines.
    for p in [[4.18, 12.], [289., 358.53113], [-238.58939, 221.61757]] {
        defend(21, terrain(p), 0, 1200, 1);
    }
}

#[test]
fn the_whole_pack_can_drop_from_a_lookout_to_its_narrow_apron() {
    // A crowd against the wall used to hold the wide sentinels just
    // behind the lip until the director tried to reset them.
    defend(21, terrain([-396.42517, -106.25314]), 9, 1500, 2);
    defend(21, terrain([-250.66771, 310.9015]), 10, 1500, 2);
    defend(21, terrain([467.75156, -128.3849]), 20, 1500, 2);
    // The space between a cargo crate and the adjoining building.
    defend(21, terrain([-352.46335, 292.26712]), 23, 1500, 2);
    defend(21, terrain([-352.46335, 292.1574]), 23, 1500, 2);
    defend(21, terrain([-352.46335, 291.598]), 23, 1500, 2);
    // Only six centimetres of spare room for a Guardian between these walls.
    defend(21, terrain([341.55646, 255.89067]), 35, 1500, 2);
}

#[test]
fn every_crossing_takes_a_second_attack_from_the_entire_pack() {
    for span in world::spans() {
        let p = [0., -0.5, 0.5]
            .into_iter()
            .find_map(|u| {
                let x = span.center[0] + span.half * u * span.axis[0];
                let y = span.center[1] + span.half * u * span.axis[1];
                let z = span.top_at(x, y)?;
                world::nearby(x, y, 0.32)
                    .all(|b| b.top <= z)
                    .then_some([x, y, z])
            })
            .expect("no room for a player on a crossing");
        defend(21, p, 0, 1500, 2);
    }
}

#[test]
fn valley_entries_and_waterfalls() {
    for &p in world::STARTS.iter().chain(&world::FALLS) {
        for seed in 0..4 {
            defend(21, terrain(p), seed, 1500, 2);
        }
    }
}

#[test]
fn all_outposts_including_the_raised_freight_decks() {
    for p in world::OUTPOSTS {
        for seed in 0..4 {
            defend(21, terrain(p), seed, 1500, 2);
        }
    }
}

#[test]
fn a_pack_takes_turns_at_the_fountain_instead_of_stacking_on_its_cap() {
    for (x, y) in [(211.66, 90.42), (-399.55756, -86.774925)] {
        let p = terrain([x, y]);
        for seed in 0..4 {
            let mut pack = Horde::default();
            pack.spawn(21, p, seed);
            let mut strikes = [0; CAPACITY];
            let mut climbers = 0u32;
            for time in 0..1500 {
                pack.tick(p, time);
                let mut on_cap = 0;
                for (i, b) in pack.bots.iter().enumerate() {
                    if (b.xy() - Vec2::new(x, y)).length() < 0.3 && b.z == p[2] {
                        on_cap += 1;
                        climbers |= 1 << i;
                    }
                    strikes[i] += u32::from(b.strike == 9);
                }
                assert!(
                    on_cap <= 1,
                    "{on_cap} machines on {p:?}, seed {seed}, tick {time}"
                );
            }
            assert!(climbers.count_ones() > 1);
            assert!(strikes.iter().all(|&s| s >= 2), "{p:?} {seed} {strikes:?}");
        }
    }
}

#[test]
fn pursuers_can_reach_players_on_top_of_each_kind_of_roadside_fixture() {
    let mut seen = std::collections::BTreeSet::new();
    for lot in world::lots() {
        let d = crate::landscape::scenery()
            .iter()
            .find(|d| d.item.placement().1 == [lot.x, lot.y, lot.top])
            .unwrap();
        if seen.insert(d.id) {
            let (s, c) = sin_cos(lot.yaw);
            let p = terrain([lot.x, lot.y]);
            defend(21, p, 0, 1500, 2);
            for (seed, (u, v)) in [(c, -s), (-c, s), (s, c), (-s, -c)].into_iter().enumerate() {
                // A player's shoe can remain on the rim as the centre of
                // their body crosses it. A walker still needs full support.
                let edge = (1..50)
                    .map(|i| i as f32 * 0.05)
                    .find(|t| world::floor(lot.x + u * t, lot.y + v * t) < p[2] - 0.01)
                    .expect("no edge")
                    + 0.2;
                let lip = [lot.x + u * edge, lot.y + v * edge, p[2]];
                assert!(world::fixtures::near(lip[0], lip[1], 0.32).any(|q| q.top == p[2]));
                defend(21, lip, seed as u32, 1500, 2);
            }
        }
    }
    assert_eq!(seen.len(), 10);
}

#[test]
fn a_pack_scales_the_high_flue_and_drops_to_the_outer_collar() {
    for d in crate::landscape::scenery()
        .iter()
        .filter(|d| matches!(d.id, 28 | 87))
    {
        let (kind, [x, y, _], [w, _, _], _) = d.item.placement();
        let radius = if kind == 28 { 1.5 } else { 0.82 };
        let center = terrain([x, y]);
        defend(21, center, 0, 1500, 2);
        let rim = [x + w * radius + 0.2, y, center[2]];
        assert!(world::fixtures::perch(rim).is_some());
        defend(21, rim, 4, 1500, 2);
    }
    for seed in [0, 3, 8, 10] {
        let shift = if seed < 8 { 0. } else { 1.53 };
        let p = terrain([23.38373 + shift, 375.01294]);
        defend(21, p, seed, 1500, 2);
    }
}

use super::*;

fn arena(kind: u32) -> State {
    let mut s = State::default();
    s.power = kind;
    s.power_tier = [1; 4];
    for i in 0..8 {
        let b = &mut s.horde.bots[i];
        b.kind = 2;
        b.hp = 300;
        b.max_hp = 300;
        b.y = 6. + i as f32 * 2.;
    }
    s
}

fn wait_for_impact(s: &mut State) {
    tick(s, true);
    for _ in 0..120 {
        tick(s, false);
        if s.cast.impact > 0 {
            return;
        }
    }
    panic!("orb did not reach the pack");
}

#[test]
fn a_cast_uses_the_original_tier_and_one_charge_through_a_swap() {
    let mut s = arena(2);
    s.power_tier[2] = 3;
    tick(&mut s, true);
    assert_eq!(s.deploy, 480);
    s.power = 1;
    for _ in 0..14 {
        tick(&mut s, true);
    }
    assert_eq!(s.cast.kind, 2);
    assert_eq!(s.cast.impact, 0);
    wait_for_impact(&mut s);
    assert_eq!(s.horde.bots[0].hp, 233);
    assert!(s.horde.bots[0].burn > 0);
    assert_eq!(s.horde.bots[7].hp, 300);
    assert_eq!(s.deploy + s.cast.age, 481);
}

#[test]
fn storm_arcs_stagger_six_distinct_targets_and_leave_bosses_in_control() {
    let mut s = arena(3);
    for b in &mut s.horde.bots[..8] {
        b.charge = 10;
    }
    s.horde.bots[3].kind = 12;
    wait_for_impact(&mut s);
    for _ in 0..20 {
        tick(&mut s, false);
    }
    let first = &s.horde.bots[..6];
    assert!(first.iter().all(|b| b.hp == 234));
    assert!(first[0].freeze > 0 && first[0].charge == 0);
    assert_eq!(first[3].charge, 10);
    assert_eq!(s.horde.bots[6].hp, 300);
}

#[test]
fn gravity_pulls_before_collapsing_and_echoes_only_with_the_mod() {
    for echo in [false, true] {
        let mut s = arena(1);
        if echo {
            s.perks |= 1 << 10;
        }
        wait_for_impact(&mut s);
        for _ in 0..50 {
            tick(&mut s, false);
        }
        assert!(s.horde.bots[3].y < 11.);
        assert_eq!(s.horde.bots[3].hp, 300);
        for _ in 0..55 {
            tick(&mut s, false);
        }
        assert_eq!(s.horde.bots[3].hp, if echo { 171 } else { 214 });
        assert_eq!(s.horde.bots[7].hp, 300);
    }
}

#[test]
fn throw_and_blast_are_blocked_by_solid_cover() {
    let mut s = State::default();
    s.power = 2;
    s.power_tier = [1; 4];
    s.yaw = std::f32::consts::FRAC_PI_2;
    s.body.y = 14.;
    let b = &mut s.horde.bots[0];
    b.kind = 2;
    b.hp = 30;
    b.y = 14.;
    b.x = 10.;
    wait_for_impact(&mut s);
    assert!(s.cast.center.x > 3. && s.cast.center.x < 4.51);
    assert_eq!(s.horde.bots[0].hp, 30);
    assert_eq!(s.horde.bots[0].burn, 0);
}

#[test]
fn radius_and_cooldown_mods_are_independent_of_the_equipped_slot() {
    for wide in [false, true] {
        let mut s = arena(2);
        if wide {
            s.perks |= 1 << 9;
        }
        s.perks |= 1 << 8;
        assert_eq!(cooldown(&s), 360);
        wait_for_impact(&mut s);
        assert_eq!(s.horde.bots[5].burn > 0, wide);
        for _ in 0..300 {
            tick(&mut s, false);
        }
        assert_eq!(s.cast, Cast::default());
    }
}

#[test]
fn every_cast_has_a_charge_flight_and_a_bounded_impact() {
    for kind in 1..=3 {
        let mut s = arena(kind);
        let mut seen = [false; 3];
        for i in 0..130 {
            tick(&mut s, i == 0);
            let mut items = vec![Vec::new(); 32];
            draw(&s, &mut items);
            let total = items.iter().map(Vec::len).sum::<usize>();
            assert!(total <= 100);
            if total > 0 {
                let stage = if s.cast.impact > 0 {
                    2
                } else {
                    usize::from(s.cast.age >= RELEASE)
                };
                seen[stage] = true;
                assert_eq!(uniform(&s)[3] > 0., stage == 2);
            }
        }
        assert!(
            seen.iter().all(|v| *v),
            "missing phase for {kind}: {seen:?}"
        );
    }
}

#[test]
fn lethal_fire_blasts_ignite_targets_before_the_kill_is_resolved() {
    let mut s = State::default();
    let b = &mut s.horde.bots[0];
    b.kind = 2;
    b.hp = 10;
    let center = xyz(b.center());
    let burst = Cast {
        kind: FIRE,
        center,
        ..Cast::default()
    };
    burst.burst(&mut s, 20);
    assert_eq!(s.horde.bots[0].hp, 0);
    assert_eq!(s.horde.bots[0].burn, 46);
}

#[test]
fn aftershock_does_not_restart_the_ground_fire_or_its_fade() {
    let mut s = arena(FIRE);
    s.perks |= 1 << 10;
    wait_for_impact(&mut s);
    for age in 0..180 {
        let stamp = uniform(&s)[3] as u32;
        assert_eq!(stamp >> 3, age);
        tick(&mut s, false);
    }
    assert_eq!(uniform(&s), [0.; 4]);
}

#[test]
fn wide_double_casts_keep_the_same_weather_and_debris_budget() {
    for kind in 1..=3 {
        let mut s = arena(kind);
        s.perks |= (1 << 9) | (1 << 10);
        wait_for_impact(&mut s);
        let mut plates = vec![Vec::new(); 32];
        for _ in 0..200 {
            draw(&s, &mut plates);
            let total = plates.iter().map(Vec::len).sum::<usize>();
            assert!(
                total <= 100,
                "power {kind} at {} uses {total} items",
                s.cast.impact
            );
            plates.iter_mut().for_each(Vec::clear);
            tick(&mut s, false);
        }
    }
}

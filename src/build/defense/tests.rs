use super::*;
use exact_game_core::Input;

fn run() -> State {
    let mut s = State::run(7, 0);
    s.wait = 60_000;
    s.shop.tab = 3;
    s.credits = 2000;
    s
}

fn advance(s: &mut State, ticks: u32) {
    for _ in 0..ticks {
        s.step(&Input::default());
    }
}

#[test]
fn mend_waits_for_a_clean_interval_even_if_the_hit_was_shielded() {
    let mut s = run();
    s.buy(0);
    s.health = 60;
    s.barrier = 9;
    advance(&mut s, 250);
    assert_eq!(s.health, 60);
    s.take_damage(5);
    advance(&mut s, 259);
    assert_eq!((s.health, s.barrier, s.wounded), (60, 4, false));
    advance(&mut s, 1);
    assert_eq!(s.health, 61);
    advance(&mut s, 1200);
    assert_eq!(s.health, 70);
    s.buy(0);
    advance(&mut s, 60);
    assert_eq!(s.health, 75);
    advance(&mut s, 600);
    assert_eq!(s.health, 85);
}

#[test]
fn dynamo_refills_only_the_missing_shield_and_never_spends_a_reserve() {
    let mut s = run();
    s.buy(4);
    assert_eq!(s.barrier, 18);
    s.take_damage(14);
    advance(&mut s, 194);
    assert_eq!(s.barrier, 4);
    advance(&mut s, 1);
    assert_eq!(s.barrier, 5);
    advance(&mut s, 400);
    assert_eq!(s.barrier, 18);
    s.buy(4);
    advance(&mut s, 60);
    assert_eq!(s.barrier, 24);
    advance(&mut s, 60);
    assert_eq!(s.barrier, 26);
    s.buy(7);
    advance(&mut s, 900);
    assert_eq!(s.barrier, 30);
}

#[test]
fn failsafe_only_triggers_on_surviving_health_damage_and_has_a_real_cooldown() {
    let mut s = run();
    s.buy(6);
    s.health = 46;
    s.take_damage(11);
    assert_eq!((s.health, s.barrier), (35, 22));
    advance(&mut s, 12);
    s.take_damage(23);
    assert_eq!((s.health, s.barrier), (34, 0));
    advance(&mut s, 1787);
    s.take_damage(1);
    assert_eq!(s.barrier, 0);
    advance(&mut s, 12);
    s.take_damage(1);
    assert_eq!((s.health, s.barrier), (32, 22));
    let mut fallen = run();
    fallen.buy(6);
    fallen.perks = 1 << 16;
    fallen.health = 10;
    fallen.take_damage(35);
    assert_eq!((fallen.health, fallen.barrier), (35, 0));
    advance(&mut fallen, 12);
    fallen.take_damage(40);
    assert_eq!((fallen.health, fallen.barrier), (0, 0));
}

#[test]
fn defense_slots_and_services_have_separate_stock_and_prices() {
    let mut s = run();
    let c = s.credits;
    s.buy(0);
    assert_eq!(s.offer(0).name, "MEND");
    assert_eq!(s.offer(0).status, "UPGRADE");
    assert_eq!(s.credits, c - 85);
    s.buy(4);
    assert_eq!(s.perks, 0);
    assert_eq!(s.offer(1).status, "SLOTS FULL");
    let cost = s.offer(4).price;
    s.buy(4);
    assert_eq!(s.credits, c - 185 - cost);
    assert_eq!(s.offer(4).status, "MAX RANK");
    let left = s.credits;
    s.buy(4);
    s.buy(1);
    s.buy(3);
    assert_eq!(s.credits, left);
    s.health = 53;
    s.buy(3);
    s.buy(7);
    assert_eq!((s.health, s.barrier, s.credits), (78, 30, left - 185));
    s.shop.tab = 0;
    s.perks = 0x7f;
    s.shop.rolls += 1;
    s.deal();
    s.buy(0);
    assert_eq!(s.perks.count_ones(), 8);
    for i in 0..2 {
        assert_eq!(s.offer(i).status, "SOLD");
    }
    s.barrier = 0;
    s.restock();
    s.buy(1);
    assert_eq!(s.barrier, 30);
    s.shop.tab = 3;
    assert_eq!(s.offer(7).status, "SOLD");
    assert_eq!(s.offer(3).status, "BUY");
    assert_eq!(s.offer(4).status, "MAX RANK");
}

#[test]
fn three_distinct_kills_pay_one_siphon_even_in_a_cascade() {
    let mut s = run();
    s.buy(2);
    s.credits = 0;
    s.health = 72;
    for b in &mut s.horde.bots[..3] {
        b.hp = 5;
        b.max_hp = 5;
    }
    let before = s.horde;
    for b in &mut s.horde.bots[..3] {
        b.hp = 0;
    }
    s.settle(&before);
    assert_eq!((s.kills, s.credits, s.health), (3, 18, 78));
    let after = s.horde;
    s.settle(&after);
    assert_eq!((s.kills, s.credits, s.health), (3, 18, 78));
}

#[test]
fn pacemaker_counts_horizontal_speed_not_intent_or_teleports() {
    let mut s = run();
    s.buy(1);
    s.health = 45;
    s.body.vx = 36.;
    let [x, y, _] = s.eye();
    for _ in 0..400 {
        s.advance_defense([x, y]);
        s.advance_defense([x - 0.1, y]);
        s.advance_defense([x + 55., y - 10.]);
    }
    assert_eq!((s.health, s.defense.distance), (45, 0.));
    for _ in 0..119 {
        s.advance_defense([x, y + 0.25]);
    }
    assert_eq!(s.health, 45);
    s.advance_defense([x, y - 0.5]);
    assert_eq!((s.health, s.defense.distance), (48, 0.25));
    s.buy(1);
    for _ in 0..119 {
        s.advance_defense([x - 0.25, y]);
    }
    assert_eq!((s.health, s.defense.distance), (53, 0.));
}

#[test]
fn backfeed_rewards_only_accepted_casts_and_respects_the_cap() {
    let mut s = run();
    s.buy(5);
    assert_eq!((s.credits, s.defense.count()), (2000, 0));
    assert_eq!(s.shop.message(), "EQUIP A POWER FIRST");
    s.power = 1;
    s.power_tier[1] = 1;
    s.buy(5);
    for (cooldown, expected) in [(0, 12), (60, 12), (0, 24), (0, 30)] {
        s.deploy = cooldown;
        s.events = 0;
        crate::powers::tick(&mut s, true);
        s.advance_defense([s.body.x, s.body.y]);
        assert_eq!(s.barrier, expected);
    }
    s.buy(5);
    s.barrier = 0;
    s.events = 0;
    s.deploy = 0;
    crate::powers::tick(&mut s, true);
    s.advance_defense([s.body.x, s.body.y]);
    assert_eq!(s.barrier, 20);
}

#[test]
fn recovery_and_cooldowns_stop_in_every_noncombat_mode() {
    let mut s = run();
    s.buy(0);
    s.buy(6);
    s.health = 49;
    s.take_damage(15);
    advance(&mut s, 239);
    let saved = s.defense;
    for mode in 0..5 {
        let mut test = s;
        match mode {
            0 => test.choosing = true,
            1 => test.map = true,
            2 => test.paused = true,
            3 => test.gate = 1,
            _ => test.health = 0,
        }
        let stats = (test.health, test.barrier);
        advance(&mut test, 62);
        assert_eq!(test.defense, saved, "mode {mode}");
        assert_eq!((test.health, test.barrier), stats);
    }
    advance(&mut s, 21);
    assert_eq!((s.health, s.defense.cooldown), (35, 1540));
}

#[test]
fn upgraded_failsafe_never_triggers_on_a_shield_only_hit() {
    let mut s = run();
    s.buy(6);
    s.buy(6);
    s.health = 20;
    s.barrier = 8;
    s.take_damage(6);
    assert_eq!((s.defense.cooldown, s.barrier), (0, 2));
    advance(&mut s, 12);
    s.take_damage(5);
    assert_eq!((s.health, s.defense.cooldown, s.barrier), (17, 1200, 30));
}

#[test]
fn a_ko_cannot_revive_a_dead_player_or_farm_a_heal_above_max_hp() {
    for (hp, expect) in [(0, 0), (95, 100), (50, 59)] {
        let mut s = run();
        s.buy(2);
        s.buy(2);
        s.health = hp;
        s.defense.kills = 2;
        s.siphon();
        assert_eq!(s.health, expect);
    }
}

#[test]
fn every_pair_has_two_upgrades_and_neither_mod_rerolls_nor_max_rank_refund_a_service() {
    for i in [0, 1, 2, 4, 5, 6] {
        for j in [0, 1, 2, 4, 5, 6] {
            if i == j {
                continue;
            }
            let mut s = run();
            s.power = 2;
            let start = s.level();
            s.health = 20;
            s.buy(3);
            for slot in [i, j, i, j] {
                let expected = s.credits - s.offer(slot).price;
                s.buy(slot);
                assert_eq!(s.credits, expected);
            }
            assert_eq!((s.level(), s.defense.count()), (start + 4, 2));
            let stock = s.credits;
            let installed = s.defense;
            s.shop.tab = 0;
            s.deal();
            s.shop.tab = 3;
            for slot in 0..7 {
                s.buy(slot);
            }
            assert_eq!((s.health, s.credits, s.defense), (45, stock, installed));
        }
    }
}

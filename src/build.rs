//! Run currency, equipment and one shared counter for all mods.
use crate::{
    arsenal::{CARDS, KEYS, NAMES, PRICES, TRAITS},
    State,
};
use exact_game_core::{Data, Input, Player};

pub const POWERS: [&str; 4] = ["NONE", "GRAVITY BOMB", "FIRE BOMB", "STORM GRENADE"];
pub const PERKS: [(&str, &str); 18] = [
    ("AIR STEP", "Jump a second time in midair."),
    ("REAPER", "Heal 2 HP per kill above 8 m/s."),
    ("REDLINE", "Move 20% faster on foot."),
    ("STATIC DASH", "Dodge to zap nearby foes."),
    ("KINETIC GUARD", "Dodging shields 8 HP for 1s."),
    ("SHOCK LANDING", "Hard landings blast nearby foes."),
    ("FROST TRAIL", "Slide to freeze nearby foes."),
    ("SLIPSTREAM", "Wall runs refresh your dodge."),
    ("CAPACITOR", "Power recharges 25% sooner."),
    ("SUPERNOVA", "Expand power radius by 35%."),
    ("AFTERSHOCK", "Powers echo a second blast."),
    ("RECYCLE", "Kills cut power cooldown by 0.5s."),
    ("OVERDRAFT", "Earn 5 extra CR per close kill."),
    ("SHATTER", "Frozen foes explode on death."),
    ("HOT SWAP", "Swap for a triple hit every 4s."),
    ("VOLT VAULT", "Grappling shocks nearby foes."),
    ("LAST STAND", "Survive one lethal hit at 35 HP."),
    ("BOUNTY", "Flawless rounds pay 40 extra CR."),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShopAction {
    Tab(u8),
    Pick(usize),
    Reroll,
    Close,
}

/// One rotating offer in each row. The other two stay put so players can
/// save for a particular trigger, or upgrade it after the next round.
pub const ROLLING: [usize; 3] = [0, 4, 8];
pub const MODULE_CARDS: [usize; 6] = [1, 3, 7, 2, 5, 6];
pub const REPAIR: usize = 9;
pub const RESERVE: usize = 10;

pub(crate) fn module_at(slot: usize) -> Option<usize> {
    MODULE_CARDS.iter().position(|&card| slot == card)
}

pub(crate) fn card_count(tab: u8) -> usize {
    match tab {
        0 => 9,
        1 => 8,
        _ => 3,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Shop {
    pub tab: u8,
    pub age: u32,
    pub cursor: [f32; 2],
    pub pointer: bool,
    pub(crate) block_fire: bool,
    pub sold: u8,
    supplies: u8,
    cards: [u8; 3],
    rolls: u32,
    feedback: u8,
    timer: u32,
}
impl Default for Shop {
    fn default() -> Self {
        Self {
            tab: 0,
            age: 0,
            cursor: [640., 450.],
            pointer: false,
            block_fire: false,
            sold: 0,
            supplies: 0,
            cards: [0, 3, 8],
            rolls: 0,
            feedback: 0,
            timer: 0,
        }
    }
}
impl Shop {
    pub fn message(&self) -> &'static str {
        if self.timer == 0 {
            return "";
        }
        [
            "",
            "NOT ENOUGH CR",
            "MOD INSTALLED",
            "EQUIPPED",
            "UPGRADED",
            "ALREADY OWNED",
            "NEW OFFERS",
            "SUPPLY CLAIMED",
            "SERVICE UNAVAILABLE",
            "SOLD OUT",
            "DEFENSE INSTALLED",
            "BOTH DEFENSE SLOTS FILLED",
            "EQUIP A POWER FIRST",
        ][self.feedback as usize]
    }
    fn notify(&mut self, n: u8) {
        self.feedback = n;
        self.timer = 84;
    }
}

pub struct Offer {
    pub id: usize,
    pub name: &'static str,
    pub detail: &'static str,
    pub tag: &'static str,
    pub status: &'static str,
    pub price: u32,
}

impl State {
    fn service(&self, i: usize) -> Offer {
        let (name, detail, price) = [
            ("PIT STOP", "Repair 25 missing HP.", 75),
            ("RESERVE", "Fill shield to 30.", 110),
            ("OVERCLOCK", "Next 3 powers recharge in half the time.", 130),
        ][i];
        let status = if self.shop.supplies & (1 << i) != 0 {
            "SOLD"
        } else {
            match i {
                0 if self.health == self.max_health() => "FULL HEALTH",
                1 if self.stored_shield() >= defense::SHIELD_CAP => "FULL SHIELD",
                2 if self.power == 0 => "EQUIP A POWER",
                2 if self.overclock > 0 => "ALREADY ACTIVE",
                _ => "BUY",
            }
        };
        Offer {
            id: PERKS.len() + i,
            name,
            detail,
            tag: "SERVICE",
            status,
            price,
        }
    }

    pub fn offer(&self, i: usize) -> Offer {
        if self.shop.tab == 0 {
            if let Some(id) = module_at(i) {
                return self.defense_offer(id);
            }
            if i >= REPAIR {
                return self.service(i - REPAIR);
            }
            let i = i / 4;
            if self.perks.count_ones() >= 8 {
                return self.service(i);
            }
            let id = self.shop.cards[i] as usize;
            let (name, detail) = PERKS[id];
            let tag = match id {
                0 | 2 | 7 => "MOBILITY",
                1 | 4 | 16 => "SURVIVAL",
                8..=11 => "POWER",
                12 | 17 => "CREDITS",
                _ => "COMBO",
            };
            let base = [
                75, 85, 65, 85, 95, 70, 65, 65, 80, 65, 95, 85, 65, 70, 65, 70, 95, 60,
            ][id];
            let status = if self.shop.sold & (1 << i) != 0 {
                "SOLD"
            } else {
                "BUY"
            };
            return Offer {
                id,
                name,
                detail,
                tag,
                price: base + self.perks.count_ones() * 15,
                status,
            };
        }
        let id = if self.shop.tab == 1 { CARDS[i] } else { i + 1 };
        let (name, detail, tag, rank, current, cost) = if self.shop.tab == 1 {
            (
                NAMES[id],
                TRAITS[id].1,
                TRAITS[id].0,
                self.tier[id],
                self.weapon,
                PRICES[id],
            )
        } else {
            (
                POWERS[id],
                [
                    "Pull enemies in, then implode.",
                    "Burn the area. KOs spread fire.",
                    "Lightning staggers up to six foes.",
                ][i],
                ["VORTEX", "INFERNO", "CHAIN"][i],
                self.power_tier[id],
                self.power,
                [100, 85, 95][i],
            )
        };
        let (status, price) = match rank {
            0 => ("BUY", cost),
            _ if current != id as u32 => ("EQUIP", 0),
            1 => ("UPGRADE", 180),
            2 => ("UPGRADE", 310),
            _ => ("EQUIPPED", 0),
        };
        Offer {
            id,
            name,
            detail,
            tag,
            status,
            price,
        }
    }
    pub fn reroll_price(&self) -> u32 {
        20 + self.shop.rolls.min(8) * 10
    }
    pub(crate) fn restock(&mut self) {
        self.shop.supplies = 0;
        self.shop.rolls = 0;
        self.deal();
    }
    fn deal(&mut self) {
        let mut state = self.seed
            ^ self.wave.wrapping_mul(0x9e3779b9)
            ^ self.shop.rolls.wrapping_mul(0xa511e9b3);
        let mut used = self.perks;
        if self.shop.rolls > 0 {
            for id in self.shop.cards {
                used |= 1 << id;
            }
        }
        // Include a traversal and a combat option when those pools still
        // contain unowned mods. The third is a wildcard.
        for i in 0..3 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let start = (state >> 8) as usize % PERKS.len();
            let pool = match i {
                0 => 0x00ff,
                1 => 0xef00,
                _ => u32::MAX,
            };
            let choices = if pool & !used & 0x3ffff != 0 {
                pool
            } else {
                u32::MAX
            };
            let id = (0..PERKS.len())
                .map(|j| (start + j) % PERKS.len())
                .find(|j| (choices & !used) & (1 << j) != 0)
                .unwrap();
            used |= 1 << id;
            self.shop.cards[i] = id as u8;
        }
        self.shop.sold = 0;
    }
}

impl State {
    fn pay(&mut self, price: u32) -> bool {
        if let Some(left) = self.credits.checked_sub(price) {
            self.credits = left;
            self.events |= 64;
            true
        } else {
            self.shop.notify(1);
            false
        }
    }
    fn buy(&mut self, i: usize) {
        let item = self.offer(i);
        let id = item.id;
        if self.shop.tab == 0 && module_at(i).is_some() {
            self.install_defense(item);
            return;
        }
        if self.shop.tab == 0 {
            if item.status != "BUY" {
                self.shop.notify(if item.status == "SOLD" { 9 } else { 8 });
                return;
            }
            if !self.pay(item.price) {
                return;
            }
            if id >= PERKS.len() {
                let service = id - PERKS.len();
                self.shop.supplies |= 1 << service;
                match service {
                    0 => self.heal(25),
                    1 => self.shield(defense::SHIELD_CAP),
                    _ => self.overclock = 3,
                }
                self.shop.notify(7);
            } else {
                self.shop.sold |= 1 << (i / 4);
                self.perks |= 1 << id;
                if id == 8 {
                    self.deploy = self.deploy * 3 / 4;
                }
                self.shop.notify(2);
            }
            return;
        }
        let weapon = self.shop.tab == 1;
        let (rank, current) = if weapon {
            (self.tier[id], self.weapon)
        } else {
            (self.power_tier[id], self.power)
        };
        if current == id as u32 && rank == 3 {
            self.shop.notify(5);
            return;
        }
        if !self.pay(item.price) {
            return;
        }
        let next = rank + u32::from(item.price > 0);
        if weapon {
            self.tier[id] = next;
            if self.weapon != id as u32 {
                self.inventory |= 1 << id;
                self.equip(id);
            }
        } else {
            self.power_tier[id] = next;
            self.power = id as u32;
        }
        self.shop
            .notify(if next > rank && rank > 0 { 4 } else { 3 });
    }
    // A captured mouse steers a virtual cursor on the same reference sheet
    // used by the HUD. Opening, browsing and closing never advance combat.
    pub(crate) fn shop_input(&mut self, input: &Input) -> bool {
        let c = input.player(Player(0));
        // A click that belongs to the sheet stays there until button-up.
        if self.choosing {
            self.shop.block_fire = c.held("fire");
        } else if !c.held("fire") || c.pressed("fire") {
            self.shop.block_fire = false;
        }
        if c.pressed("build") && self.gate == 0 {
            self.choosing = !self.choosing;
            self.shop.age = 0;
            self.shop.timer = 0;
            self.shop.pointer = false;
            self.shop.cursor = [640., 450.];
            return true;
        }
        if !self.choosing {
            return false;
        }
        self.shop.age = self.shop.age.saturating_add(1);
        self.shop.timer = self.shop.timer.saturating_sub(1);
        let [dx, dy] = c.axis("look");
        if dx != 0. || dy != 0. {
            self.shop.pointer = true;
            self.shop.cursor[0] = (self.shop.cursor[0] + dx * 440.).clamp(0., 1280.);
            self.shop.cursor[1] = (self.shop.cursor[1] - dy * 440.).clamp(0., 900.);
        }
        use ShopAction::*;
        let action = if c.pressed("next") {
            Some(Tab((self.shop.tab + 1) % 3))
        } else if c.pressed("dodge") {
            Some(Tab((self.shop.tab + 2) % 3))
        } else if c.pressed("cycle") {
            Some(Tab(if self.shop.tab == 0 { 2 } else { 0 }))
        } else if self.shop.tab == 0 && c.pressed("inspect") {
            Some(Pick(REPAIR))
        } else if self.shop.tab == 0 && c.pressed("gloves") {
            Some(Pick(RESERVE))
        } else if self.shop.tab == 0 && c.pressed("nine") {
            Some(Pick(8))
        } else if c.pressed("reload") {
            Some(Reroll)
        } else if c.pressed("fire") && self.shop.pointer {
            crate::hud::shop_hit(self.shop.cursor, self.shop.tab)
        } else {
            KEYS[..card_count(self.shop.tab).min(KEYS.len())]
                .iter()
                .position(|key| c.pressed(key))
                .map(Pick)
        };
        match action {
            Some(Tab(tab)) => {
                self.shop.tab = tab;
                self.shop.timer = 0;
            }
            Some(Pick(i)) => self.buy(i),
            Some(Reroll) if self.shop.tab == 0 && self.perks.count_ones() < 8 => {
                if self.pay(self.reroll_price()) {
                    self.shop.rolls = self.shop.rolls.saturating_add(1);
                    self.deal();
                    self.shop.notify(6);
                }
            }
            Some(Close) => self.choosing = false,
            _ => {}
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn service_labels_track_eligibility_and_only_charge_for_a_purchase() {
        let mut s = State::run(5, 0);
        s.perks = 0xff;
        s.credits = 500;
        s.barrier = 30;
        for (i, status) in ROLLING
            .into_iter()
            .zip(["FULL HEALTH", "FULL SHIELD", "EQUIP A POWER"])
        {
            assert_eq!(s.offer(i).status, status);
            s.buy(i);
            assert_eq!((s.shop.sold, s.credits), (0, 500));
        }
        s.health = 85;
        s.barrier = 10;
        s.power = 2;
        for i in ROLLING {
            assert_eq!(s.offer(i).status, "BUY");
            s.buy(i);
            assert_eq!(s.offer(i).status, "SOLD");
        }
        assert_eq!(
            (s.health, s.barrier, s.overclock, s.credits),
            (100, 30, 3, 185)
        );
        s.restock();
        assert_eq!(s.offer(8).status, "ALREADY ACTIVE");
        s.buy(8);
        assert_eq!(s.credits, 185);
    }

    #[test]
    fn repeated_purchases_cannot_refill_stock_or_reset_a_cast() {
        let mut s = State::run(5, 0);
        s.shop.tab = 1;
        s.buy(0);
        assert_eq!((s.credits, s.weapon, s.tier[1]), (10, 1, 1));
        s.ammo = 4;
        s.buy(0);
        assert_eq!(s.tier[1], 1);
        s.credits = 2400;
        for _ in 0..4 {
            s.buy(0);
        }
        assert_eq!((s.ammo, s.tier[1], s.credits), (4, 3, 1910));
        s.buy(2);
        s.buy(0);
        assert_eq!((s.ammo, s.weapon, s.credits), (4, 1, 1810));
        s.shop.tab = 2;
        s.buy(0);
        s.deploy = 210;
        s.buy(2);
        s.buy(0);
        assert_eq!((s.deploy, s.power, s.credits), (210, 1, 1615));
    }
    #[test]
    fn mods_are_distinct_and_rerolls_do_not_resell_installed_parts() {
        for seed in 1..50 {
            let mut s = State::run(seed, 0);
            s.credits = 5000;
            for slot in 0..8 {
                let cards = s.shop.cards;
                assert!(cards.iter().all(|id| !s.has(*id as usize)));
                assert!(cards[0] != cards[1] && cards[1] != cards[2] && cards[0] != cards[2]);
                s.buy(0);
                assert_eq!(s.perks.count_ones(), slot + 1);
                if slot == 7 {
                    break;
                }
                let cr = s.credits;
                s.buy(0);
                assert_eq!(s.credits, cr);
                s.shop.rolls += 1;
                s.deal();
                assert!(s.shop.cards.iter().all(|id| !cards.contains(id)));
            }
            s.health = 70;
            s.buy(0);
            s.buy(0);
            assert_eq!(s.health, 95);
            s.buy(4);
            assert_eq!(s.barrier, 30);
        }
    }
}

pub mod defense;
mod triggers;

#[cfg(test)]
mod arsenal_tests {
    use super::*;
    #[test]
    fn every_item_including_the_starter_has_two_paid_upgrades() {
        for slot in 0..8 {
            let mut s = State::run(1, 0);
            s.shop.tab = 1;
            s.credits = 2000;
            let id = (slot + 1) % 8;
            if id != 0 {
                s.buy(slot);
            }
            assert_eq!((s.weapon as usize, s.tier[id]), (id, 1));
            let initial = s.credits;
            for _ in 0..3 {
                s.buy(slot);
            }
            assert_eq!((s.credits, s.tier[id]), (initial - 490, 3));
            assert_eq!(s.offer(slot).status, "EQUIPPED");
        }
    }
}

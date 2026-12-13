//! Two dedicated defensive slots. Healing, stored shield and temporary
//! dodge guard are distinct so their triggers can safely share a frame.
use super::Offer;
use crate::State;
use exact_game_core::Data;

pub const SHIELD_CAP: u32 = 30;
pub const SLOTS: u32 = 2;
pub const MEND: usize = 0;
pub const PACEMAKER: usize = 1;
pub const SIPHON: usize = 2;
pub const DYNAMO: usize = 3;
pub const BACKFEED: usize = 4;
pub const FAILSAFE: usize = 5;

pub struct Module {
    pub name: &'static str,
    pub trigger: &'static str,
    pub effect: [&'static str; 2],
    cost: u32,
}

pub const MODULES: [Module; 6] = [
    Module {
        name: "MEND",
        trigger: "Avoid hits for 4s",
        effect: ["Heal 3 HP/s to 70 HP.", "Heal 5 HP/s to 85 HP."],
        cost: 85,
    },
    Module {
        name: "PACEMAKER",
        trigger: "Run 30 m above 9 m/s",
        effect: ["Heal 3 HP.", "Heal 5 HP."],
        cost: 90,
    },
    Module {
        name: "SIPHON",
        trigger: "Every third kill",
        effect: ["Heal 6 HP.", "Heal 9 HP."],
        cost: 95,
    },
    Module {
        name: "DYNAMO",
        trigger: "Avoid hits for 3s",
        effect: ["+4 shield/s up to 18.", "+6 shield/s up to 26."],
        cost: 100,
    },
    Module {
        name: "BACKFEED",
        trigger: "Cast a power",
        effect: ["Gain 12 shield.", "Gain 20 shield."],
        cost: 85,
    },
    Module {
        name: "FAILSAFE",
        trigger: "Hit leaves 1-35 HP",
        effect: ["+22 shield. 30s cooldown.", "+30 shield. 20s cooldown."],
        cost: 95,
    },
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Defense {
    pub rank: [u8; MODULES.len()],
    pub(crate) guard_hp: u32,
    pub(crate) guard_time: u32,
    pub(crate) quiet: u32,
    pub(crate) distance: f32,
    pub(crate) kills: u8,
    pub(crate) cooldown: u32,
    pub(crate) healing: u8,
    pub(crate) charging: u8,
}

impl Defense {
    pub(crate) fn heal_cap(&self) -> u32 {
        if self.rank[MEND] == 1 {
            70
        } else {
            85
        }
    }
    pub(crate) fn shield_cap(&self) -> u32 {
        if self.rank[DYNAMO] == 1 {
            18
        } else {
            26
        }
    }
    pub(crate) fn failsafe_delay(&self) -> u32 {
        if self.rank[FAILSAFE] == 1 {
            1800
        } else {
            1200
        }
    }

    pub fn count(&self) -> u32 {
        self.rank.iter().filter(|&&n| n != 0).count() as u32
    }

    pub fn active(&self) -> impl Iterator<Item = usize> + '_ {
        (0..MODULES.len()).filter(|&i| self.rank[i] != 0)
    }
}

impl State {
    pub(super) fn defense_offer(&self, slot: usize) -> Offer {
        // One row for health, one for shield. The last card in each
        // row shares stock with the late-game service desk.
        let id = match slot {
            3 => return self.service(0),
            7 => return self.service(1),
            0..=2 => slot,
            _ => slot - 1,
        };
        let module = &MODULES[id];
        let rank = self.defense.rank[id];
        let (status, price) = match rank {
            2 => ("MAX RANK", 0),
            1 => ("UPGRADE", module.cost + 100),
            _ if self.defense.count() >= SLOTS => ("SLOTS FULL", 0),
            _ if id == BACKFEED && self.power == 0 => ("EQUIP A POWER", module.cost),
            _ => ("INSTALL", module.cost),
        };
        Offer {
            id,
            name: module.name,
            tag: module.trigger,
            detail: module.effect[rank.min(1) as usize],
            status,
            price,
        }
    }

    pub(super) fn install_defense(&mut self, item: Offer) {
        if !matches!(item.status, "INSTALL" | "UPGRADE") {
            self.shop.notify(match item.status {
                "MAX RANK" => 5,
                "SLOTS FULL" => 11,
                _ => 12,
            });
            return;
        }
        if !self.pay(item.price) {
            return;
        }
        let id = item.id;
        self.defense.rank[id] += 1;
        let first = self.defense.rank[id] == 1;
        if id == DYNAMO && first {
            self.shield(18u32.saturating_sub(self.stored_shield()));
        }
        self.shop.notify(if first { 10 } else { 4 });
    }

    pub fn stored_shield(&self) -> u32 {
        self.barrier - self.defense.guard_hp
    }

    pub(super) fn shield(&mut self, amount: u32) {
        let gain = amount.min(SHIELD_CAP - self.stored_shield());
        if gain > 0 {
            self.barrier += gain;
            self.defense.charging = 25;
        }
    }

    pub(crate) fn heal(&mut self, amount: u32) {
        if self.health > 0 && self.health < self.max_health() && amount > 0 {
            self.health = (self.health + amount).min(self.max_health());
            self.defense.healing = 25;
        }
    }

    pub(super) fn absorb(&mut self, hit: u32) -> u32 {
        self.defense.quiet = 0;
        let loss = hit.saturating_sub(self.barrier);
        self.defense.guard_hp = self.defense.guard_hp.saturating_sub(hit);
        self.barrier = self.barrier.saturating_sub(hit);
        loss
    }

    pub(super) fn emergency_shield(&mut self) {
        let rank = self.defense.rank[FAILSAFE];
        if rank > 0 && self.defense.cooldown == 0 && (1..=35).contains(&self.health) {
            self.defense.cooldown = self.defense.failsafe_delay();
            self.shield(if rank == 1 { 22 } else { 30 });
        }
    }

    pub(super) fn siphon(&mut self) {
        let rank = self.defense.rank[SIPHON];
        if rank > 0 && self.health > 0 {
            self.defense.kills += 1;
            if self.defense.kills == 3 {
                self.defense.kills = 0;
                self.heal(if rank == 1 { 6 } else { 9 });
            }
        }
    }

    // Count only live play. A shielded hit interrupts both timers, while a
    // successful dodge, the shop and the Court camera do not change them.
    pub(crate) fn advance_defense(&mut self, previous: [f32; 2]) {
        let rank = self.defense.rank;
        self.defense.healing = self.defense.healing.saturating_sub(1);
        self.defense.charging = self.defense.charging.saturating_sub(1);
        self.defense.cooldown = self.defense.cooldown.saturating_sub(1);
        if rank[MEND] > 0 || rank[DYNAMO] > 0 {
            let quiet = self.defense.quiet + 1;
            // Both recovery rates repeat on whole seconds.
            self.defense.quiet = if quiet == 300 { 240 } else { quiet };
            if rank[MEND] > 0 && quiet > 240 {
                let cap = self.defense.heal_cap();
                let period = if rank[MEND] == 1 { 20 } else { 12 };
                if self.health < cap && quiet.is_multiple_of(period) {
                    self.heal(1);
                }
            }
            if rank[DYNAMO] > 0 && quiet > 180 {
                let cap = self.defense.shield_cap();
                let period = if rank[DYNAMO] == 1 { 15 } else { 10 };
                if self.stored_shield() < cap && quiet.is_multiple_of(period) {
                    self.shield(1);
                }
            }
        }
        if rank[PACEMAKER] > 0 {
            // Measure real horizontal travel, not requested speed. Neither
            // pushing on a wall nor a Court teleport earns any progress.
            let step = self.distance(previous);
            if step > 9. / 60. && step <= 1.5 {
                self.defense.distance += step;
                if self.defense.distance >= 30. {
                    self.defense.distance -= 30.;
                    self.heal(if rank[PACEMAKER] == 1 { 3 } else { 5 });
                }
            }
        }
        if rank[BACKFEED] > 0 && self.events & (1 << 19) != 0 {
            self.shield(if rank[BACKFEED] == 1 { 12 } else { 20 });
        }
    }

    pub(super) fn tick_guard(&mut self) {
        if self.has(4) && self.events & 2 != 0 {
            self.barrier = self.stored_shield() + 8;
            self.defense.guard_hp = 8;
            self.defense.guard_time = 60;
        } else if self.defense.guard_time > 0 {
            self.defense.guard_time -= 1;
            if self.defense.guard_time == 0 {
                self.barrier = self.stored_shield();
                self.defense.guard_hp = 0;
            }
        }
    }
}

#[cfg(test)]
mod tests;

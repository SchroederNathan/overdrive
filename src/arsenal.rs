//! The shop, rigs and simulation share the same eight slots. The three
//! elemental items keep their original order for existing keyboard runs.
use crate::State;

pub const NAMES: [&str; 8] = [
    "YELLOWJACKET",
    "ARC COMET",
    "SOLAR FLARE",
    "VOID PRISM",
    "SIDEWINDER",
    "WILDFIRE",
    "FANG",
    "BREACHER-12",
];
pub const STOCK: [u32; 8] = [24, 16, 10, 8, 12, 4, 0, 6];
pub const FANG: usize = 6;
pub const CARDS: [usize; 8] = [1, 2, 3, 4, 5, 6, 7, 0];
pub const KEYS: [&str; 8] = [
    "one", "two", "three", "four", "five", "six", "seven", "eight",
];
pub const PRICES: [u32; 8] = [0, 90, 95, 100, 65, 85, 60, 100];
pub const TRAITS: [(&str, &str); 8] = [
    ("RUSH", "Rapid fire. Keep moving for bonus hits."),
    ("ARC", "Chain lightning across three foes."),
    ("FLARE", "Scorch a group on impact."),
    ("FROST", "Freeze a line of machines."),
    ("PULSE", "Every third shot echoes twice."),
    ("EMBER", "Ignite a wide fan of enemies."),
    ("BLADE", "Sweep nearby foes. No ammo needed."),
    ("QUAKE", "Shatter a cluster with a shock burst."),
];
pub const UPGRADES: [[&str; 2]; 8] = [
    ["+8 CAPACITY", "DOUBLE RUSH BONUS"],
    ["+4 CAPACITY", "LONGER CHAIN REACH"],
    ["LARGER ERUPTION", "WIDER FIRESTORM"],
    ["PIERCE 3 TARGETS", "PIERCE 4 TARGETS"],
    ["+6 CAPACITY", "ECHO EVERY 2ND SHOT"],
    ["+2 CAPACITY", "WIDER FLAME FAN"],
    ["LONGER SWEEP", "FASTER SLASH"],
    ["+2 CAPACITY", "BIGGER SHOCKWAVE"],
];

impl State {
    pub fn capacity(&self) -> u32 {
        let i = self.weapon as usize;
        STOCK[i]
            + if self.tier[i] >= 2 {
                [8, 4, 0, 0, 6, 2, 0, 2][i]
            } else {
                0
            }
    }
    pub fn fire_period(&self) -> u32 {
        let i = self.weapon as usize;
        if i == FANG && self.tier[i] == 3 {
            return 13;
        }
        [7, 6, 15, 25, 13, 23, 18, 32][i]
    }
    pub fn reload_duration(&self) -> u32 {
        [104, 92, 115, 108, 66, 83, 0, 126][self.weapon as usize]
    }
    pub fn low_ammo(&self) -> bool {
        self.reload == 0 && self.weapon as usize != FANG && self.ammo * 4 <= self.capacity()
    }
    pub(crate) fn pigment(&self) -> u8 {
        [0, 1, 2, 3, 2, 2, 1, 0][self.weapon as usize]
    }
}

//! One ordering for the offline packer and the runtime mixer.
pub const SHOT: &str = "shot";
pub const HIT: &str = "hit";
pub const AMBIENT: &str = "ambient";

// Entries follow the event bits from least to most significant.
pub const CUES: [&str; 32] = [
    "jump",
    "dodge",
    "land",
    "splash",
    "grapple",
    "slide",
    "loot",
    "level",
    "break",
    "hurt",
    "relay",
    "deploy",
    "win",
    "enemy",
    "step",
    "arc",
    "solar",
    "void",
    "gate",
    "cast",
    "implosion",
    "eruption",
    "thunder",
    "vortex",
    "overslop",
    "sidewinder",
    "wildfire",
    "fang",
    "breacher",
    "goliath",
    "breaker",
    "incoming",
];

const TITANS: [&str; 12] = [
    "pistons", "seismic", "grind", "rift", "reentry", "starfall", "vacuum", "crush", "choir",
    "sweep", "verdict", "decree",
];

macro_rules! parts {
    ($prefix:literal) => {
        &[
            concat!($prefix, "out"),
            concat!($prefix, "in"),
            concat!($prefix, "ready"),
        ]
    };
}

pub const RELOADS: [&[&str]; 8] = [
    parts!(""),
    parts!("arc-"),
    parts!("solar-"),
    parts!("void-"),
    parts!("sidewinder-"),
    parts!("wildfire-"),
    &[], // Fang
    parts!("breacher-"),
];

pub fn names() -> impl Iterator<Item = &'static str> {
    [
        SHOT, HIT, "fall", "blackout", "updraft", "sleeve", "knock", "bell", AMBIENT,
    ]
    .into_iter()
    .chain(CUES)
    .chain(TITANS)
    .chain(RELOADS.into_iter().flatten().copied())
}

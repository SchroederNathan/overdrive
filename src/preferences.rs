//! Saved presentation and input preferences shared by both hosts. A web
//! update is one atomic message on resume, never a stream of slider events.
use crate::State;
use exact_game_core::{Data, Input, Player, Publication};

pub const OPTIONS: Publication<Preferences> = Publication::named("preferences");
pub const PICTURE: Publication<Picture> = Publication::named("picture");

/// Web scene budget, independent of the current run and the player's controls.
#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Picture {
    pub scale: u8,
    pub adaptive: u8,
    /// Direct lighting, filtered shadows and atmospheric scattering.
    pub lighting: u8,
    /// One, two or four overlapping layers of clouds.
    pub sky: u8,
    /// Characters only, nearby objects or the full scene.
    pub ink: u8,
    pub textures: u8,
    pub smoothing: u8,
}

impl Picture {
    pub(crate) fn read(msg: &exact_game_core::Inbound) -> Option<Self> {
        // Earlier recordings only carried the dynamic resolution budget.
        let mut p = if let [scale, adaptive] = *msg.payload {
            Self {
                scale,
                adaptive,
                ..Self::default()
            }
        } else {
            msg.value::<Self>().ok()?
        };
        p.scale = p.scale.clamp(45, 100);
        p.adaptive = p.adaptive.min(1);
        p.lighting = p.lighting.min(2);
        p.sky = p.sky.min(2);
        p.ink = p.ink.min(2);
        p.textures = p.textures.min(1);
        p.smoothing = p.smoothing.min(1);
        Some(p)
    }

    pub(crate) fn ink_distance(self) -> f32 {
        [0., 52., 112.][usize::from(self.ink)]
    }
}

impl Default for Picture {
    fn default() -> Self {
        Self {
            scale: 100,
            adaptive: 0,
            lighting: 2,
            sky: 2,
            ink: 2,
            textures: 1,
            smoothing: 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Data)]
pub struct Preferences {
    pub fov: u8,
    pub detail: u8,
    pub shadows: u8,
    pub motion: u8,
    pub sensitivity: u8,
    pub invert: u8,
    pub music: u8,
    pub hook: u8,
    pub master: u8,
    pub muted: u8,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            fov: 78,
            detail: 1,
            shadows: 1,
            motion: 100,
            sensitivity: 100,
            invert: 0,
            music: 100,
            hook: 0,
            master: 100,
            muted: 0,
        }
    }
}

impl Preferences {
    /// Exact's listener gain is measured in thousandths.
    pub fn master_level(&self) -> u16 {
        if self.muted != 0 {
            0
        } else {
            u16::from(self.master) * 10
        }
    }

    pub fn volume(&self) -> f32 {
        f32::from(self.master_level()) / 1000.
    }

    pub(crate) fn rows(&self) -> [(&'static str, u8, u8, u8, u8); 10] {
        [
            ("VERTICAL FOV", self.fov, 60, 96, 2),
            ("VIEW DISTANCE", self.detail, 0, 2, 1),
            ("CONTACT SHADOWS", self.shadows, 0, 1, 1),
            ("CAMERA MOTION", self.motion, 0, 100, 10),
            ("LOOK SPEED", self.sensitivity, 25, 200, 5),
            ("INVERT Y", self.invert, 0, 1, 1),
            ("MASTER VOLUME", self.master, 0, 100, 5),
            ("MUTE ALL", self.muted, 0, 1, 1),
            ("MUSIC", self.music, 0, 100, 5),
            ("GRAPPLE KEY", self.hook, 0, 2, 1),
        ]
    }

    pub(crate) fn adjust(&mut self, row: usize, sign: i16) {
        let (_, value, min, max, step) = self.rows()[row];
        let field = match row {
            0 => &mut self.fov,
            1 => &mut self.detail,
            2 => &mut self.shadows,
            3 => &mut self.motion,
            4 => &mut self.sensitivity,
            5 => &mut self.invert,
            6 => &mut self.master,
            7 => &mut self.muted,
            8 => &mut self.music,
            _ => &mut self.hook,
        };
        *field = (i16::from(value) + sign * i16::from(step)).clamp(min.into(), max.into()) as u8;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct OptionsMenu {
    pub open: bool,
    pub selected: u8,
    repeat: u8,
}

impl State {
    pub(crate) fn preferences_input(&mut self, input: &Input) {
        for msg in input.messages().iter().filter(|m| m.topic == "preferences") {
            if let Ok(mut settings) = msg.value::<Preferences>() {
                for row in 0..settings.rows().len() {
                    settings.adjust(row, 0);
                }
                self.prefs = settings;
            }
        }
        if !self.paused {
            self.options = OptionsMenu::default();
            return;
        }
        let c = input.player(Player(0));
        if c.pressed("options") {
            self.options.open = !self.options.open;
            self.options.repeat = 0;
            return;
        }
        if !self.options.open {
            return;
        }
        if c.pressed("reload") {
            self.prefs = Preferences::default();
            return;
        }
        let [x, y] = c.axis("move");
        let dir = |a: f32| i16::from(a > 0.4) - i16::from(a < -0.4);
        let (dx, dy) = (dir(x), dir(y));
        if dx == 0 && dy == 0 {
            self.options.repeat = 0;
        } else if self.options.repeat > 0 {
            self.options.repeat -= 1;
            return;
        } else {
            self.options.repeat = 8;
        }
        let row = &mut self.runner.options.selected;
        *row = (i16::from(*row) - dy).rem_euclid(self.runner.prefs.rows().len() as i16) as u8;
        let delta = dx + i16::from(c.pressed("more")) - i16::from(c.pressed("less"));
        self.runner.prefs.adjust(*row as usize, delta.signum());
    }
}

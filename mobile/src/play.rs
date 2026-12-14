//! Single owner of the Exact3 session, on the rendering thread. A display
//! callback drives zero or more 60 Hz simulation ticks and one presentation.
use exact_game_audio::{Batch, Mixer, Rendered};
use exact_game_session::{
    core::{InputEvent, Player, ViewId},
    Origin, Session,
};
use exact_game_sound::Sound;
use exact_gpu_device::Frame;
use game::{
    handheld::{Controls, Phase},
    preferences::Preferences,
    State,
};
use std::sync::Arc;

pub const VIEW: ViewId = ViewId(0);
pub const RATE: u32 = 48_000;

/// Frames that may be retained by the compositor while the mixer keeps
/// advancing. The live world and animated shop always request a fresh frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Still {
    Paused(bool, Preferences),
    Map,
    Ending(u32),
}

pub struct Play {
    session: Session,
    pad: Controls,
    sound: Sound,
    mixer: Mixer,
    batch: Batch,
    rendered: Rendered,
}

impl Play {
    pub fn new(entry: u32, size: [u32; 2], prefs: Preferences) -> Result<Self, String> {
        let mut pad = Controls::new();
        pad.resize(size[0] as f32, size[1] as f32, [0.; 4]);
        pad.preferences(prefs);
        let mut session = Session::new(1, 0);
        let args = game::Args {
            entry,
            ..Default::default()
        };
        session.make(|| {
            Ok(Origin::native::<game::TheGame>(
                game::IDENTITY,
                args,
                game::SEED,
                Arc::new(pad.producers()),
            ))
        })?;
        session.attach(VIEW, size.map(|n| n as f32), 1.)?;
        session.advance(0)?;
        let bank = game::audio::sounds();
        let mut sound = Sound::new(&bank, session.reader());
        sound.open(RATE);
        Ok(Self {
            session,
            pad,
            sound,
            mixer: Mixer::new(RATE, &bank),
            batch: Batch::default(),
            rendered: Rendered::default(),
        })
    }

    pub fn resize(
        &mut self,
        size: [u32; 2],
        points: [f32; 2],
        safe: [f32; 4],
    ) -> Result<(), String> {
        self.pad.resize(points[0], points[1], safe);
        self.session.resize(VIEW, size.map(|n| n as f32), 1.)?;
        self.session.advance(0)?;
        Ok(())
    }

    pub fn state(&self) -> State {
        *self
            .session
            .sim()
            .expect("live world")
            .world()
            .resource::<State>()
    }

    pub fn still(&self) -> Option<Still> {
        let s = self
            .session
            .sim()
            .expect("live world")
            .world()
            .resource::<State>();
        if s.health == 0 {
            Some(Still::Ending(s.hurt))
        } else if s.map {
            Some(Still::Map)
        } else if s.paused {
            Some(Still::Paused(s.options.open, s.prefs))
        } else {
            None
        }
    }

    pub fn started(&self) -> bool {
        self.pad.started()
    }
    pub fn touch(&mut self, id: u64, phase: Phase, at: [f32; 2]) {
        self.pad.touch(&self.state(), id, phase, at);
    }
    pub fn back(&mut self) {
        self.pad.back(&self.state());
    }
    pub fn suspend(&mut self) {
        self.pad.suspend(&self.state());
    }

    /// The title owns tick zero. The wave timer starts on Play.
    pub fn tick(&mut self) -> Result<&[f32], String> {
        let (samples, level) = self.mix_tick()?;
        apply_volume(samples, level);
        Ok(samples)
    }

    // A device can have several ticks queued. Keep them at full level
    // until its callback so even the oldest samples use the latest volume.
    pub(crate) fn mix_tick(&mut self) -> Result<(&mut [f32], f32), String> {
        if !self.started() {
            return Ok((&mut [], 0.));
        }
        let at = self.session.next_tick().unwrap();
        for kind in self.pad.inputs(&self.state()) {
            self.session.input(InputEvent {
                at,
                player: Player(0),
                kind,
            })?;
        }
        self.session.advance(1)?;
        self.session
            .take(&self.sound.reader().clone(), &mut |sim, unread| {
                self.sound.take(sim, unread)
            })?;
        exact_game_audio::decode_into(&self.sound.output, &mut self.batch)
            .map_err(|e| format!("Audio delivery failed ({e:?}). fix: rebuild the native game"))?;
        self.mixer.push(&self.batch).map_err(|e| format!("{e:?}"))?;
        let end = self.session.next_tick().unwrap();
        self.mixer
            .render(at..end, 60, &mut self.rendered)
            .map_err(|e| format!("{e:?}"))?;
        let level = self
            .session
            .sim()
            .unwrap()
            .world()
            .resource::<State>()
            .prefs
            .volume();
        Ok((&mut self.rendered.samples, level))
    }

    pub fn frame(&mut self) -> Result<Frame, String> {
        Ok(self.session.frame(VIEW, 1.)?.0)
    }
}

pub(crate) fn apply_volume(samples: &mut [f32], level: f32) {
    if level == 0. {
        samples.fill(0.);
    } else if level != 1. {
        for sample in samples {
            *sample *= level;
        }
    }
}

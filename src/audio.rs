//! Transient cues follow simulation ticks. Wind and the score persist across draws.

mod arsenal;
mod cues;
mod score;

use cues::{AMBIENT, CUES, HIT, SHOT};
use exact_game_audio::{play, Audio, Gain, Pitch, Samples, SoundId, Source, Voice};
use exact_game_core::{Present, Registration, World};

const BANK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/cues"));

fn unpack<'a>(data: &mut &'a [u8]) -> (u32, impl ExactSizeIterator<Item = i16> + 'a) {
    let rate = u32::from_le_bytes(data.split_off(..4).unwrap().try_into().unwrap());
    let frames = u32::from_le_bytes(data.split_off(..4).unwrap().try_into().unwrap()) as usize;
    let lo = data.split_off(..frames).unwrap();
    let hi = data.split_off(..frames).unwrap();
    // Undo build.rs's three differences in the same 16-bit ring. Expand
    // straight into the mixer bank, once at startup, before any playback.
    let mut sums = [0i16; 3];
    let pcm = lo.iter().zip(hi).map(move |(&l, &h)| {
        let bits = u16::from_le_bytes([l, h]);
        let mut delta = (bits >> 1) as i16 ^ -((bits & 1) as i16);
        for sum in &mut sums {
            *sum = sum.wrapping_add(delta);
            delta = *sum;
        }
        delta
    });
    (rate, pcm)
}

pub fn sounds() -> Audio {
    let mut data = BANK;
    let mut bank = Audio::new();
    for name in cues::names() {
        let (rate, samples) = unpack(&mut data);
        // Reserve 2 dB for the music when several effects land on the same beat.
        let pcm: Vec<_> = samples.map(|v| (i32::from(v) * 4 / 5) as i16).collect();
        bank = bank.sound(name, Source::Samples(Samples::mono(rate, pcm)));
    }
    score::register(bank)
}

#[test]
fn packed_cues_recover_every_original_mono_sample_at_the_authored_rate() {
    let mut data = BANK;
    let mut seen = std::collections::HashSet::new();
    for name in cues::names() {
        assert!(seen.insert(name), "duplicate cue {name}");
        let wav =
            std::fs::read(format!("{}/sound/{name}.wav", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let (rate, samples) = unpack(&mut data);
        assert_eq!(rate.to_le_bytes(), wav[24..28], "rate for {name}");
        assert_eq!(samples.len() * 2, wav.len() - 44, "length of {name}");
        for (i, (actual, expected)) in samples.zip(wav[44..].chunks_exact(2)).enumerate() {
            assert_eq!(actual.to_le_bytes(), expected, "{name} frame {i}");
        }
    }
    assert!(data.is_empty());
}

pub fn register(reg: Registration) -> Registration {
    reg.list(exact_game_audio::list())
}

/// This is the authored mix. Each host applies the listener's master volume
/// once to the final signal so changing it also affects queued samples.
pub(crate) struct Mix<'w> {
    world: &'w World,
}
impl<'w> Mix<'w> {
    pub(crate) fn new(world: &'w World) -> Self {
        Self { world }
    }
    fn play(&self, sound: &str, gain: f32, pitch: f32) {
        play(self.world, SoundId::named(sound))
            .gain(Gain::new(gain))
            .pitch(Pitch::new(pitch));
    }

    /// Death advances only the fall clock. A quick restart cancels the second impact.
    pub(crate) fn fall(&self, age: u32) {
        let name = match age {
            0 => "fall",
            crate::sim::FALL_IMPACT => "blackout",
            _ => return,
        };
        self.play(name, 1., 1.);
    }

    pub(crate) fn tick(&self, shot: bool, hit: bool, previous: u32, s: &crate::State) {
        if shot {
            self.play(SHOT, 1., 1.);
        }
        if hit {
            self.play(HIT, 1., 1.);
        }
        if s.punch == 1 {
            self.play("sleeve", 1., 1.);
        } else if s.punch == crate::punch::CONTACT && s.hit_age == 0 {
            self.play("knock", 1., 1.);
        }
        arsenal::contacts(self, previous, s);
        if s.body.at_crest() {
            self.play("bell", 1., 1.);
        }
        if let Some((name, speed)) = s.horde.titan_cue() {
            self.play(name, 1., speed);
        }
    }

    /// Play at most one of each event per tick, even during a chain reaction.
    pub(crate) fn events(&self, code: u32, mode: &str) {
        if code == 0 {
            return;
        }
        let headroom = 1.0 / exact_game_core::math::sqrt(code.count_ones() as f32);
        // Keep chimes on pitch and the gate on time. Vary footsteps slightly so
        // an extended run or a burst retains natural changes in timing and tone.
        let variation =
            ((self.world.tick().0.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 56) as f32 - 128.) / 2048.;
        for (bit, &name) in CUES.iter().enumerate() {
            if code & (1 << bit) == 0 {
                continue;
            }
            let (sound, gain, rate) = match (name, mode) {
                ("jump", "UPDRAFT") => ("updraft", 1.0, 1.0 + 0.38 * variation),
                ("step", "WADE") => ("splash", 0.61, 1.26 + variation),
                ("step", "WALK") => (name, 0.67, 0.94 + variation),
                ("step", "WALL RUN" | "TAC SPRINT") => (name, 1.0, 1.10 + variation),
                (
                    "loot" | "relay" | "level" | "win" | "gate" | "overslop" | "goliath"
                    | "breaker" | "incoming",
                    _,
                ) => (name, 1.0, 1.0),
                ("arc" | "solar" | "void" | "sidewinder" | "wildfire" | "breacher", _) => {
                    (name, 1.0, 1.0 + variation * 0.45)
                }
                _ => (name, 1.0, 1.0 + variation),
            };
            self.play(sound, gain * headroom, rate);
        }
    }
}

pub fn present(p: &mut Present, s: &crate::State) {
    p.global(|out| {
        let wind = if s.health == 0 {
            1. - s.hurt.min(18) as f32 / 18.
        } else {
            1.
        };
        out.instance(AMBIENT)
            .look(Voice::new(SoundId::named(AMBIENT)).gain(wind));
        for (name, gain) in score::parts(s) {
            out.instance(name)
                .look(Voice::new(SoundId::named(name)).gain(gain));
        }
    });
}

/// The active cast carries its original element across shop swaps. Only the
/// first live frame of a gravity field starts its long inward sweep.
pub(crate) fn cues(s: &crate::State, advanced: bool) -> u32 {
    let mut bits = s.events;
    if bits & (1 << 20) != 0 {
        bits &= !(1 << 20);
        bits |= 1 << (19 + s.cast.kind);
    }
    if advanced && s.cast.kind == 1 && s.cast.impact == 1 {
        bits |= 1 << 23;
    }
    // The Court has its own score. Outside, land on the titan's first stomp.
    if advanced && s.round_age == 16 && s.wait == 0 && s.gate == 0 {
        let leader = &s.horde.bots[0];
        if leader.hp > 0 {
            bits |= match leader.kind {
                12 => 1 << 29,
                13 => 1 << 30,
                _ => 0,
            };
        }
    }
    bits
}

#[cfg(test)]
mod tests {
    use super::*;
    use exact_game_audio::{Commands, Mixer, Rendered, Stream};
    use exact_game_core::{Data, Delivery, Game, Identity, Input, Policy, Read, Settings, Sim};

    #[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
    struct Audition {
        flags: u32,
        wade: bool,
        combat: bool,
    }

    impl Game for Audition {
        type Args = Self;

        fn registration() -> Registration {
            register(Registration::new().hz(60))
        }

        fn setup(_: &mut World, _: &Self) {}

        fn tick(w: &mut World, _: &Input, args: &Self) {
            if w.tick().0 == 0 || (args.combat && w.tick().0.is_multiple_of(7)) {
                if args.combat {
                    Mix::new(w).tick(true, true, 0, &crate::State::default());
                }
                Mix::new(w).events(args.flags, if args.wade { "WADE" } else { "SPRINT" });
            }
        }

        fn present(_: &Read, _: &mut Present, _: &Settings) {}
    }

    fn mix(flags: u32, wade: bool, combat: bool) -> Rendered {
        mix_for(flags, wade, combat, if combat { 90 } else { 18 })
    }

    fn mix_for(flags: u32, wade: bool, combat: bool, ticks: u64) -> Rendered {
        let mut sim = Sim::new::<Audition>(
            Audition {
                flags,
                wade,
                combat,
            },
            1,
            Identity::default(),
        )
        .unwrap();
        let mut delivery = Delivery::new(sim.lifetime());
        let from = sim.tick();
        sim.step(ticks);
        let cues = sim.deliver(&mut delivery, Policy::Live).unwrap();
        let mut stream = Stream::begin(1, from, 48_000, 60);
        let mut mixer = Mixer::new(48_000, &sounds());
        mixer
            .push(&stream.batch(Commands::from_delivery(&cues)))
            .unwrap();
        let mut audio = Rendered::default();
        mixer.render(from..sim.tick(), 60, &mut audio).unwrap();
        assert!(audio.dropped.is_empty());
        assert!(
            audio.master().iter().all(|level| level.clipped == 0),
            "clipped mask {flags}"
        );
        audio
    }

    #[test]
    fn punch_plays_air_on_a_miss_and_one_knock_at_contact() {
        struct Gloves;
        impl Game for Gloves {
            type Args = crate::Args;
            fn registration() -> Registration {
                crate::TheGame::registration()
            }
            fn setup(w: &mut World, _: &crate::Args) {
                let mut s = crate::State::default();
                let b = &mut s.horde.bots[0];
                b.kind = 2;
                b.y = 1.6;
                b.hp = 100;
                b.max_hp = 100;
                b.freeze = 90;
                s.wait = 200;
                w.insert_resource(s);
            }
            fn tick(w: &mut World, i: &Input, args: &crate::Args) {
                let t = w.tick().0;
                if t == 0 || t == 27 {
                    let mut s = w.resource_mut::<crate::State>();
                    s.yaw = if t == 0 { 3. } else { 0. };
                    s.punch_buffer = 1;
                }
                crate::TheGame::tick(w, i, args);
            }
            fn present(_: &Read, _: &mut Present, _: &Settings) {}
        }
        let mut sim = Sim::new::<Gloves>(crate::Args::default(), 1, Identity::default()).unwrap();
        let mut delivery = Delivery::new(sim.lifetime());
        let from = sim.tick();
        sim.step(60);
        let cues = sim.deliver(&mut delivery, Policy::Live).unwrap();
        let mut stream = Stream::begin(1, from, 48000, 60);
        let mut mixer = Mixer::new(48000, &sounds());
        mixer
            .push(&stream.batch(Commands::from_delivery(&cues)))
            .unwrap();
        let mut mix = Rendered::default();
        mixer.render(from..sim.tick(), 60, &mut mix).unwrap();
        let onsets = |name| {
            mix.sounds
                .iter()
                .filter_map(|s| (s.sound == SoundId::named(name)).then_some(s.onset))
                .collect::<Vec<_>>()
        };
        assert_eq!(onsets("sleeve"), [0, 27 * 800]);
        assert_eq!(
            onsets("knock"),
            [(27 + u64::from(crate::punch::CONTACT) - 1) * 800]
        );
        assert!(mix.dropped.is_empty() && mix.master().iter().all(|l| l.clipped == 0));
    }

    #[test]
    fn a_pressure_launch_sounds_the_valve_and_one_bell_at_the_actual_lip() {
        struct Ride;
        impl Game for Ride {
            type Args = crate::Args;
            fn registration() -> Registration {
                crate::TheGame::registration()
            }
            fn setup(w: &mut World, args: &crate::Args) {
                let mut s = crate::State::default();
                let [x, y, z] = crate::world::spillway::lifts()[args.entry as usize].plate;
                (s.body.x, s.body.y, s.body.z) = (x, y, z);
                s.wait = 300;
                w.insert_resource(s);
            }
            fn tick(w: &mut World, i: &Input, args: &crate::Args) {
                crate::TheGame::tick(w, i, args);
            }
            fn present(_: &Read, _: &mut Present, _: &Settings) {}
        }
        let bank = sounds();
        for (site, lift) in crate::world::spillway::lifts().iter().enumerate() {
            let mut sim = Sim::new::<Ride>(
                crate::Args {
                    entry: site as u32,
                    paused: false,
                },
                1,
                Identity::default(),
            )
            .unwrap();
            let mut delivery = Delivery::new(sim.lifetime());
            let from = sim.tick();
            let mut crest = None;
            for i in 0..158 {
                sim.step(1);
                let p = sim.world().resource::<crate::State>().body;
                if p.z >= lift.lip {
                    crest.get_or_insert(i * 800);
                }
            }
            let cues = sim.deliver(&mut delivery, Policy::Live).unwrap();
            let mut stream = Stream::begin(1, from, 48000, 60);
            let mut mixer = Mixer::new(48000, &bank);
            mixer
                .push(&stream.batch(Commands::from_delivery(&cues)))
                .unwrap();
            let mut mix = Rendered::default();
            mixer.render(from..sim.tick(), 60, &mut mix).unwrap();
            assert!(mix.dropped.is_empty() && mix.master().iter().all(|l| l.clipped == 0));
            let onsets = |name| {
                mix.sounds
                    .iter()
                    .filter_map(|s| (s.sound == SoundId::named(name)).then_some(s.onset))
                    .collect::<Vec<_>>()
            };
            assert_eq!(onsets("updraft"), [0], "no valve at dam {site}");
            assert_eq!(
                onsets("bell"),
                [crest.unwrap()],
                "incorrect bell at dam {site}"
            );
            assert!(onsets("jump").is_empty());
        }
    }

    #[test]
    fn traversal_and_encounter_events_reach_the_mixer_on_the_expected_bits() {
        for (bit, name) in [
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
        ]
        .iter()
        .enumerate()
        {
            let audio = mix(1 << bit, false, false);
            assert_eq!(audio.sounds.len(), 1, "{name}");
            assert_eq!(audio.sounds[0].sound, SoundId::named(name));
            assert!(
                audio.master().iter().any(|l| l.rms > 0.005),
                "inaudible {name}"
            );
        }
        assert_eq!(
            mix(16384, true, false).sounds[0].sound,
            SoundId::named("splash")
        );
        assert!(mix(0, false, false).sounds.is_empty());
    }

    #[test]
    fn titan_cues_land_once_and_leave_the_king_to_the_gate_sequence() {
        let mut s = crate::State::run(4, 0);
        s.wait = 0;
        for (wave, flag) in [(1, 0), (5, 1 << 29), (20, 1 << 30), (30, 0)] {
            s.wave = wave;
            s.horde.spawn(wave, [0.; 3], s.seed);
            s.round_age = 15;
            assert_eq!(cues(&s, true), 0);
            s.round_age = 16;
            assert_eq!(cues(&s, true), flag);
            assert_eq!(cues(&s, false), 0);
            s.round_age = 17;
            assert_eq!(cues(&s, true), 0);
            s.round_age = 16;
            s.horde.bots[0].hp = 0;
            assert_eq!(cues(&s, true), 0);
        }
    }

    #[test]
    fn every_shop_item_has_its_own_attack_and_follows_its_retimed_hand_contacts() {
        use crate::{arsenal::KEYS, Args, State, TheGame, IDENTITY, SEED};
        use exact_game_core::{InputEvent, InputKind, Player};
        for (key, name) in KEYS.iter().zip([
            "arc",
            "solar",
            "void",
            "sidewinder",
            "wildfire",
            "fang",
            "breacher",
        ]) {
            let mut sim = Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap();
            let mut delivery = Delivery::new(sim.lifetime());
            let tap = |sim: &mut Sim, action: &str| {
                for kind in [
                    InputKind::Pressed(action.into()),
                    InputKind::Released(action.into()),
                ] {
                    sim.input(InputEvent {
                        at: sim.tick(),
                        player: Player(0),
                        kind,
                    })
                    .unwrap();
                }
                sim.step(1);
            };
            for action in ["build", "next", key, "build"] {
                tap(&mut sim, action);
            }
            sim.deliver(&mut delivery, Policy::Live).unwrap();
            let start = sim.tick();
            tap(&mut sim, "fire");
            tap(&mut sim, "reload");
            let duration = sim.world().resource::<State>().reload_duration();
            sim.step(duration.max(20) as u64);
            let cues = sim.deliver(&mut delivery, Policy::Live).unwrap();
            let mut stream = Stream::begin(1, start, 48_000, 60);
            let mut mixer = Mixer::new(48_000, &sounds());
            mixer
                .push(&stream.batch(Commands::from_delivery(&cues)))
                .unwrap();
            let mut mix = Rendered::default();
            mixer.render(start..sim.tick(), 60, &mut mix).unwrap();
            assert!(mix.dropped.is_empty());
            assert!(
                mix.master().iter().all(|level| level.clipped == 0),
                "{name}"
            );
            assert_eq!(mix.sounds[0].sound, SoundId::named(name));
            // The first wave can activate and lock on during a longer reload.
            let alerts = mix
                .sounds
                .iter()
                .filter(|span| span.sound == SoundId::named("incoming"))
                .count();
            assert_eq!(alerts, usize::from(name == "breacher"));
            let items = mix.sounds.iter().filter(|span| {
                span.sound != SoundId::named("relay") && span.sound != SoundId::named("incoming")
            });
            assert_eq!(items.count(), if name == "fang" { 1 } else { 4 }, "{name}");
            if duration > 0 {
                let at = |frame: u32| 1 + ((frame - 1) * (duration - 1)).div_ceil(103);
                for (part, frame) in [("out", 1), ("in", 49), ("ready", 81)] {
                    let id = SoundId::named(&format!("{name}-{part}"));
                    assert!(
                        mix.sounds
                            .iter()
                            .any(|sound| sound.sound == id
                                && sound.onset == u64::from(at(frame)) * 800),
                        "{name}-{part}"
                    );
                }
                let refill = at(72) as usize;
                assert!(mix.master()[refill].rms > 0.035, "silent contact on {name}");
            }
        }
    }

    #[test]
    fn the_cast_keeps_its_element_through_swaps_and_does_not_loop_while_paused() {
        let mut s = crate::State::default();
        s.cast.impact = 1;
        s.cast.kind = 1;
        s.power = 2;
        assert_eq!(cues(&s, true), 1 << 23);
        assert_eq!(cues(&s, false), 0);
        s.cast.impact = 73;
        s.events = (1 << 20) | 256;
        for kind in 1..=3 {
            s.cast.kind = kind;
            let bits = cues(&s, true);
            assert_eq!(bits, (1 << (19 + kind)) | 256);
            mix_for(bits, false, false, 90);
        }
    }

    #[test]
    fn gate_plays_once_in_sync_with_the_hollow_court() {
        let audio = mix_for(1 << 18, false, false, 360);
        assert_eq!(audio.sounds.len(), 1);
        let cue = &audio.sounds[0];
        assert_eq!(cue.sound, SoundId::named("gate"));
        assert_eq!(cue.end, Some(cue.onset + 350 * 800));
        // Cut to seal, unlock, moving rails, reveal and final slam.
        for tick in [22, 77, 94, 150, 242, 340] {
            let accent = &audio.master()[tick - 1..tick + 3];
            assert!(accent.iter().any(|l| l.rms > 0.03), "missing beat {tick}");
        }
        assert!(audio.master()[350..].iter().all(|l| l.silent));
    }

    #[test]
    fn combat_does_not_clip_during_concurrent_hits_breaks_and_footfalls() {
        let audio = mix(256 | 512 | 8192 | 16384, false, true);
        assert_eq!(audio.sounds.len(), 13 * 6);
    }
}

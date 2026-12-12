//! Transient cues follow simulation ticks. Wind and the score persist across draws.

mod score;

use exact_game_audio::{play, Audio, Gain, Pitch, Samples, SoundId, Source, Voice};
use exact_game_core::{Present, Registration, World};

const SHOT: &str = "shot";
const HIT: &str = "hit";
const OUT: &str = "out";
const IN: &str = "in";
const READY: &str = "ready";
const AMBIENT: &str = "ambient";

/// The cue generators write canonical mono PCM WAV files.
fn sample(wav: &[u8]) -> Source {
    let rate = wav
        .get(24..28)
        .and_then(|bytes| bytes.try_into().ok())
        .map_or(0, u32::from_le_bytes);
    assert!(
        wav.len() > 44
            && wav.starts_with(b"RIFF")
            && &wav[8..16] == b"WAVEfmt "
            && wav[20..22] == 1_u16.to_le_bytes() // PCM
            && wav[22..24] == 1_u16.to_le_bytes() // mono
            && matches!(rate, 12_000 | 48_000)
            && wav[34..36] == 16_u16.to_le_bytes()
            && &wav[36..40] == b"data"
            && wav[40..44] == ((wav.len() - 44) as u32).to_le_bytes()
            && wav.len().is_multiple_of(2),
        "Expected 12 or 48 kHz mono 16-bit PCM. fix: run uv run sound/synthesize.py and uv run sound/score.py"
    );
    let (frames, _) = wav[44..].as_chunks::<2>();
    // Reserve 2 dB for the music when several effects land on the same beat.
    let pcm: Vec<_> = frames
        .iter()
        .map(|&bytes| (i32::from(i16::from_le_bytes(bytes)) * 4 / 5) as i16)
        .collect();
    Source::Samples(Samples::mono(rate, pcm))
}

// Entries follow the event bits from least to most significant. Their names
// are also the file stems produced by the offline synthesizer.
macro_rules! cue {
    ($name:literal) => {
        ($name, include_bytes!(concat!("../sound/", $name, ".wav")))
    };
}

const CUES: [(&str, &[u8]); 25] = [
    cue!("jump"),
    cue!("dodge"),
    cue!("land"),
    cue!("splash"),
    cue!("grapple"),
    cue!("slide"),
    cue!("loot"),
    cue!("level"),
    cue!("break"),
    cue!("hurt"),
    cue!("relay"),
    cue!("deploy"),
    cue!("win"),
    cue!("enemy"),
    cue!("step"),
    cue!("arc"),
    cue!("solar"),
    cue!("void"),
    cue!("gate"),
    cue!("cast"),
    cue!("implosion"),
    cue!("eruption"),
    cue!("thunder"),
    cue!("vortex"),
    cue!("overdrive"),
];

pub fn sounds() -> Audio {
    let mut bank = Audio::new()
        .sound(SHOT, sample(include_bytes!("../sound/shot.wav")))
        .sound(HIT, sample(include_bytes!("../sound/hit.wav")))
        .sound(OUT, sample(include_bytes!("../sound/out.wav")))
        .sound(IN, sample(include_bytes!("../sound/in.wav")))
        .sound(READY, sample(include_bytes!("../sound/ready.wav")))
        .sound(AMBIENT, sample(include_bytes!("../sound/ambient.wav")));
    for (name, bytes) in CUES {
        bank = bank.sound(name, sample(bytes));
    }
    score::register(bank)
}

pub fn register(reg: Registration) -> Registration {
    reg.list(exact_game_audio::list())
}

pub fn tick(w: &mut World, shot: bool, hit: bool, reload: u32) {
    if shot {
        play(w, SoundId::named(SHOT));
    }
    if hit {
        play(w, SoundId::named(HIT));
    }
    // Clips include the hand motion leading into the accents on frames 26, 72 and 94.
    let cue = match reload {
        1 => OUT,
        49 => IN,
        81 => READY,
        _ => return,
    };
    play(w, SoundId::named(cue));
}

pub fn present(p: &mut Present, s: &crate::State) {
    p.global(|out| {
        out.instance(AMBIENT)
            .look(Voice::new(SoundId::named(AMBIENT)));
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
    bits
}

/// Play at most one of each event per tick, even during a chain reaction.
pub fn events(w: &mut World, code: u32, mode: &str) {
    if code == 0 {
        return;
    }
    let headroom = 1.0 / exact_game_core::math::sqrt(code.count_ones() as f32);
    // Keep chimes on pitch and the gate on time. Vary footsteps slightly so
    // an extended run or a burst retains natural changes in timing and tone.
    let variation = ((w.tick().0.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 56) as f32 - 128.) / 2048.;
    for (bit, &(name, _)) in CUES.iter().enumerate() {
        if code & (1 << bit) == 0 {
            continue;
        }
        let (sound, gain, rate) = match (name, mode) {
            ("step", "WADE") => ("splash", 0.61, 1.26 + variation),
            ("step", "WALK") => (name, 0.67, 0.94 + variation),
            ("step", "WALL RUN" | "OVERDRIVE") => (name, 1.0, 1.10 + variation),
            ("loot" | "relay" | "level" | "win" | "gate" | "overdrive", _) => (name, 1.0, 1.0),
            ("arc" | "solar" | "void", _) => (name, 1.0, 1.0 + variation * 0.45),
            _ => (name, 1.0, 1.0 + variation),
        };
        play(w, SoundId::named(sound))
            .gain(Gain::new(gain * headroom))
            .pitch(Pitch::new(rate));
    }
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
                    tick(w, true, true, 0);
                }
                events(w, args.flags, if args.wade { "WADE" } else { "SPRINT" });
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
            "overdrive",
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

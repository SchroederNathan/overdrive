//! Transient cues follow simulation ticks. The room tone persists across draws.

use exact_game_audio::{play, Audio, Samples, SoundId, Source, Voice};
use exact_game_core::{Present, Registration, World};

const SHOT: &str = "shot";
const HIT: &str = "hit";
const OUT: &str = "out";
const IN: &str = "in";
const READY: &str = "ready";
const AMBIENT: &str = "ambient";

/// Only the canonical mono PCM files written by sound/synthesize.py enter this bank.
fn sample(wav: &[u8]) -> Source {
    const RATE: u32 = 48_000;
    assert!(
        wav.len() > 44
            && wav.starts_with(b"RIFF")
            && &wav[8..16] == b"WAVEfmt "
            && wav[20..22] == 1_u16.to_le_bytes() // PCM
            && wav[22..24] == 1_u16.to_le_bytes() // mono
            && wav[24..28] == RATE.to_le_bytes()
            && wav[34..36] == 16_u16.to_le_bytes()
            && &wav[36..40] == b"data"
            && wav[40..44] == ((wav.len() - 44) as u32).to_le_bytes()
            && wav.len().is_multiple_of(2),
        "Expected 48 kHz mono 16-bit PCM. fix: run uv run sound/synthesize.py"
    );
    let (frames, _) = wav[44..].as_chunks::<2>();
    let pcm: Vec<_> = frames.iter().copied().map(i16::from_le_bytes).collect();
    Source::Samples(Samples::mono(RATE, pcm))
}

pub fn sounds() -> Audio {
    Audio::new()
        .sound(SHOT, sample(include_bytes!("../sound/shot.wav")))
        .sound(HIT, sample(include_bytes!("../sound/hit.wav")))
        .sound(OUT, sample(include_bytes!("../sound/out.wav")))
        .sound(IN, sample(include_bytes!("../sound/in.wav")))
        .sound(READY, sample(include_bytes!("../sound/ready.wav")))
        .sound(AMBIENT, sample(include_bytes!("../sound/ambient.wav")))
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

pub fn present(p: &mut Present) {
    p.global(|out| {
        out.instance(AMBIENT)
            .look(Voice::new(SoundId::named(AMBIENT)));
    });
}

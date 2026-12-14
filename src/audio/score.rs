//! Cold Start. Three stereo phrases share a 150 BPM grid. Keep even the silent
//! parts running so entering a boss fight or linking a move never resets a beat.
use crate::State;
use exact_game_audio::{Audio, Samples, Source};

const PARTS: [&str; 3] = ["score.rhythm", "score.motion", "score.crown"];
const RATE: usize = 12_000;
const BAR: usize = 4 * RATE * 60 / 150;
const SCORE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/score"));

// sound/score.py writes each note once, followed by its placements. Expand
// into ordinary Exact samples when building the audio bank, before play.
// Integer gains have 14 fractional bits. Delays wrap across the loop seam.
fn phrase(data: &mut &[i16]) -> Samples {
    fn word(data: &mut &[i16]) -> usize {
        *data.split_off_first().unwrap() as u16 as usize
    }
    let mut frames = vec![[0_i32; 2]; word(data) * BAR];
    for _ in 0..word(data) {
        let len = word(data);
        let count = word(data);
        let pcm = data.split_off(..len).unwrap();
        for _ in 0..count {
            let onset = word(data) * (RATE / 100);
            let left = word(data) as i32;
            let right = word(data) as i32;
            let (head, tail) = frames.split_at_mut(onset);
            for (frame, &sample) in tail.iter_mut().chain(head).zip(pcm) {
                let value = i32::from(sample);
                frame[0] += (value * left) >> 14;
                frame[1] += (value * right) >> 14;
            }
        }
    }
    let pcm: Vec<_> = frames.into_iter().flatten().map(|x| x as i16).collect();
    Samples::stereo(RATE as u32, pcm)
}

pub(super) fn register(mut bank: Audio) -> Audio {
    let words: Vec<_> = super::unpack_words(SCORE).collect();
    let mut data = words.as_slice();
    for name in PARTS {
        bank = bank.sound(name, Source::Samples(phrase(&mut data)));
    }
    bank
}

pub(super) fn parts(s: &State) -> [(&'static str, f32); 3] {
    let volume = f32::from(s.prefs.music) / 100.;
    let levels = gains(s).map(|gain| gain * volume);
    std::array::from_fn(|i| (PARTS[i], levels[i]))
}

fn gains(s: &State) -> [f32; 3] {
    if s.health == 0 || s.paused || s.gate != 0 {
        return [0.; 3];
    }
    if s.choosing || s.map {
        return [0.045, 0.026, 0.];
    }
    // The camera already smooths speed over several ticks. Quantise the
    // movement mix so tiny changes don't keep sending redundant commands.
    let momentum = ((s.body.fov * 128.) as u32).min(16) as f32 / 16.;
    let drive = s.drive.active.min(30) as f32 / 30.;
    let leader = &s.horde.bots[0];
    let brass = if leader.kind >= 12 && leader.hp > 0 {
        let fury = 1. - leader.hp as f32 / leader.max_hp.max(1) as f32;
        0.115 + 0.07 * fury + if leader.kind == 14 { 0.04 } else { 0. }
    } else {
        0.095 * drive
    };
    let rhythm = if s.wait == 0 { 0.21 } else { 0.115 };
    [
        rhythm + 0.035 * momentum + 0.064 * drive,
        0.024 + 0.09 * momentum + 0.065 * drive,
        brass,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_score_recovers_every_note_and_placement() {
        let source = include_bytes!("../../sound/score.bin");
        assert_eq!(SCORE.len(), source.len());
        for (i, word) in crate::audio::unpack_words(SCORE).enumerate() {
            assert_eq!(word.to_le_bytes(), source[2 * i..2 * i + 2], "word {i}");
        }
    }

    #[test]
    fn stereo_loops_stay_on_the_bar_and_wrap_without_a_pop() {
        let words: Vec<_> = crate::audio::unpack_words(SCORE).collect();
        let mut data = words.as_slice();
        for bars in [16, 12, 20] {
            let part = phrase(&mut data);
            assert!(part.stereo);
            assert_eq!(part.frames(), bars * BAR);
            let samples = &part.data;
            let peak = samples.iter().map(|x| x.unsigned_abs()).max().unwrap();
            assert!((26_000..29_000).contains(&peak));
            for ch in 0..2 {
                assert!(samples[ch].abs_diff(samples[samples.len() - 2 + ch]) < 1_000);
            }
        }
        assert!(data.is_empty());
    }

    #[test]
    fn movement_and_boss_damage_build_the_score_and_the_gate_has_the_floor() {
        let mut s = State::default();
        let idle = gains(&s);
        s.body.fov = 0.16;
        s.wait = 0;
        let run = gains(&s);
        assert!(run[0] > idle[0] && run[1] > idle[1]);
        assert_eq!(run[2], 0.);
        s.drive.active = crate::drive::DURATION;
        let surge = gains(&s);
        assert!(surge.into_iter().zip(run).all(|(new, old)| new > old));
        s.horde.bots[0].kind = 14;
        s.horde.bots[0].max_hp = 100;
        s.horde.bots[0].hp = 100;
        let crown = gains(&s);
        assert!(crown[2] > surge[2]);
        s.horde.bots[0].hp = 10;
        assert!(gains(&s)[2] > crown[2]);
        s.map = true;
        let quiet = gains(&s);
        assert!(quiet[0] < idle[0] && quiet[2] == 0.);
        s.map = false;
        s.choosing = true;
        assert_eq!(gains(&s), quiet);
        s.choosing = false;
        s.gate = 1;
        assert_eq!(gains(&s), [0.; 3]);
        s.gate = 0;
        s.paused = true;
        assert_eq!(gains(&s), [0.; 3]);
        s.paused = false;
        s.health = 0;
        assert_eq!(gains(&s), [0.; 3]);
    }
}

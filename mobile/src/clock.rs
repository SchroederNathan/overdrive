//! A bounded fixed-step clock and a short stereo PCM queue for native callbacks.
use std::{collections::VecDeque, sync::Mutex};

#[derive(Default)]
pub(crate) struct Clock {
    last: Option<u64>,
    partial: u64,
}

impl Clock {
    pub fn steps(&mut self, stamp: u64) -> u32 {
        let Some(last) = self.last.replace(stamp) else {
            // Round elapsed time to the nearest tick. A display timestamp
            // one nanosecond early must not skip a frame then issue two ticks.
            self.partial = 500_000_000;
            return 1;
        };
        let ns = stamp.saturating_sub(last).min(100_000_000);
        self.partial += ns * 60;
        let count = (self.partial / 1_000_000_000).min(4);
        self.partial %= 1_000_000_000;
        count as u32
    }
}

// Trim whole stereo frames on a stall. A delayed device never gets seconds
// of stale cues on resume. The audio callback allocates nothing and never waits.
const MAX_SAMPLES: usize = 800 * 2 * 5;
pub(crate) struct Speaker(Mutex<VecDeque<f32>>);
impl Speaker {
    pub fn new() -> Self {
        Self(Mutex::new(VecDeque::with_capacity(MAX_SAMPLES)))
    }
    pub fn clear(&self) {
        self.0.lock().unwrap().clear();
    }
    pub fn push(&self, pcm: &[f32]) {
        let mut q = self.0.lock().unwrap();
        let excess = (q.len() + pcm.len()).saturating_sub(MAX_SAMPLES);
        let trim = excess.min(q.len());
        q.drain(..trim);
        q.extend(&pcm[excess - trim..]);
    }
    pub fn pull(&self, out: &mut [f32]) {
        out.fill(0.);
        if let Ok(mut q) = self.0.try_lock() {
            let n = out.len().min(q.len()) & !1;
            let (a, b) = q.as_slices();
            let first = a.len().min(n);
            out[..first].copy_from_slice(&a[..first]);
            out[first..n].copy_from_slice(&b[..n - first]);
            q.drain(..n);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn different_refresh_rates_all_drive_sixty_simulation_ticks() {
        for rate in [30, 59, 60, 90, 120, 144] {
            let mut clock = Clock::default();
            assert_eq!(clock.steps(0), 1);
            let n: u32 = (1..=rate)
                .map(|i| clock.steps(i * 1_000_000_000 / rate))
                .sum();
            assert_eq!(n, 60);
            assert_eq!(clock.steps(60_000_000_000), 4);
            assert_eq!(clock.steps(60_000_000_000), 0);
        }
    }
    #[test]
    fn fractional_display_timestamps_do_not_alternate_missing_and_double_frames() {
        let mut c = Clock::default();
        for i in 0..600 {
            let nanos = i * 1_000_000_000 / 60 + (i % 5) * 40_000;
            assert_eq!(c.steps(nanos), 1, "refresh {i}");
        }
    }
    #[test]
    fn slow_or_paused_output_never_blocks_the_audio_thread_or_splits_stereo() {
        let ring = Speaker::new();
        for i in 0..7 {
            ring.push(&[i as f32; 1600]);
        }
        let mut out = vec![1.; 1601];
        ring.pull(&mut out);
        assert_eq!(out[1599], 2.);
        assert_eq!(out[1600], 0.);
        ring.push(&[9., -9.]);
        ring.pull(&mut [0.; 6400]);
        ring.pull(&mut out);
        assert_eq!(out[..4], [9., -9., 0., 0.]);
        ring.push(&[0.5, -0.5]);
        let lock = ring.0.lock().unwrap();
        ring.pull(&mut out);
        assert!(out.iter().all(|&x| x == 0.));
        drop(lock);
        ring.clear();
        ring.pull(&mut out);
        assert!(out.iter().all(|&x| x == 0.));
    }
}

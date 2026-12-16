//! One six-frame ring per room. An input echoes an opaque receipt from a
//! broadcast, never a client timestamp. A stale or unknown receipt gets
//! ordinary live resolution. Reconnects retire every reference to that life.
use exact_game_net::WINDOW;
use game::crosswind::{Match, Sight, MAX_AGE};

const FRAMES: usize = MAX_AGE as usize / 2;
const JITTER: u32 = 3;

#[derive(Default)]
pub(super) struct History {
    frames: [Option<(u64, Sight)>; FRAMES],
}

impl History {
    pub(super) fn record(&mut self, game: &Match) -> u64 {
        // Loss of entropy disables compensation for this broadcast.
        let token = getrandom::u64().unwrap_or(0);
        self.frames[(game.tick / 2) as usize % FRAMES] =
            (token != 0).then(|| (token, Sight::capture(game)));
        token
    }

    fn tick(&self, receipt: u64) -> Option<u32> {
        self.frames
            .iter()
            .flatten()
            .find(|(token, _)| *token == receipt)
            .map(|(_, sight)| sight.tick())
    }

    pub(super) fn forget(&mut self, slot: usize) {
        for (_, scene) in self.frames.iter_mut().flatten() {
            scene.forget(slot);
        }
    }

    fn view(&self, tick: u32) -> Option<&Sight> {
        if tick == 0 {
            return None;
        }
        self.frames[(tick / 2) as usize % FRAMES]
            .as_ref()
            .filter(|(_, sight)| sight.tick() == tick)
            .map(|(_, sight)| sight)
    }
}

pub(super) struct Observer {
    since: u32,
    newest: u32,
    // Two one-second buckets bound the age against recent best round trips.
    second: u32,
    ages: [u32; 2],
    // This ring has exactly the size of the admitted Exact command window.
    pending: [u32; WINDOW],
}

impl Observer {
    pub(super) fn new(since: u32) -> Self {
        Self {
            since,
            newest: since,
            second: since / 60,
            ages: [MAX_AGE; 2],
            pending: [0; WINDOW],
        }
    }

    pub(super) fn receive(&mut self, history: &History, now: u32, sequence: u32, receipt: u64) {
        let index = sequence as usize % WINDOW;
        self.pending[index] = 0;
        let Some(tick) = history.tick(receipt) else {
            return;
        };
        if tick <= self.since || tick < self.newest || tick > now {
            return;
        }
        let age = now - tick;
        let second = now / 60;
        if second != self.second {
            self.ages = [
                if second == self.second + 1 {
                    self.ages[1]
                } else {
                    MAX_AGE
                },
                MAX_AGE,
            ];
            self.second = second;
        }
        self.ages[1] = self.ages[1].min(age);
        self.newest = tick;
        if age <= self.ages[0].min(self.ages[1]) + JITTER {
            self.pending[index] = tick;
        }
    }

    pub(super) fn take<'a>(&mut self, history: &'a History, sequence: u32) -> Option<&'a Sight> {
        // Use the last sequence of a combined input. A repeated hold without
        // fresh input gets no second use of the old position.
        let tick = std::mem::take(&mut self.pending[sequence as usize % WINDOW]);
        history.view(tick)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::crosswind::Mode;

    #[test]
    fn receipts_expire_and_cannot_move_a_stream_backwards() {
        let mut history = History::default();
        let mut m = Match::new(Mode::Teams, 2).unwrap();
        let mut book = Observer::new(0);
        m.tick = 2;
        let old = history.record(&m);
        m.tick = 4;
        let fresh = history.record(&m);
        book.receive(&history, 4, 1, old);
        book.receive(&history, 4, 2, fresh);
        book.receive(&history, 4, 3, old);
        book.receive(&history, 4, 4, 0);
        assert_eq!(book.take(&history, 1).unwrap().tick(), 2);
        assert_eq!(book.take(&history, 2).unwrap().tick(), 4);
        for seq in [2, 3, 4] {
            assert!(book.take(&history, seq).is_none())
        }
        book.receive(&history, 10, 5, fresh);
        assert!(book.take(&history, 5).is_none(), "outside measured delay");
        let mut reconnect = Observer::new(4);
        reconnect.receive(&history, 5, 1, fresh);
        assert!(reconnect.take(&history, 1).is_none());
        m.tick = 6;
        let after = history.record(&m);
        reconnect.receive(&history, 16, 2, after);
        assert_eq!(reconnect.take(&history, 2).unwrap().tick(), 6);
        reconnect.receive(&history, 17, 3, after);
        m.tick += MAX_AGE;
        history.record(&m);
        assert!(reconnect.take(&history, 3).is_none(), "ring wrap");
        assert_eq!(history.tick(after), None);
    }
}

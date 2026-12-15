//! Drive two real client simulations through the Court. Replay the identical
//! event streams with web/check-court.mjs on each compiled Wasm page.
use super::{game, sent, Duo, Online, Player, Room, ACTIONS};
use exact_game_core::{data, Data, Inbound, InputEvent, InputKind, Sim};
use exact_game_net::Controls;
use rogue_shooter_exact::{coop::button, online};

#[path = "party.rs"]
mod party;

#[derive(Default)]
struct Seat {
    pilot: party::Pilot,
    held: u32,
    tape: data::Writer,
}

impl Seat {
    fn drive(&mut self, sim: &mut Sim, c: Controls, packets: &[Vec<u8>], record: bool) {
        use InputKind::*;
        let mut kinds = Vec::new();
        for packet in packets {
            kinds.push(Message(Inbound {
                topic: "duo".into(),
                payload: data::encode(packet),
            }));
        }
        kinds.push(Axis("move".into(), c.movement.map(|v| f32::from(v) / 127.)));
        kinds.push(Axis("look".into(), c.look.map(|v| f32::from(v) / 8192.)));
        for name in [
            "fire", "sprint", "jump", "dodge", "deploy", "reload", "build", "next", "one", "two",
            "three", "four", "five", "six", "seven", "eight", "nine",
        ] {
            let mask = button(name);
            if c.pressed & mask != 0 {
                kinds.push(Pressed(name.into()));
            }
            if (self.held | c.pressed) & !c.held & mask != 0 {
                kinds.push(Released(name.into()));
            }
        }
        self.held = c.held;
        if record {
            self.tape.len(kinds.len());
        }
        for kind in kinds {
            let event = InputEvent {
                at: sim.tick(),
                player: Player(0),
                kind,
            };
            if record {
                self.tape.section(|out| event.encode(out));
            }
            sim.input(event).unwrap();
        }
        sim.step(1);
        if record {
            self.tape.u64(sim.hash());
        }
    }
}

#[test]
fn both_clients_confirm_the_court_after_delayed_batches() {
    let mut run = Duo::new(47, 0);
    let mut room = Room::new(0, ACTIONS);
    let mut peers = [game(), game()];
    let mut seats: [Seat; 2] = Default::default();
    let mut queue: Vec<Vec<u8>> = Vec::new();
    let record = std::env::var_os("OVERSLOP_RECORD").is_some();
    let mut entered = false;
    const RETURN: u32 = 11606;
    for tick in 0..=RETURN {
        let done = run.world.wave == 31 && run.world.gate == 0;
        let deliver = done || tick % 6 == 0;
        for (i, (seat, (sim, delivery))) in seats.iter_mut().zip(&mut peers).enumerate() {
            let join = (tick == 0).then(|| online::snapshot(1, i as u8, 0, &run));
            let packets = if deliver && tick > 0 {
                &queue
            } else {
                join.as_slice()
            };
            let controls = seat.pilot.input(&run, i);
            seat.drive(sim, controls, packets, record);
            let messages = sent(sim, delivery);
            assert_eq!(messages.len(), 1);
            assert_eq!(messages[0][0], online::INPUT, "sync at tick {tick}");
            if deliver {
                let session = sim.world().resource::<Online>();
                assert_eq!(session.tick(), Some(tick));
                assert_eq!(session.confirmed(), Some(&run));
            }
            if !done {
                room.receive(Player(i as u8), &messages[0][5..]).unwrap();
            }
        }
        if done {
            break;
        }
        if deliver {
            queue.clear();
        }
        let f = room.step().unwrap();
        run.step(f.players.map(|s| s.controls));
        queue.push(online::frame(1, &f, &run));
        entered |= run.world.in_court();
        assert!(!run.wiped(), "team fell on tick {tick}");
    }
    assert!(entered && !run.world.in_court());
    assert_eq!(run.world.wave, 31);
    assert_eq!(room.tick(), RETURN);
    assert_eq!(online::digest(&run), 0x5dd6_f39f_3777_de4b);
    eprintln!(
        "Both clients confirmed round 31 on tick {} ({:016x})",
        room.tick(),
        online::digest(&run)
    );
    if record {
        std::fs::create_dir_all("target/duo").unwrap();
        for (i, seat) in seats.into_iter().enumerate() {
            std::fs::write(format!("target/duo/seat-{i}.inputs"), seat.tape.as_bytes()).unwrap();
        }
    }
}

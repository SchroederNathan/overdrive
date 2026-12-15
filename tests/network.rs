use exact_game_core::{data, Delivery, InputEvent, InputKind, Outbound, Player, Policy, Sim};
use exact_game_net::{Room, Sample};
use rogue_shooter_exact::{
    coop::{Squad, ACTIONS},
    online::{self, Online},
    Args, State, TheGame, IDENTITY, SEED,
};

fn game() -> (Sim, Delivery) {
    let sim = Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap();
    let delivery = Delivery::new(sim.lifetime());
    (sim, delivery)
}
fn sent(sim: &mut Sim, delivery: &mut Delivery) -> Vec<Vec<u8>> {
    sim.deliver(delivery, Policy::Live)
        .unwrap()
        .into_iter()
        .filter_map(|out| {
            if let Outbound::Message(m) = out {
                if m.topic == "command" {
                    return Some(m.value::<Vec<u8>>().unwrap());
                }
            }
            None
        })
        .collect()
}

#[test]
fn two_real_games_predict_immediately_and_agree_after_batched_delivery_and_resume() {
    let mut clients = [game(), game()];
    let mut duo = Squad::new(7, 0, exact_game_net::Seats::Two);
    let mut room = Room::new(exact_game_net::Seats::Two, 0, ACTIONS);
    let mut frames: Vec<Vec<u8>> = Vec::new();
    let mut epoch = 1;
    for step in 0..480u32 {
        let reset = step == 0 || step == 227;
        if reset {
            room = Room::new(exact_game_net::Seats::Two, step, ACTIONS);
            frames.clear();
            epoch += 1;
        }
        let deliver = step % 4 == 0 && !frames.is_empty();
        for (i, (sim, delivery)) in clients.iter_mut().enumerate() {
            if reset {
                sim.send("duo", online::snapshot(epoch, i as u8, step, &duo))
                    .unwrap();
            }
            if deliver {
                for bytes in &frames {
                    sim.send("duo", bytes.clone()).unwrap();
                }
            }
            let kind = InputKind::Axis("move".into(), [if i == 0 { -1. } else { 1. }, 0.]);
            sim.input(InputEvent {
                at: sim.tick(),
                player: Player(0),
                kind,
            })
            .unwrap();
            if step % 24 == 0 {
                for kind in [
                    InputKind::Pressed("fire".into()),
                    InputKind::Released("fire".into()),
                ] {
                    sim.input(InputEvent {
                        at: sim.tick(),
                        player: Player(0),
                        kind,
                    })
                    .unwrap();
                }
            }
            sim.step(1);
            let commands = sent(sim, delivery);
            assert_eq!(commands.len(), 1);
            assert_eq!(commands[0][0], online::INPUT);
            let (stream, raw) = online::unpack(&commands[0]).unwrap();
            assert_eq!(stream, epoch);
            let sample: Sample = data::decode(raw).unwrap();
            if reset {
                assert_eq!(sample.sequence, 1);
            }
            room.receive(Player(i as u8), raw).unwrap();
            let s = sim.world().resource::<Online>();
            if deliver || reset {
                assert_eq!(s.confirmed(), Some(&duo));
            }
            if step == 0 {
                assert_eq!(sim.world().resource::<State>().shots, 1);
                assert_eq!(duo.world.shots, 0);
            }
        }
        if deliver {
            frames.clear();
        }
        let frame = room.step().unwrap();
        duo.step(frame.controls());
        frames.push(online::frame(epoch, &frame, &duo));
    }
}

#[test]
fn a_gap_requests_only_one_fresh_checkpoint_and_an_old_epoch_is_inert() {
    let (mut sim, mut delivery) = game();
    let d = Squad::new(1, 1, exact_game_net::Seats::Two);
    sim.send("duo", online::snapshot(1, 0, 0, &d)).unwrap();
    sim.step(1);
    sent(&mut sim, &mut delivery);
    let gap = Room::new(exact_game_net::Seats::Two, 5, ACTIONS)
        .step()
        .unwrap();
    for i in 0..3 {
        sim.send("duo", online::frame(1, &gap, &d)).unwrap();
        sim.step(1);
        let m = sent(&mut sim, &mut delivery);
        if i == 0 {
            assert_eq!(m[0][0], online::SYNC);
        } else {
            assert!(m.is_empty());
        }
    }
    sim.send("duo", online::snapshot(2, 0, 6, &d)).unwrap();
    sim.send("duo", online::frame(1, &gap, &d)).unwrap();
    sim.step(1);
    assert_eq!(sent(&mut sim, &mut delivery)[0][0], online::INPUT);
    assert_eq!(sim.world().resource::<Online>().confirmed(), Some(&d));
}

fn tap(sim: &mut Sim, name: &str) {
    for kind in [
        InputKind::Pressed(name.into()),
        InputKind::Released(name.into()),
    ] {
        sim.input(InputEvent {
            at: sim.tick(),
            player: Player(0),
            kind,
        })
        .unwrap();
    }
}

#[test]
fn a_full_prediction_window_holds_the_view_without_repeating_sound_and_retains_a_tap() {
    use exact_game_net::WINDOW;
    use rogue_shooter_exact::coop::button;
    let (mut sim, mut delivery) = game();
    let mut run = Squad::new(7, 0, exact_game_net::Seats::Two);
    let mut room = Room::new(exact_game_net::Seats::Two, 0, ACTIONS);
    sim.send("duo", online::snapshot(1, 0, 0, &run)).unwrap();
    let mut frames = Vec::new();
    for step in 1..=WINDOW {
        if step == WINDOW {
            tap(&mut sim, "jump");
        }
        sim.step(1);
        let packet = sent(&mut sim, &mut delivery);
        let (_, raw) = online::unpack(&packet[0]).unwrap();
        room.receive(Player(0), raw).unwrap();
        let f = room.step().unwrap();
        run.step(f.controls());
        frames.push(online::frame(1, &f, &run));
    }
    let shown = *sim.world().resource::<State>();
    assert_ne!(
        shown.events, 0,
        "seed a jump on the very last predicted tick"
    );
    tap(&mut sim, "build");
    for _ in 0..14 {
        sim.step(1);
        assert!(sent(&mut sim, &mut delivery).is_empty());
        let next = sim.world().resource::<State>();
        assert_eq!(next.time, shown.time);
        assert_eq!(
            next.events, 0,
            "the same jump cannot play again while waiting"
        );
    }
    for frame in frames {
        sim.send("duo", frame).unwrap();
    }
    for step in [1, 2] {
        sim.step(1);
        let packets = sent(&mut sim, &mut delivery);
        let input: Sample = data::decode(&packets[0][5..]).unwrap();
        assert_eq!(input.sequence, WINDOW as u32 + step);
        assert_eq!(input.controls.pressed & button("build") != 0, step == 1);
        assert!(sim.world().resource::<State>().choosing);
        assert_eq!(sim.world().resource::<Online>().confirmed(), Some(&run));
    }
}

#[test]
fn a_bad_digest_hides_unverified_state_until_the_next_checkpoint() {
    let (mut sim, mut delivery) = game();
    let mut duo = Squad::new(234, 3, exact_game_net::Seats::Two);
    let tick = online::DIGEST_PERIOD - 1;
    sim.send("duo", online::snapshot(9, 1, tick, &duo)).unwrap();
    sim.step(1);
    sent(&mut sim, &mut delivery);
    let before = *sim.world().resource::<Online>().live().unwrap().0;
    let f = Room::new(exact_game_net::Seats::Two, tick, ACTIONS)
        .step()
        .unwrap();
    duo.step(f.controls());
    let mut bad = online::frame(9, &f, &duo);
    *bad.last_mut().unwrap() ^= 1;
    sim.send("duo", bad).unwrap();
    sim.step(1);
    assert_eq!(
        sent(&mut sim, &mut delivery),
        vec![vec![online::SYNC, 9, 0, 0, 0]]
    );
    assert!(sim.world().resource::<Online>().confirmed().is_none());
    assert_eq!(
        sim.world()
            .resource::<Online>()
            .live()
            .unwrap()
            .0
            .world
            .time,
        before.world.time
    );
    sim.send("duo", online::snapshot(10, 1, f.tick, &duo))
        .unwrap();
    sim.step(1);
    assert_eq!(sim.world().resource::<Online>().confirmed(), Some(&duo));
}

// Simulate a reliable stream with different delays in each direction. An
// earlier message blocked in transit also holds back everything behind it.
#[derive(Default)]
struct Link(std::collections::VecDeque<(u32, Vec<u8>)>);
impl Link {
    fn send(&mut self, at: u32, data: Vec<u8>) {
        self.0.push_back((at, data));
    }
    fn take(&mut self, now: u32) -> Option<Vec<u8>> {
        self.0
            .pop_front_if(|(at, _)| *at <= now)
            .map(|(_, data)| data)
    }
}

#[test]
fn every_roster_confirms_the_same_run_through_asymmetric_jitter_and_long_stalls() {
    for n in 2..=4 {
        jitter(n);
    }
}

fn jitter(n: usize) {
    let mut peers: Vec<_> = (0..n).map(|_| game()).collect();
    let seats = exact_game_net::Seats::new(n).unwrap();
    let mut up: Vec<_> = (0..n).map(|_| Link::default()).collect();
    let mut down: Vec<_> = (0..n).map(|_| Link::default()).collect();
    let mut room = Room::new(seats, 0, ACTIONS);
    let mut run = Squad::new(97, 2, seats);
    let mut digests = vec![online::digest(&run)];
    let mut holds = vec![0; n];
    let mut max_gap = vec![0; n];
    let mut confirmed = vec![0; n];
    for (slot, (sim, _)) in peers.iter_mut().enumerate() {
        sim.send("duo", online::snapshot(1, slot as u8, 0, &run))
            .unwrap();
    }
    const END: u32 = 1800;
    for now in 0..=END {
        for (slot, (sim, delivery)) in peers.iter_mut().enumerate() {
            while let Some(bytes) = down[slot].take(if now == END { u32::MAX } else { now }) {
                sim.send("duo", bytes).unwrap();
            }
            if now % 111 == 0 {
                tap(sim, "jump");
            }
            if now % 10 == 2 {
                tap(sim, "fire");
            }
            if now % 180 == 4 || now % 180 == 15 {
                tap(sim, if slot == 0 { "build" } else { "map" });
            }
            sim.input(InputEvent {
                at: sim.tick(),
                player: Player(0),
                kind: InputKind::Axis(
                    "move".into(),
                    [
                        if (now / 60 + slot as u32).is_multiple_of(2) {
                            0.64
                        } else {
                            -0.64
                        },
                        0.23,
                    ],
                ),
            })
            .unwrap();
            sim.step(1);
            let packets = sent(sim, delivery);
            if packets.is_empty() {
                holds[slot] += 1;
            }
            for msg in packets {
                assert_eq!(msg[0], online::INPUT, "unnecessary resync at {now}");
                let delay = if slot == 0 {
                    2 + (now * 7) % 3
                } else {
                    5 + (now * 3) % 4
                };
                up[slot].send(
                    now + delay + if now == 300 && slot == 0 { 45 } else { 0 },
                    msg,
                );
            }
            let state = sim.world().resource::<Online>();
            let tick = state.tick().unwrap();
            assert!(tick >= confirmed[slot] && tick <= now);
            assert_eq!(
                online::digest(state.confirmed().unwrap()),
                digests[tick as usize],
                "client {slot} at {now}"
            );
            max_gap[slot] = max_gap[slot].max(now - tick);
            confirmed[slot] = tick;
        }
        if now == END {
            break;
        }
        for (i, link) in up.iter_mut().enumerate() {
            while let Some(input) = link.take(now) {
                room.receive(Player(i as u8), &input[5..]).unwrap();
            }
        }
        let f = room.step().unwrap();
        run.step(f.controls());
        digests.push(online::digest(&run));
        let packet = online::frame(1, &f, &run);
        down[0].send(now + 2 + now % 4, packet.clone());
        for (i, link) in down.iter_mut().enumerate().skip(1) {
            let delay = i as u32;
            link.send(
                now + 5
                    + delay
                    + now % 3
                    + if now == 905 + 100 * (delay - 1) {
                        51
                    } else {
                        0
                    },
                packet.clone(),
            );
        }
    }
    assert_eq!(confirmed, vec![END; n]);
    assert!(holds.iter().all(|&n| n > 0) && max_gap[1] > 50);
    eprintln!("confirmed={confirmed:?}, bounded holds={holds:?}, max confirmation delay in ticks={max_gap:?}");
}

#[path = "pilot/clients.rs"]
mod clients;

#[test]
fn a_new_epoch_cannot_change_character_roster_or_reverse_the_host_clock() {
    use exact_game_net::Seats;
    let original = Squad::new(81, 4, Seats::Four);
    let trio = Squad::new(81, 4, Seats::Three);
    let mut damaged = online::snapshot(2, 2, 40, &original);
    *damaged.last_mut().unwrap() ^= 1;
    for wrong in [
        online::snapshot(2, 3, 40, &original),
        online::snapshot(2, 2, 40, &trio),
        online::snapshot(2, 2, 39, &original),
        damaged,
    ] {
        let (mut sim, mut delivery) = game();
        sim.send("duo", online::snapshot(1, 2, 40, &original))
            .unwrap();
        sim.step(1);
        sent(&mut sim, &mut delivery);
        let before = *sim.world().resource::<Online>().live().unwrap().0;
        sim.send("duo", wrong.clone()).unwrap();
        sim.step(1);
        assert_eq!(
            sent(&mut sim, &mut delivery),
            vec![vec![online::SYNC, 2, 0, 0, 0]]
        );
        {
            let session = sim.world().resource::<Online>();
            assert!(session.confirmed().is_none());
            assert_eq!(session.live(), Some((&before, 2)));
        }
        sim.send("duo", wrong).unwrap();
        sim.step(1);
        assert!(sent(&mut sim, &mut delivery).is_empty());
        sim.send("duo", online::snapshot(3, 2, 40, &original))
            .unwrap();
        sim.step(1);
        assert_eq!(sent(&mut sim, &mut delivery)[0][0], online::INPUT);
        assert_eq!(
            sim.world().resource::<Online>().confirmed(),
            Some(&original)
        );
    }
}

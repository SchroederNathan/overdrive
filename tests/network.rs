use exact_game_core::{data, Delivery, InputEvent, InputKind, Outbound, Player, Policy, Sim};
use exact_game_net::{Room, Sample};
use rogue_shooter_exact::{
    coop::{Duo, ACTIONS},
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
    let mut duo = Duo::new(7, 0);
    let mut room = Room::new(0);
    let mut frames: Vec<Vec<u8>> = Vec::new();
    let mut epoch = 1;
    for step in 0..480u32 {
        let reset = step == 0 || step == 227;
        if reset {
            room = Room::new(step);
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
            room.receive(Player(i as u8), raw, ACTIONS).unwrap();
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
        duo.step(frame.players.map(|p| p.controls));
        frames.push(online::frame(epoch, &frame, &duo));
    }
}

#[test]
fn a_gap_requests_only_one_fresh_checkpoint_and_an_old_epoch_is_inert() {
    let (mut sim, mut delivery) = game();
    let d = Duo::new(1, 1);
    sim.send("duo", online::snapshot(1, 0, 0, &d)).unwrap();
    sim.step(1);
    sent(&mut sim, &mut delivery);
    let gap = Room::new(5).step().unwrap();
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

//! These checks drive the same 60 Hz game as the native window and the capture.
use exact_game_core::{InputEvent, InputKind, Player, Sim};
use exact_game_scenario::{
    drive_history, Condition, ConditionValue, Expect, History, Pin, PlayerStart, Scenario, Start,
    Step,
};
use rogue_shooter_exact::preferences::Picture;
use rogue_shooter_exact::{bindings, Args, State, TheGame, IDENTITY, SEED};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const P: Player = Player(0);

fn start() -> Start {
    Start::new(&Args::default(), SEED, IDENTITY).player(PlayerStart::from_bindings(P, &bindings()))
}

/// The portable drive used by `./game prove` includes a save point mid-animation.
pub fn drive() -> Scenario {
    Scenario::new(
        "enter the arena, reload, jump, retry, install a shield and punch",
        start(),
    )
    .expect(Expect::world(Condition::new(
        "a held jump climbs the Bath Exchange face and rolls over its six-metre lip",
        |_| {
            use rogue_shooter_exact::motion::{Control, Motion};
            let mut p = Motion::default();
            p.x = 4.18;
            p.y = 8.;
            let mut seen = [false; 2];
            for t in 0..68 {
                p.step(Control {
                    yaw: FRAC_PI_2,
                    forward: 1.,
                    jump: t == 0,
                    jump_held: true,
                    ..Control::default()
                });
                seen[0] |= p.mode() == "WALL CLIMB";
                seen[1] |= p.mode() == "MANTLE";
            }
            ConditionValue::new(
                seen == [true, true] && p.grounded && (p.z - 6.).abs() < 0.01 && p.x > 5.,
                format!("climb and mantle {seen:?}, landed at {:.2}, {:.2}", p.x, p.z),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "a near miss catches the Bath Exchange roof without pulling an open-sky cast down",
        |_| {
            use rogue_shooter_exact::motion::{Control, Motion};
            let cast = |pitch: f32| {
                let mut p = Motion::default();
                p.step(Control {
                    yaw: 38_f32.to_radians(),
                    pitch: pitch.to_radians(),
                    grapple: true,
                    ..Control::default()
                });
                p.tether
            };
            let (roof, sky) = (cast(35.), cast(62.));
            ConditionValue::new(
                roof.is_some_and(|[x, y, z]| {
                    (4.4..5.).contains(&x) && (4.9..6.2).contains(&y) && z > 5.5
                }) && sky.is_none(),
                format!("roof {roof:?}, sky {sky:?}"),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "the two Greenwash Ferry leads take a hook at different heights and leave the air between clear",
        |_| {
            use rogue_shooter_exact::world::anchor;
            let down = |x, y| anchor(x, y, 22., [0., 0., -1.]).map(|p| p[2]);
            let heavy = down(-367.07883, -43.39419);
            let light = down(-366.92117, -42.60581);
            let gap = down(-367., -43.);
            ConditionValue::new(
                heavy.is_some_and(|z| (17.27..17.30).contains(&z))
                    && light.is_some_and(|z| (17.07..17.10).contains(&z))
                    && gap.is_none_or(|z| z<16.),
                format!("lamp lead {heavy:?}, kite lead {light:?}, open gap {gap:?}"),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "the grapple travels with the moving ore block over the Bellows",
        |_| {
            use rogue_shooter_exact::motion::{Control, Motion};
            let mut p = Motion::default();
            p.x = -329.;
            p.y = 514.14185;
            p.z = 8.42 - (p.eye() - p.z);
            p.grounded = false;
            let mut first = 0.;
            for tick in 45..=72 {
                p.step(Control {
                    tick,
                    grapple: true,
                    yaw: FRAC_PI_2,
                    ..Control::default()
                });
                let Some(hit) = p.tether else {
                    return ConditionValue::new(false, format!("released at {tick}"));
                };
                if tick == 45 {
                    first = hit[0];
                }
            }
            let travel = p.tether.unwrap()[0] - first;
            ConditionValue::new((0.08..0.15).contains(&travel), format!("travel {travel}"))
        },
    )))
    .expect(Expect::world(Condition::new(
        "the windward cistern and the foundry exhaust both take a grapple and a landing",
        |_| {
            use rogue_shooter_exact::world::{anchor, floor};
            for (x, y, low) in [(-55.973434, -111.11152, 29.), (23.38373, 375.01294, 62.)] {
                let top = floor(x, y);
                let rope = anchor(x, y, top.max(low) + 6., [0., 0., -1.]);
                if top < low || !rope.is_some_and(|p| (top - p[2]).abs() < 0.04) {
                    return ConditionValue::new(
                        false,
                        format!("support {top} at {x},{y}, hook {rope:?}"),
                    );
                }
            }
            ConditionValue::new(true, "both tops")
        },
    )))
    .expect(Expect::world(Condition::new(
        "a landing on the Bath Exchange lookout meets the same roof as the rope",
        |_| {
            use rogue_shooter_exact::world::{anchor, floor};
            let z = floor(6., 15.71);
            let roof = anchor(6., 15.71, 17., [0., 0., -1.]);
            ConditionValue::new(
                z > 8.4 && roof.is_some_and(|p| (z - p[2]).abs() < 0.06),
                format!("landing {z}, rope {roof:?}"),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "a dash at the Bellows mast glances around the foot without touching the pole",
        |_| {
            use rogue_shooter_exact::{
                motion::{Control, Motion},
                world::floor,
            };
            let (x, y) = (-364.34, 485.71);
            let mut p = Motion::default();
            p.x = x + 0.26;
            p.y = y - 0.93;
            p.z = floor(p.x, p.y);
            let mut nearest = 4f32;
            for i in 0..16 {
                p.step(Control {
                    forward: 1.,
                    sprint: true,
                    dodge: i == 0,
                    ..Control::default()
                });
                nearest = nearest.min((p.x - x).powi(2) + (p.y - y).powi(2));
            }
            ConditionValue::new(
                nearest >= 0.52 * 0.52 && p.y > y + 0.8,
                format!("squared clearance {nearest}, ended at {},{}", p.x, p.y),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "the Sluice Yard ore cart supports a landing and shelters its far side",
        |_| {
            use rogue_shooter_exact::world::{clear, floor, ground};
            let z = floor(211.889, 508.459);
            let rise = z - ground(211.889, 508.459);
            let behind = |h| clear([208., 508.459, h], [216., 508.459, h]);
            ConditionValue::new(
                rise > 1.7 && !behind(z - 0.85) && behind(z + 0.35),
                format!("rise {rise} at {z}"),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "a full pack can climb the Oasis fountain without regrouping across the street",
        |_| {
            use rogue_shooter_exact::{enemies::Horde, world::floor};
            let (x, y) = (-399.55756, -86.774925);
            let top = floor(x, y);
            let mut moved = 0f32;
            let mut on_rim = 0;
            let mut reached = [false; 2];
            for (hit, u) in reached.iter_mut().zip([x, x + 0.42]) {
                let p = [u, y, top];
                let mut h = Horde::default();
                h.spawn(21, p, 0);
                for t in 0..900 {
                    let before = h.bots[15].center();
                    h.tick(p, t);
                    on_rim = on_rim.max(
                        h.bots
                            .iter()
                            .filter(|b| {
                                b.hp > 0
                                    && b.z == top
                                    && (b.x - x).abs() < 0.3
                                    && (b.y - y).abs() < 0.3
                            })
                            .count(),
                    );
                    let b = &h.bots[15];
                    moved = moved
                        .max((before[0] - b.x).abs())
                        .max((before[1] - b.y).abs());
                    *hit |= b.strike > 0;
                }
            }
            ConditionValue::new(
                moved < 0.25 && reached == [true; 2] && on_rim <= 1,
                format!("stride {moved}, centre and edge {reached:?}, {on_rim} on the rim"),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "the Cloud Reach courier carries a grapple as it rolls on the mooring",
        |_| {
            use rogue_shooter_exact::motion::{Control, Motion};
            let mut p = Motion::default();
            p.x = -142.82;
            p.y = 211.87;
            p.z = 100.38 - (p.eye() - p.z);
            p.grounded = false;
            let mut hit = None;
            for tick in 23..=60 {
                p.step(Control {
                    tick,
                    grapple: true,
                    yaw: -0.31,
                    ..Control::default()
                });
                if tick == 23 {
                    hit = p.tether;
                }
            }
            ConditionValue::new(
                hit.zip(p.tether)
                    .is_some_and(|(a, b)| (a[1] - b[1]).abs() > 0.008),
                format!("{hit:?} to {:?}", p.tether),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "the courier wheel advances by the arc it covers on the approach",
        |_| {
            use rogue_shooter_exact::{enemies::Horde, world::floor};
            let mut h = Horde::default();
            let b = &mut h.bots[0];
            b.kind = 4;
            b.hp = 100;
            b.y = -5.;
            b.z = floor(0., b.y);
            let from = b.z;
            for tick in 1..=8 {
                h.tick([0., 2., 0.], tick);
            }
            let b = h.bots[0];
            let step = ((b.animation()[0] as u32 >> 8) & 255) as f32;
            let arc = step * (TAU / 256.) * (b.height() * 0.398);
            let ground = exact_game_core::math::sqrt((b.y + 5.).powi(2) + (b.z - from).powi(2));
            ConditionValue::new(
                arc > 1. && (arc - ground).abs() < 0.016,
                format!("{arc} m over {ground} m"),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "the Storm Port pressure lift crosses the bell once on ascent",
        |_| {
            use rogue_shooter_exact::{
                motion::{Control, Motion},
                world::floor,
            };
            let mut p = Motion::default();
            p.x = 264.;
            p.y = 361.;
            p.z = floor(p.x, p.y);
            let crest = floor(264., 346.);
            let mut over = false;
            let mut bells = 0;
            for tick in 1..=180 {
                p.step(Control {
                    tick,
                    yaw: PI,
                    forward: 1.,
                    tactical: true,
                    ..Control::default()
                });
                over |= p.y < 351. && p.z > crest + 2. && !p.grounded;
                bells += u32::from(p.mode() == "UPDRAFT" && p.z >= crest);
            }
            ConditionValue::new(
                over && bells == 1,
                format!(
                    "reached {:.2}, {:.2} against a lip at {crest} with {bells} bell crossings",
                    p.y, p.z
                ),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "the ore tram leaves the full Rust Ridge run-up unobstructed",
        |_| {
            use rogue_shooter_exact::world::{floor, ground};
            let rise = floor(-332., 545.) - ground(-332., 545.);
            ConditionValue::new(
                rise < 0.01,
                format!("obstruction {rise} metres above the approach"),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "the Storm Port crest has an open line over the spillway",
        |_| {
            use rogue_shooter_exact::world::{anchor, floor};
            let h = floor(264., 346.) + 1.5;
            let hit = anchor(264., 355., h, [0., -1., 0.]);
            ConditionValue::new(
                hit.is_none_or(|[_, y, _]| y < 341.),
                format!("first obstruction {hit:?}"),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "the airborne line under the Titan Gate chimes is open at the jump apex",
        |_| {
            use rogue_shooter_exact::world::{anchor, floor};
            let h = floor(-396., 774.) + 7.2;
            let hit = anchor(-396., 781., h, [0., -1., 0.]);
            ConditionValue::new(
                hit.is_none_or(|[_, y, _]| y < 765.),
                format!("first obstruction {hit:?}"),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "the western road crosses the hillside with both shoulders underfoot",
        |_| {
            use rogue_shooter_exact::world::ground;
            let fall = ground(-475.87, 274.33) - ground(-472.48, 274.02);
            ConditionValue::new(fall.abs() < 1.20, format!("{fall} m across the lane"))
        },
    )))
    .expect(Expect::world(Condition::new(
        "the east road climbs out of the Moonwell without a vertical step",
        |_| {
            use rogue_shooter_exact::world::ground;
            let rise = ground(464., 665.) - ground(460., 664.);
            ConditionValue::new(rise.abs() < 3.55, format!("{rise} m along the road"))
        },
    )))
    .expect(Expect::world(Condition::new(
        "a low line through the Rust Ridge cart lane reaches the depot wall",
        |_| {
            let hit = rogue_shooter_exact::world::anchor(186.4, 486., -3.33, [0., -1., 0.]);
            ConditionValue::new(
                hit.is_some_and(|p| (478.7..479.2).contains(&p[1])),
                format!("{hit:?}"),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "the suspended Bath Exchange plate takes the rope above the east lane",
        |_| {
            let hit = rogue_shooter_exact::world::anchor(0., 0., 6.88, [1., 0., 0.]);
            ConditionValue::new(
                hit.is_some_and(|p| (10.13..10.18).contains(&p[0])),
                format!("street sign {hit:?}"),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "the trees by Shift Change and Vesper keep a lower crown under the gantry sightlines",
        |_| {
            use rogue_shooter_exact::world::anchor;
            let trees = [(-21.74, 482.75, 1.96), (-206.53, 753.90, 21.81)]
                .map(|(x, y, z)| anchor(x, y, z + 13., [0., 0., -1.]).map(|p| p[2] - z));
            ConditionValue::new(
                trees
                    .iter()
                    .all(|h| h.is_some_and(|h| (1.8..6.3).contains(&h))),
                format!("crown heights {trees:?}"),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "the brass riser above the west exchange carries a grapple",
        |_| {
            use rogue_shooter_exact::world::{anchor, floor};
            let line = anchor(-300.66, 84., floor(-303., 91.) + 2.92, [0., 1., 0.]);
            ConditionValue::new(
                line.is_some_and(|p| (89.28..89.42).contains(&p[1])),
                format!("{line:?}"),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "the recessed Court attendants take a line at both offering bowls",
        |_| {
            let hands = [-27.5, 27.5]
                .map(|x| rogue_shooter_exact::world::anchor(x, 659., 33., [0., 1., 0.]));
            ConditionValue::new(
                hands
                    .iter()
                    .all(|h| h.is_some_and(|p| (685.5..686.2).contains(&p[1]))),
                format!("{hands:?}"),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "the canal viaduct carries the grapple just above both banks",
        |_| {
            let hit = rogue_shooter_exact::world::anchor(188.64, 121.09, 55., [0., 0., -1.]);
            ConditionValue::new(
                hit.is_some_and(|p| (27.0..30.0).contains(&p[2])),
                format!("{hit:?}"),
            )
        },
    )))
    .expect(Expect::world(Condition::new(
        "the Exchange has a reachable roof and an open street below it",
        |_| {
            use rogue_shooter_exact::world::{floor, ground};
            let roof = floor(13., 31.) - ground(13., 31.);
            let street = floor(13., 24.) - ground(13., 24.);
            ConditionValue::new(roof > 7. && street == 0., format!("{roof} {street}"))
        },
    )))
    .step(Step::press(P, "build"))
    .step(Step::press(P, "next"))
    .step(Step::press(P, "one"))
    .expect(Expect::world(Condition::new(
        "buying the arc kit freezes the countdown and charges once",
        |read| {
            let s = *read.resource::<State>();
            ConditionValue::new(
                s.choosing && s.credits == 10 && s.wait == 60 && s.weapon == 1,
                format!("{:?}", s.shop),
            )
        },
    )))
    .expect(Expect::pin(Pin::default()))
    .step(Step::press(P, "build"))
    .step(Step::press(P, "cycle"))
    .step(Step::hold(P, "fire", 15))
    .step(Step::press(P, "inspect"))
    .step(Step::advance(35))
    .step(Step::press(P, "reload"))
    .step(Step::advance(8))
    .expect(Expect::world(Condition::new(
        "nine lighter machines arrive on independent approaches",
        |read| {
            let s = *read.resource::<State>();
            let bots = &s.horde.bots;
            ConditionValue::new(
                s.wave == 1
                    && s.horde.remaining() == 9
                    && bots.iter().map(|b| b.hp).sum::<u32>() <= 250
                    && bots[..9].iter().enumerate().all(|(i, b)| {
                        let distance = s.distance([b.x, b.y]);
                        b.hp > 0
                            && (15.5..40.).contains(&distance)
                            && bots[..i]
                                .iter()
                                .all(|other| (other.yaw - b.yaw).abs() > 0.01)
                    }),
                format!("{:?}", s.horde),
            )
        },
    )))
    .step(Step::advance(52))
    .expect(Expect::pin(Pin::default()))
    .step(Step::advance(8))
    .expect(Expect::world(Condition::new(
        "the opening scout commits with enough time for a reaction and dodge",
        |r| {
            let s = r.resource::<State>();
            let left = s
                .horde
                .bots
                .iter()
                .find(|b| b.kind == 0 && b.hp > 0 && b.charge > 0)
                .map_or(0, |b| b.charge);
            ConditionValue::new(
                left >= 34
                    && s.health == 100
                    && s.horde.bots.iter().filter(|b| b.charge > 0).count() <= 3,
                format!("tick {}, {left} ticks left", s.time),
            )
        },
    )))
    .expect(Expect::pin(Pin::default()))
    .step(Step::advance(3))
    .expect(Expect::world(Condition::new(
        "a committed shot sounds one warning before impact",
        |r| {
            let s = r.resource::<State>();
            ConditionValue::new(
                s.events & (1 << 31) != 0,
                format!("time {}, events {}", s.time, s.events),
            )
        },
    )))
    .step(Step::advance(43))
    .step(Step::axis(P, "look", [-0.47, 0.045]))
    .step(Step::axis(P, "look", [0.0, 0.0]))
    .step(Step::press(P, "fire"))
    .expect(Expect::world(Condition::new(
        "the patrol is pursuing during a reload",
        |read| {
            let s = *read.resource::<State>();
            ConditionValue::new(
                s.shots == 4 && s.ammo == 23 && s.horde.remaining() > 0 && s.wave == 1,
                format!("{s:?}"),
            )
        },
    )))
    .expect(Expect::pin(Pin::default()))
    .step(Step::advance(7))
    .step(Step::axis(P, "look", [0.47, -0.045]))
    .step(Step::axis(P, "look", [FRAC_PI_2, 0.0]))
    .step(Step::advance(1))
    .step(Step::axis(P, "look", [0.0; 2]))
    .step(Step::press(P, "fire"))
    .expect(Expect::world(Condition::new(
        "a half turn preserves the shot clock",
        |read| {
            let s = *read.resource::<State>();
            ConditionValue::new(
                (s.yaw.abs() - PI).abs() < 0.0001 && s.shots == 5,
                format!("{s:?}"),
            )
        },
    )))
    .step(Step::axis(P, "move", [0.0, 1.0]))
    .step(Step::hold(P, "sprint", 18))
    .step(Step::press(P, "slide"))
    .step(Step::advance(4))
    .step(Step::press(P, "jump"))
    .step(Step::advance(8))
    .expect(Expect::world(Condition::new(
        "slide jump travels south",
        |read| {
            let s = *read.resource::<State>();
            ConditionValue::new(s.body.y < -2. && !s.body.grounded, format!("{:?}", s.body))
        },
    )))
    .step(Step::press(P, "dodge"))
    .expect(Expect::world(Condition::new(
        "sliding into a jump and dodging in the air starts OVERSLOP",
        |read| {
            let s = read.resource::<State>();
            ConditionValue::new(s.events & (1 << 24) != 0, format!("events {:#x}", s.events))
        },
    )))
    .expect(Expect::pin(Pin::default()))
    .step(Step::axis(P, "move", [0.; 2]))
    .step(Step::advance(1500))
    .expect(Expect::world(Condition::new(
        "the final hit leads to a settled results screen before the retry",
        |r| {
            let s = r.resource::<State>();
            ConditionValue::new(
                s.health == 0 && s.hurt == 156 && s.events == 0,
                format!("HP {}, impact age {}", s.health, s.hurt),
            )
        },
    )))
    .expect(Expect::pin(Pin::default()))
    .step(Step::press(P, "retry"))
    .step(Step::press(P, "build"))
    .step(Step::press(P, "three"))
    .expect(Expect::world(Condition::new(
        "a fresh run can spend its opening credits on Dynamo before the wave",
        |read| {
            let s = read.resource::<State>();
            ConditionValue::new(
                s.choosing
                    && s.shop.tab == 0
                    && s.credits == 0
                    && s.barrier == 18
                    && s.perks == 0
                    && s.wait == 60,
                format!(
                    "shop {:?}, health {}, wave {}, shield {}",
                    s.shop, s.health, s.wave, s.barrier
                ),
            )
        },
    )))
    .expect(Expect::pin(Pin::default()))
    .step(Step::press(P, "build"))
    .step(Step::press(P, "punch"))
    .step(Step::advance(5))
    .expect(Expect::pin(Pin::default()))
    .step(Step::press(P, "fire"))
    .expect(free_hand())
    .step(Step::message(P, "preferences", vec![78, 1, 1, 100, 100, 0, 35, 0, 55, 1]))
    .expect(saved_mix())
    .step(Step::message(P, "picture", vec![75, 1]))
    .step(Step::advance(336))
    .expect(picture_target())
    .expect(Expect::pin(Pin::default()))
    .step(Step::message(P, "duo", exact_game_core::data::encode(&rogue_shooter_exact::online::snapshot(
        1, 3, 0, &rogue_shooter_exact::coop::Squad::new(47,0, exact_game_net::Seats::Four)
    ))))
    .step(Step::press(P,"build"))
    .step(Step::advance(3))
    .expect(Expect::world(Condition::new(
        "the fourth player sees their own build and predicts while waiting for a server frame",
        |read| {
            let s=read.resource::<State>();
            ConditionValue::new(s.choosing && s.time==5 && read.resource::<rogue_shooter_exact::online::Online>().live().is_some_and(|(run,slot)| slot==3 && run.count()==4 && s.body==run.runner(3).body && !run.world.choosing),format!("guest at {}, time {}",s.body.x,s.time))
        },
    )))
    .expect(Expect::pin(Pin::default()))
}

#[test]
fn saving_mid_reload_keeps_both_the_game_and_emitted_events_in_sync() {
    drive().run::<TheGame>().assert();
    let bytes = drive().drive().unwrap().encode();
    let straight = drive_history::<TheGame>(&bytes, History::Uninterrupted).unwrap();
    let loaded = drive_history::<TheGame>(&bytes, History::Loaded).unwrap();
    assert_eq!(straight, loaded);
}

fn game() -> Sim {
    Sim::new::<TheGame>(Args::default(), SEED, IDENTITY).unwrap()
}

fn input(sim: &mut Sim, kind: InputKind) {
    sim.input(InputEvent {
        at: sim.tick(),
        player: P,
        kind,
    })
    .unwrap();
}

fn step(sim: &mut Sim, ticks: u64) -> State {
    sim.step(ticks);
    *sim.world().resource::<State>()
}

fn tap(sim: &mut Sim, action: &str) -> State {
    input(sim, InputKind::Pressed(action.into()));
    input(sim, InputKind::Released(action.into()));
    step(sim, 1)
}

#[test]
fn listener_volume_leaves_the_cues_at_their_authored_levels() {
    use exact_game_audio::Commands;
    use exact_game_core::{Delivery, Policy};
    use rogue_shooter_exact::preferences::Preferences;
    let cues = |master, muted| {
        let mut sim = game();
        let mut delivery = Delivery::new(sim.lifetime());
        sim.send(
            "preferences",
            Preferences {
                master,
                muted,
                ..Default::default()
            },
        )
        .unwrap();
        tap(&mut sim, "punch");
        step(&mut sim, 30);
        tap(&mut sim, "fire");
        Commands::from_delivery(&sim.deliver(&mut delivery, Policy::Live).unwrap())
    };
    let original = cues(100, 0);
    assert!(original.len() >= 2);
    assert_eq!(original, cues(35, 0));
    assert_eq!(original, cues(55, 1));
    assert_eq!(original, cues(0, 0));
}

#[test]
fn reload_audio_follows_the_hands_and_peaks_on_the_refill_frame() {
    use exact_game_audio::{Commands, Mixer, Rendered, Stream};
    use exact_game_core::{Delivery, Policy};

    let mut sim = game();
    let mut delivery = Delivery::new(sim.lifetime());
    tap(&mut sim, "fire");
    sim.deliver(&mut delivery, Policy::Live).unwrap();
    let start = sim.tick();
    assert_eq!(tap(&mut sim, "reload").reload, 1);
    assert_eq!(step(&mut sim, 103).reload, 104);

    // Mix the reload alone so the room loop cannot mask missing movement.
    let cues = sim.deliver(&mut delivery, Policy::Live).unwrap();
    let mut stream = Stream::begin(1, start, 48_000, 60);
    let mut mixer = Mixer::new(48_000, &rogue_shooter_exact::audio::sounds());
    mixer
        .push(&stream.batch(Commands::from_delivery(&cues)))
        .unwrap();
    let mut mix = Rendered::default();
    mixer.render(start..sim.tick(), 60, &mut mix).unwrap();
    let levels = mix.master();
    assert!(levels.iter().all(|l| l.clipped == 0));
    let loudest = |first: usize, last: usize| {
        (first..=last)
            .max_by(|&a, &b| levels[a - 1].rms.total_cmp(&levels[b - 1].rms))
            .unwrap()
    };
    assert!(levels[..16].iter().any(|l| l.rms > 0.01), "silent reach");
    assert_eq!(loudest(1, 48), 26);
    assert_eq!(loudest(1, 104), 72);
    let finish = loudest(81, 104);
    assert!((93..=96).contains(&finish));

    // Keep the two closing beats distinct even when the whole cue is remixed.
    let first = levels[loudest(82, 89) - 1].rms;
    let gap = levels[loudest(91, 92) - 1].rms;
    assert!(first > levels[finish - 1].rms * 0.35, "missing first click");
    assert!(gap < first * 0.3, "closing clicks run together");
}

#[test]
fn sustained_fire_waits_seven_ticks_and_resumes_after_auto_reload() {
    let mut sim = game();
    input(&mut sim, InputKind::Pressed("fire".into()));
    let s = step(&mut sim, 7);
    assert_eq!((s.shots, s.flash), (1, 6));
    let s = step(&mut sim, 1);
    assert_eq!((s.shots, s.flash), (2, 0));
    let s = step(&mut sim, 154);
    assert_eq!((s.shots, s.ammo, s.flash), (24, 0, 0));
    let last = step(&mut sim, 6);
    assert_eq!((last.flash, last.reload), (6, 0));
    let s = step(&mut sim, 71);
    assert_eq!((s.reload, s.ammo), (71, 0));
    let s = step(&mut sim, 1);
    assert_eq!((s.reload, s.ammo), (72, 24));
    let s = step(&mut sim, 32);
    assert_eq!((s.reload, s.shots), (104, 24));
    let s = step(&mut sim, 1);
    assert_eq!((s.reload, s.shots, s.ammo), (0, 25, 23));
}

#[test]
fn inspect_ends_on_time_and_can_be_interrupted_by_both_actions() {
    let mut sim = game();
    assert_eq!(tap(&mut sim, "inspect").inspect, 1);
    assert_eq!(step(&mut sim, 143).inspect, 144);
    assert_eq!(step(&mut sim, 1).inspect, 0);
    tap(&mut sim, "inspect");
    let s = tap(&mut sim, "fire");
    assert_eq!((s.inspect, s.shots, s.ammo), (0, 1, 23));
    tap(&mut sim, "inspect");
    let s = tap(&mut sim, "reload");
    assert_eq!((s.inspect, s.reload), (0, 1));
    step(&mut sim, 40);
    assert_eq!(tap(&mut sim, "inspect").inspect, 0);
    assert_eq!(tap(&mut sim, "fire").shots, 1);
    let s = step(&mut sim, 29);
    assert_eq!((s.reload, s.ammo), (72, 24));
}

#[test]
fn walking_and_vertical_look_stay_bounded_and_settle_after_release() {
    let mut sim = game();
    input(&mut sim, InputKind::Axis("move".into(), [1.0, 1.0]));
    let s = step(&mut sim, 90);
    assert!(s.body.x > 2. && s.body.y > 1.5);
    assert!(s.stride > 0.0);
    input(&mut sim, InputKind::Axis("move".into(), [0.0; 2]));
    input(&mut sim, InputKind::Axis("look".into(), [1.0, -1.0]));
    let s = step(&mut sim, 1);
    assert_eq!((s.yaw, s.pitch), (1.0, -1.0));
    assert!(s.sway_x.abs() > 0.0 && s.sway_y.abs() > 0.0);
    let down = step(&mut sim, 3);
    assert!((-FRAC_PI_2..-1.5).contains(&down.pitch));
    input(&mut sim, InputKind::Axis("look".into(), [0.0, 1.0]));
    let up = step(&mut sim, 4);
    assert!((1.5..FRAC_PI_2).contains(&up.pitch));
    input(&mut sim, InputKind::Axis("look".into(), [0.0; 2]));
    let s = step(&mut sim, 60);
    assert!(s.walk < 0.001 && s.sway_x.abs() < 0.001 && s.sway_y.abs() < 0.001);
}

#[test]
fn turning_across_the_wrap_keeps_sway_in_the_direction_of_motion() {
    for direction in [-1.0, 1.0] {
        let mut sim = game();
        input(
            &mut sim,
            InputKind::Axis("look".into(), [direction * (PI - 0.01), 0.0]),
        );
        step(&mut sim, 1);
        input(&mut sim, InputKind::Axis("look".into(), [0.0; 2]));
        step(&mut sim, 60);
        input(
            &mut sim,
            InputKind::Axis("look".into(), [direction * 0.02, 0.0]),
        );
        let s = step(&mut sim, 1);
        assert!((s.yaw + direction * (PI - 0.01)).abs() < 0.0001);
        assert!(s.sway_x * direction > 0.0);
    }
}

fn picture_target() -> Expect {
    Expect::world(Condition::new(
        "the adaptive scene stays at three quarters across a save",
        |read| {
            let picture = *read.resource::<Picture>();
            ConditionValue::new(
                picture.scale == 75 && picture.adaptive == 1,
                format!("picture {picture:?}"),
            )
        },
    ))
}

#[test]
fn scene_scale_rejects_a_missing_change_and_never_affects_the_run() {
    let trial = |payload| {
        Scenario::new("scale the world", start())
            .step(Step::message(P, "picture", payload))
            .expect(picture_target())
            .run::<TheGame>()
    };
    assert!(!trial(vec![100, 0]).passed());
    trial(vec![75, 1]).assert();
    let (mut fixed, mut dynamic) = (game(), game());
    for (payload, scale, adaptive) in [
        (vec![0, 1], 45, 1),
        (vec![255, 255], 100, 1),
        (vec![60, 0], 60, 0),
        (vec![0], 60, 0),
    ] {
        input(
            &mut dynamic,
            InputKind::Message(exact_game_core::Inbound {
                topic: "picture".into(),
                payload,
            }),
        );
        assert_eq!(step(&mut fixed, 90), step(&mut dynamic, 90));
        assert_eq!(
            *dynamic.world().resource::<Picture>(),
            Picture {
                scale,
                adaptive,
                ..Picture::default()
            }
        );
    }
}

#[test]
fn render_options_are_atomic_local_and_bounded() {
    let (mut fixed, mut dynamic) = (game(), game());
    let lean = Picture {
        scale: 85,
        adaptive: 1,
        lighting: 0,
        sky: 1,
        ink: 0,
        textures: 0,
        smoothing: 0,
    };
    for (payload, expected) in [
        (vec![85, 1, 0, 1, 0, 0, 0], lean),
        (vec![100, 0, 2, 2, 2, 1], lean),
        (
            vec![255; 7],
            Picture {
                adaptive: 1,
                ..Picture::default()
            },
        ),
        (vec![85, 1, 0, 1, 0, 0, 0], lean),
        (vec![100, 0], Picture::default()),
    ] {
        input(
            &mut dynamic,
            InputKind::Message(exact_game_core::Inbound {
                topic: "picture".into(),
                payload,
            }),
        );
        assert_eq!(step(&mut fixed, 7), step(&mut dynamic, 7));
        assert_eq!(*dynamic.world().resource::<Picture>(), expected);
    }
}

fn saved_mix() -> Expect {
    Expect::world(Condition::new(
        "mute keeps both chosen levels through a save",
        |read| {
            let p = read.resource::<State>().prefs;
            ConditionValue::new(
                p.music == 35 && p.master == 55 && p.muted == 1 && p.volume() == 0.,
                format!("settings {p:?}"),
            )
        },
    ))
}

#[test]
fn pause_mute_retains_the_mix_and_rejects_a_seeded_missing_change() {
    let trial = |payload| {
        Scenario::new("configure sound", start())
            .step(Step::message(P, "preferences", payload))
            .expect(saved_mix())
            .run::<TheGame>()
    };
    assert!(!trial(vec![78, 1, 1, 100, 100, 0, 100, 0, 100, 0]).passed());
    trial(vec![78, 1, 1, 100, 100, 0, 35, 0, 55, 1]).assert();
}

fn free_hand() -> Expect {
    Expect::world(Condition::new(
        "the left glove owns this beat, with no shot or ammunition spent",
        |read| {
            let s = read.resource::<State>();
            ConditionValue::new(
                s.shots == 0 && s.ammo == s.capacity() && s.punch == 7,
                format!("shots {}, ammo {}, tick {}", s.shots, s.ammo, s.time),
            )
        },
    ))
}

fn punch_trial(first: &str) -> Scenario {
    Scenario::new("one free punch before the first wave", start())
        .step(Step::press(P, first))
        .step(Step::advance(5))
        .step(Step::press(P, "fire"))
        .expect(free_hand())
}

#[test]
fn punch_takes_the_glove_and_rejects_a_seeded_missed_input() {
    assert!(!punch_trial("jump").run::<TheGame>().passed());
    punch_trial("punch").run::<TheGame>().assert();
}

fn movement_trial(forward: f32) -> Scenario {
    Scenario::new("cross the junction", start())
        .step(Step::axis(P, "move", [0., forward]))
        .step(Step::hold(P, "tactical", 85))
        .expect(Expect::world(Condition::new(
            "the first pack has converged",
            |read| {
                let s = *read.resource::<State>();
                ConditionValue::new(
                    s.wave == 1 && s.body.y > 12. && s.horde.remaining() > 0,
                    format!("{:?}", s.body),
                )
            },
        )))
}

#[test]
fn players_can_move_through_the_opening_encounter() {
    movement_trial(1.).run::<TheGame>().assert();
}

#[test]
fn seeded_standstill_is_refused() {
    assert!(!movement_trial(0.).run::<TheGame>().passed());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn captured_motion_aims_for_one_tick_and_focus_loss_releases_fire() -> Result<(), String> {
    use exact_game_input::PointerButton;
    use exact_game_native::{Event, World, VIEW};
    let mut session = exact_game_native::Start::<TheGame>::new(IDENTITY, Args::default())
        .seed(SEED)
        .session(None)?;
    session.attach(VIEW, [960.0, 540.0], 1.0)?;
    let mut host = World::new(session, Some(bindings()), Box::new(()))?;
    host.arrive()?;
    host.resume_live()?;
    host.apply(Event::PointerLock(true))?;
    host.apply(Event::Motion([170.0, -31.0]))?;
    host.apply(Event::Button(PointerButton::Left, true))?;
    host.session.advance(1)?;
    let hit = *host.sim().world().resource::<State>();
    assert_eq!(hit.shots, 1);
    assert!((hit.yaw - 0.425).abs() < 0.0001 && (hit.pitch - 0.0775).abs() < 0.0001);
    host.session.advance(1)?;
    host.apply(Event::Focus(false))?;
    host.session.advance(12)?;
    let after = *host.sim().world().resource::<State>();
    assert_eq!((after.yaw, after.pitch), (hit.yaw, hit.pitch));
    assert_eq!(after.shots, 1);
    host.apply(Event::Focus(true))?;
    host.apply(Event::PointerLock(true))?;
    // Two samples in one tick travel several window widths, then reverse.
    for direction in [1.0, -1.0] {
        for _ in 0..2 {
            host.apply(Event::Motion([direction * 2000.0, 0.0]))?;
        }
        host.session.advance(1)?;
        let yaw = host.sim().world().resource::<State>().yaw;
        let expected = if direction > 0.0 {
            hit.yaw + 10.0 - 2.0 * TAU
        } else {
            hit.yaw
        };
        assert!((yaw - expected).abs() < 0.0001, "{yaw} vs {expected}");
    }
    Ok(())
}

#[test]
fn glove_check_returns_to_ready_and_does_not_consume_ammo() {
    let mut sim = game();
    assert_eq!(tap(&mut sim, "gloves").gloves, 1);
    assert_eq!(step(&mut sim, 155).gloves, 156);
    let ready = step(&mut sim, 1);
    assert_eq!((ready.gloves, ready.ammo), (0, 24));
    tap(&mut sim, "gloves");
    let shot = tap(&mut sim, "fire");
    assert_eq!((shot.gloves, shot.ammo), (0, 23));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn idle_motion_requests_another_native_frame() -> Result<(), String> {
    use exact_game_native::{World, VIEW};
    use exact_game_web::WebGame;
    let mut session = exact_game_native::Start::<TheGame>::new(IDENTITY, Args::default())
        .seed(SEED)
        .producers(TheGame::producers)
        .session(None)?;
    session.attach(VIEW, [640.0, 360.0], 1.0)?;
    let mut host = World::new(session, Some(bindings()), Box::new(()))?;
    host.arrive()?;
    host.resume_live()?;
    host.session.advance(1)?;
    host.draw(1.0, false, &mut |_| {})?;
    assert!(host.session.wants_frame(VIEW)?);
    Ok(())
}

#[test]
fn interrupting_a_stretch_brings_the_smg_back_before_a_tap_fires() {
    let mut sim = game();
    tap(&mut sim, "gloves");
    step(&mut sim, 57);
    assert_eq!(tap(&mut sim, "fire").shots, 0);
    let shot = step(&mut sim, 10);
    assert_eq!(
        (shot.shots, shot.ammo, shot.gloves, shot.flash),
        (1, 23, 0, 0)
    );
    assert_eq!(step(&mut sim, 10).shots, 1);
}

#[test]
fn shop_equips_a_new_weapon_but_swapping_never_refills_ammo() {
    let mut sim = game();
    tap(&mut sim, "build");
    tap(&mut sim, "next");
    let loot = tap(&mut sim, "one");
    assert_eq!((loot.credits, loot.weapon, loot.inventory), (10, 1, 3));
    let denied = tap(&mut sim, "two");
    assert_eq!(
        (denied.credits, denied.weapon, denied.inventory),
        (10, 1, 3)
    );
    tap(&mut sim, "build");
    let left = tap(&mut sim, "fire").ammo;
    assert_eq!(tap(&mut sim, "cycle").weapon, 0);
    let back = tap(&mut sim, "cycle");
    assert_eq!((back.weapon, back.ammo), (loot.weapon, left));
}

#[test]
fn run_pause_stops_all_motion_and_the_director() {
    let mut sim = game();
    input(&mut sim, InputKind::Axis("move".into(), [0., 1.]));
    step(&mut sim, 20);
    let stop = tap(&mut sim, "pause");
    assert!(stop.paused);
    assert_eq!(step(&mut sim, 150), stop);
    assert!(!tap(&mut sim, "pause").paused);
    assert!(step(&mut sim, 10).body.y > stop.body.y);
}

#[test]
fn a_fatal_hit_plays_once_then_only_the_fall_clock_advances() {
    use exact_game_audio::{Commands, Mixer, Rendered, SoundId, Stream};
    use exact_game_core::{Delivery, Policy};
    let mut sim = game();
    let mut delivery = Delivery::new(sim.lifetime());
    for _ in 0..1800 {
        if sim.world().resource::<State>().health == 0 {
            break;
        }
        sim.deliver(&mut delivery, Policy::Live).unwrap();
        sim.step(1);
    }
    let lost = *sim.world().resource::<State>();
    assert_eq!((lost.health, lost.hurt), (0, 0));
    let start = exact_game_core::Tick(sim.tick().0 - 1);
    let mut expected = lost;
    expected.events = 0;
    for age in [12, 51, 52, 96, 156, 210] {
        let elapsed = sim.tick().0 - start.0 - 1;
        let got = step(&mut sim, age - elapsed);
        expected.hurt = age.min(156) as u32;
        assert_eq!(got.hurt, expected.hurt);
        assert_eq!(got, expected);
    }
    let cues = sim.deliver(&mut delivery, Policy::Live).unwrap();
    let mut stream = Stream::begin(1, start, 48_000, 60);
    let mut mixer = Mixer::new(48_000, &rogue_shooter_exact::audio::sounds());
    mixer
        .push(&stream.batch(Commands::from_delivery(&cues)))
        .unwrap();
    let mut mix = Rendered::default();
    mixer.render(start..sim.tick(), 60, &mut mix).unwrap();
    let names: Vec<_> = mix.sounds.iter().map(|s| s.sound).collect();
    assert_eq!(names, [SoundId::named("fall"), SoundId::named("blackout")]);
    let levels = mix.master();
    assert!(levels.iter().all(|m| m.clipped == 0));
    for range in [0..9, 52..62, 82..107] {
        assert!(levels[range].iter().any(|m| m.rms > 0.012));
    }
    assert!(levels[156..].iter().all(|m| m.rms < 0.0001));
    let fresh = tap(&mut sim, "retry");
    assert_eq!((fresh.health, fresh.wave, fresh.events), (100, 0, 0));
}

#[test]
fn offscreen_warnings_have_a_reaction_window_and_share_one_sound_budget() {
    let mut sim = game();
    input(&mut sim, InputKind::Axis("look".into(), [FRAC_PI_2, 0.]));
    step(&mut sim, 2);
    input(&mut sim, InputKind::Axis("look".into(), [0.; 2]));
    let mut last = None;
    let mut hits = 0;
    let mut warnings = 0;
    for _ in 0..900 {
        let s = step(&mut sim, 1);
        if s.health == 0 {
            break;
        }
        if s.events & (1 << 31) != 0 {
            if let Some(previous) = last {
                assert!(s.time - previous >= 36, "stacked warning at {}", s.time);
            }
            last = Some(s.time);
            warnings += 1;
            if warnings == 1 {
                let b = s
                    .horde
                    .bots
                    .iter()
                    .find(|b| b.hp > 0 && (24..=32).contains(&b.charge))
                    .expect("a committed attack");
                let [x, y, _] = s.direction();
                assert!((b.x - s.body.x) * x + (b.y - s.body.y) * y < 0.);
                let held = tap(&mut sim, "build");
                let rest = step(&mut sim, 60);
                assert_eq!((held.time, rest.time, rest.events), (s.time, s.time, 0));
                tap(&mut sim, "build");
            }
        }
        if s.hurt == 0 {
            if hits == 0 {
                let before = last.expect("the opening shot from outside the view needs a warning");
                assert!((30..=36).contains(&(s.time - before)));
            }
            hits += 1;
        }
    }
    assert!(
        warnings >= 3 && hits >= 6,
        "hits {hits}, warnings {warnings}"
    );
}

#[test]
fn the_arena_starts_even_if_the_player_stands_still() {
    let trial = |ticks| {
        Scenario::new("automatic first round", start())
            .step(Step::advance(ticks))
            .expect(Expect::world(Condition::new(
                "round one arrives on the countdown",
                |r| {
                    let s = *r.resource::<State>();
                    ConditionValue::new(
                        s.wave == 1 && s.horde.remaining() == 9,
                        format!("wave {}", s.wave),
                    )
                },
            )))
    };
    assert!(!trial(59).run::<TheGame>().passed());
    trial(60).run::<TheGame>().assert();
}

#[test]
fn survey_freezes_combat_and_preserves_the_wallet() {
    let mut sim = game();
    input(&mut sim, InputKind::Axis("move".into(), [0., 1.]));
    let at = step(&mut sim, 15);
    assert_eq!(at.credits, 100);
    let frozen = tap(&mut sim, "map");
    assert!(frozen.map);
    assert_eq!(frozen.time, at.time);
    assert_eq!(step(&mut sim, 140), frozen);
    let open = tap(&mut sim, "map");
    assert!(!open.map);
    assert!(step(&mut sim, 1).body.y > at.body.y);
}

#[test]
fn held_slide_carries_a_walking_jump_through_touchdown() {
    for held in [false, true] {
        let mut sim = game();
        input(&mut sim, InputKind::Axis("move".into(), [0., 1.]));
        step(&mut sim, 13);
        assert!(!tap(&mut sim, "jump").body.grounded);
        if held {
            input(&mut sim, InputKind::Pressed("slide".into()));
        }
        let air = step(&mut sim, 12);
        assert!(!air.body.grounded);
        let landed = (0..80)
            .map(|_| step(&mut sim, 1))
            .find(|s| s.body.grounded)
            .unwrap();
        assert_eq!(landed.body.mode() == "SLIDE", held);
    }
}

#[test]
fn opening_a_build_freezes_the_run_including_the_next_wave() {
    let mut sim = game();
    let opened = tap(&mut sim, "build");
    assert!(opened.choosing);
    let held = step(&mut sim, 90);
    assert_eq!((held.time, held.wait, held.wave), (0, 60, 0));
    assert!(!tap(&mut sim, "build").choosing);
    assert_eq!(step(&mut sim, 60).wave, 1);
}

#[test]
fn a_held_mouse_click_on_resume_cannot_spend_a_shot_or_turn_the_camera() {
    let mut sim = game();
    let first = tap(&mut sim, "build");
    input(&mut sim, InputKind::Axis("look".into(), [-0.34, 0.6]));
    assert_eq!(tap(&mut sim, "fire").shop.tab, 1);
    input(&mut sim, InputKind::Axis("look".into(), [-0.56, -0.6]));
    let bought = tap(&mut sim, "fire");
    assert_eq!((bought.weapon, bought.credits), (1, 10));
    input(&mut sim, InputKind::Axis("look".into(), [2., 0.83]));
    input(&mut sim, InputKind::Pressed("fire".into()));
    assert!(!step(&mut sim, 1).choosing);
    input(&mut sim, InputKind::Axis("look".into(), [0.; 2]));
    let resumed = step(&mut sim, 10);
    assert_eq!((resumed.shots, resumed.ammo), (0, 16));
    assert_eq!((resumed.yaw, resumed.pitch), (first.yaw, first.pitch));
    input(&mut sim, InputKind::Released("fire".into()));
    step(&mut sim, 1);
    assert_eq!(tap(&mut sim, "fire").shots, 1);
}

#[test]
fn reroll_costs_increase_and_a_declined_purchase_preserves_the_offer() {
    let mut sim = game();
    tap(&mut sim, "build");
    let rolled = tap(&mut sim, "reload");
    assert_eq!((rolled.credits, rolled.reroll_price()), (80, 30));
    let next = tap(&mut sim, "reload");
    assert_eq!((next.credits, next.reroll_price()), (50, 40));
    let denied = tap(&mut sim, "nine");
    assert_eq!(denied.credits, next.credits);
    assert_eq!(denied.shop.sold, 0);
    assert_eq!(denied.offer(8).id, next.offer(8).id);
    assert_eq!(denied.shop.message(), "NOT ENOUGH CR");
}

#[test]
fn pause_options_do_not_move_the_player_or_advance_a_wave() {
    let mut sim = game();
    let paused = tap(&mut sim, "pause");
    assert!(paused.paused);
    tap(&mut sim, "options");
    let changed = tap(&mut sim, "more");
    assert_eq!(changed.time, paused.time);
    assert_eq!(changed.wait, paused.wait);
    assert_eq!(changed.body, paused.body);
    assert!(changed.options.open);
    assert_eq!(changed.prefs.fov, paused.prefs.fov + 2);
    assert!(tap(&mut sim, "options").paused);
    assert!(!tap(&mut sim, "pause").paused);
}

#[test]
fn web_preferences_clamp_and_apply_to_both_look_axes() {
    use rogue_shooter_exact::preferences::Preferences;
    let mut sim = game();
    sim.send(
        "preferences",
        Preferences {
            fov: 255,
            detail: 250,
            shadows: 0,
            motion: 0,
            sensitivity: 150,
            invert: 1,
            music: 30,
            hook: 2,
            master: 255,
            muted: 3,
        },
    )
    .unwrap();
    input(&mut sim, InputKind::Axis("look".into(), [0.25, 0.5]));
    let s = step(&mut sim, 1);
    assert_eq!((s.prefs.fov, s.prefs.detail, s.prefs.shadows), (96, 2, 0));
    assert_eq!((s.yaw, s.pitch), (0.375, -0.75));
    assert_eq!((s.prefs.music, s.prefs.master, s.prefs.muted), (30, 100, 1));
}

#[test]
fn selecting_a_new_grapple_key_preserves_build_navigation() {
    let mut sim = game();
    sim.send(
        "preferences",
        rogue_shooter_exact::preferences::Preferences {
            hook: 1,
            ..Default::default()
        },
    )
    .unwrap();
    input(&mut sim, InputKind::Axis("look".into(), [-0.409, 0.361]));
    assert!(tap(&mut sim, "next").body.tether.is_none());
    input(&mut sim, InputKind::Axis("look".into(), [0., 0.]));
    tap(&mut sim, "build");
    assert_eq!(tap(&mut sim, "next").shop.tab, 1);
    tap(&mut sim, "build");
    assert!(tap(&mut sim, "hook_z").body.tether.is_some());
}

#[test]
fn every_arsenal_card_equips_and_uses_its_own_stock() {
    for (weapon, card) in ["one", "two", "three", "four", "five", "six", "seven"]
        .into_iter()
        .enumerate()
    {
        let mut sim = game();
        tap(&mut sim, "build");
        tap(&mut sim, "next");
        let s = tap(&mut sim, card);
        assert_eq!(s.weapon, weapon as u32 + 1, "card {card} was unreachable");
        let full = s.ammo;
        assert_eq!(full, s.capacity());
        tap(&mut sim, "build");
        let used = tap(&mut sim, "fire");
        assert_eq!(used.shots, 1);
        assert_eq!(used.ammo, full - u32::from(s.weapon != 6));
        let starter = tap(&mut sim, "cycle");
        assert_eq!((starter.weapon, starter.ammo), (0, 24));
        let back = tap(&mut sim, "cycle");
        assert_eq!((back.weapon, back.ammo), (s.weapon, used.ammo));
        let reload = tap(&mut sim, "reload");
        if s.weapon == 6 {
            assert_eq!(reload.reload, 0);
        } else {
            assert_eq!(reload.reload, 1);
            let ready = step(&mut sim, 155);
            assert_eq!((ready.ammo, ready.reload), (full, 0));
        }
    }
}

#[test]
fn fang_gauge_follows_the_shared_recovery_when_swapping() {
    let mut sim = game();
    for action in ["build", "next", "six", "build", "fire", "cycle"] {
        tap(&mut sim, action);
    }
    let switched = tap(&mut sim, "cycle");
    assert_eq!(switched.weapon, 6);
    assert!(switched.slash_ready() < 0.2);
    assert_eq!(tap(&mut sim, "fire").shots, 1);
    assert_eq!(step(&mut sim, 15).slash_ready(), 1.);
    assert_eq!(tap(&mut sim, "fire").shots, 2);
}

#[test]
fn defenses_are_mixed_into_mods_and_purchases_do_not_unpause() {
    for (key, price, name) in [
        ("two", 85, "MEND"),
        ("four", 90, "PACEMAKER"),
        ("eight", 95, "SIPHON"),
        ("three", 100, "DYNAMO"),
        ("seven", 95, "FAILSAFE"),
    ] {
        let mut sim = game();
        let page = tap(&mut sim, "build");
        assert_eq!(page.shop.tab, 0);
        assert_eq!(page.offer(1).name, "MEND");
        assert_eq!(page.offer(2).name, "DYNAMO");
        assert_eq!(page.offer(5).name, "BACKFEED");
        for i in [0, 4, 8] {
            assert_eq!(page.offer(i).status, "BUY");
        }
        let bought = tap(&mut sim, key);
        assert_eq!(
            (bought.defense.count(), bought.credits, bought.perks),
            (1, 100 - price, 0),
            "{name}"
        );
        assert_eq!(bought.shop.message(), "DEFENSE INSTALLED");
        let denied = tap(&mut sim, key);
        assert_eq!(denied.shop.message(), "NOT ENOUGH CR");
        assert_eq!(denied.credits, bought.credits);
        assert_eq!(denied.defense, bought.defense);
        assert_eq!(step(&mut sim, 100).wait, 60);
        assert_eq!(tap(&mut sim, "dodge").shop.tab, 2);
        assert_eq!(tap(&mut sim, "next").shop.tab, 0);
        assert_eq!(tap(&mut sim, "cycle").shop.tab, 2);
        assert_eq!(tap(&mut sim, "dodge").shop.tab, 1);
        assert_eq!(tap(&mut sim, "dodge").shop.tab, 0);
        let resumed = tap(&mut sim, "build");
        assert_eq!(
            (resumed.time, resumed.shots, resumed.body.tether),
            (0, 0, None)
        );
    }
}

#[test]
fn captured_mouse_can_install_dynamo_and_leave_without_a_shot() {
    let mut sim = game();
    tap(&mut sim, "build");
    input(&mut sim, InputKind::Axis("look".into(), [0.9, 0.35]));
    let bought = tap(&mut sim, "fire");
    assert_eq!((bought.credits, bought.barrier), (0, 18));
    input(&mut sim, InputKind::Axis("look".into(), [0.2, 0.47]));
    let resumed = tap(&mut sim, "fire");
    assert!(!resumed.choosing);
    assert_eq!((resumed.shots, resumed.time), (0, 0));
}

#[test]
fn punch_is_available_in_every_slot_and_hands_back_the_same_loadout() {
    for (id, key) in [
        "eight", "one", "two", "three", "four", "five", "six", "seven",
    ]
    .into_iter()
    .enumerate()
    {
        let mut sim = game();
        for action in ["build", "next", key, "build"] {
            tap(&mut sim, action);
        }
        let windup = tap(&mut sim, "punch");
        assert_eq!((windup.weapon as usize, windup.punch), (id, 1));
        let held = step(&mut sim, 8);
        assert_eq!((held.punch, held.shots), (9, 0));
        let pause = tap(&mut sim, "pause");
        assert_eq!(step(&mut sim, 10), pause);
        tap(&mut sim, "pause");
        let ready = step(&mut sim, 15);
        assert_eq!(
            (ready.punch, ready.weapon, ready.ammo, ready.reload),
            (0, id as u32, windup.ammo, 0)
        );
        assert_eq!(tap(&mut sim, "fire").shots, 1);
    }
}

#[test]
fn punch_pauses_an_empty_reload_either_side_of_refill_and_remembers_a_reload_tap() {
    for start in [25, 72, 92] {
        let mut sim = game();
        input(&mut sim, InputKind::Pressed("fire".into()));
        let empty = step(&mut sim, 162);
        assert_eq!(empty.ammo, 0);
        input(&mut sim, InputKind::Released("fire".into()));
        let before = step(&mut sim, 6 + start);
        assert_eq!(before.reload, start as u32);
        tap(&mut sim, "punch");
        let held = step(&mut sim, 23);
        assert_eq!((held.reload, held.ammo), (before.reload, before.ammo));
        assert_eq!(step(&mut sim, 1).reload, before.reload + 1);
        let done = step(&mut sim, 104 - start);
        assert_eq!((done.shots, done.ammo, done.reload), (24, 24, 0));
    }
    let mut sim = game();
    tap(&mut sim, "fire");
    tap(&mut sim, "punch");
    tap(&mut sim, "reload");
    assert_eq!(step(&mut sim, 23).reload, 1);
}

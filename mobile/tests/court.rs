//! Run through the first Court on a landscape phone. Use the same two touch
//! IDs for the entire run. There is no keyboard, aim override or state mutation.
use exact_game_session::core::math::{atan2, sin_cos, sqrt};
use game::{build::ROLLING, handheld::Phase::*, world, State};
use overslop_mobile::play::Play;
use std::{
    f32::consts::{PI, TAU},
    fmt::Write,
};

const WIDTH: f32 = 1800.;
const RIGHT: f32 = WIDTH - 90.;

struct Pilot {
    play: Play,
    frame: u32,
    script: Option<String>,
}

impl Pilot {
    fn state(&self) -> State {
        self.play.state()
    }

    fn touch(&mut self, id: u64, phase: game::handheld::Phase, [x, y]: [f32; 2]) {
        self.play.touch(id, phase, [x, y]);
        if let Some(text) = &mut self.script {
            let phase = match phase {
                Down => "down",
                Move => "move",
                Up => "up",
                Cancel => "cancel",
            };
            writeln!(text, "{} {id} {phase} {x} {y}", self.frame).unwrap();
        }
    }

    fn tick(&mut self) {
        let pcm = self.play.tick().unwrap();
        assert_eq!(pcm.len(), 1600);
        assert!(pcm.iter().all(|v| v.is_finite()));
        self.frame += 1;
    }
}

fn tap(game: &mut Pilot, x: f32, y: f32) {
    game.touch(2, Down, [x, y]);
    game.touch(2, Up, [x, y]);
    game.tick();
}

fn buy(game: &mut Pilot, tab: u8, slot: usize) {
    if game.state().shop.tab != tab {
        tap(game, 501. + 399. * tab as f32, 185.);
    }
    let before = game.state();
    assert!(before.choosing && before.shop.tab == tab);
    let offer = before.offer(slot);
    if offer.price == 0 || offer.price > before.credits {
        return;
    }
    match tab {
        0 => tap(
            game,
            501. + 399. * (slot % 3) as f32,
            304. + 147. * (slot / 3) as f32,
        ),
        1 => tap(game, 451., 350.),
        _ => tap(game, 501., 465.),
    }
    assert_eq!(
        before.credits - game.state().credits,
        offer.price,
        "{}",
        offer.name
    );
}

fn shop(game: &mut Pilot) {
    let before = game.state();
    tap(game, 233., 139.);
    if before.wave == 0 {
        buy(game, 0, 2); // Dynamo
    } else {
        if before.tier[1] == 0 {
            buy(game, 1, 0);
        }
        if game.state().power == 0 {
            buy(game, 2, 0);
        }
        if game.state().power != 0 {
            if before.defense.count() < 2 {
                buy(game, 0, 3); // Pacemaker
            }
            if before.tier[1] < 3 {
                buy(game, 1, 0);
            }
            if before.perks.count_ones() < 8 {
                if game.state().shop.tab != 0 {
                    tap(game, 501., 185.);
                }
                let s = game.state();
                let slot = ROLLING
                    .into_iter()
                    .min_by_key(|&i| {
                        [11, 1, 17, 8, 9, 10, 4, 3]
                            .iter()
                            .position(|&id| id == s.offer(i).id)
                            .unwrap_or(99)
                    })
                    .unwrap();
                buy(game, 0, slot);
            } else {
                buy(game, 0, 2);
                buy(game, 0, 3);
                buy(game, 2, 0);
            }
        }
    }
    tap(game, 1395., 83.);
    assert!(!game.state().choosing);
    assert_eq!(before.time, game.state().time);
}

#[derive(Default)]
struct Thumbs {
    start: Option<[f32; 2]>,
    finger: [f32; 2],
    moving: bool,
}

impl Thumbs {
    fn fight(&mut self, game: &mut Pilot, s: &State) {
        // Circle each fight on the analog stick, turning independently.
        let (u, v) = sin_cos(s.time as f32 * 0.021);
        let dx = 8. * u - s.body.x;
        let dy = if s.in_court() { 710. } else { -6. } + 8. * v - s.body.y;
        let (a, b) = sin_cos(s.yaw);
        let k = 142. / sqrt(dx * dx + dy * dy).max(0.01);
        if !self.moving {
            game.touch(1, Down, [272., 528.]);
            self.moving = true;
        }
        game.touch(
            1,
            Move,
            [272. + k * (dx * b - dy * a), 528. - k * (dx * a + dy * b)],
        );

        let live = s.horde.bots.iter().filter(|b| b.hp > 0);
        let target = live
            .clone()
            .filter(|b| world::clear(s.eye(), b.center()))
            .min_by_key(|b| {
                (
                    b.kind >= 12,
                    b.hp == b.max_hp,
                    (s.distance([b.x, b.y]) * 10.) as u32,
                )
            });
        let mut turn = [0.; 2];
        let mut button = [1090., 412.];
        if let Some(b) = target {
            let [x, y, z] = s.eye();
            let [tx, ty, tz] = b.center();
            let point = [tx, ty, tz + b.height() * 0.32];
            let height = if world::clear(s.eye(), point) {
                point[2]
            } else {
                tz
            };
            let yaw = (atan2(tx - x, ty - y) - s.yaw + PI).rem_euclid(TAU) - PI;
            let pitch =
                atan2(height - z, sqrt((tx - x) * (tx - x) + (ty - y) * (ty - y))) - s.pitch;
            turn = [yaw, -pitch].map(|x| x.clamp(-0.13, 0.13) / 0.0036);
            if yaw.abs().max(pitch.abs()) <= 0.13 {
                button = if s.power > 0 && s.cast.kind == 0 && s.deploy == 0 {
                    [RIGHT - 371., 650.]
                } else {
                    [RIGHT - 228., 510.]
                };
            }
        }
        let hazard = s.horde.danger([s.body.x, s.body.y, s.body.z]);
        let threat = live
            .filter(|b| b.kind < 12)
            .any(|b| (1..=5).contains(&b.charge) && s.distance([b.aim[0], b.aim[1]]) < 3.3);
        // A thumb must come off Fire to jump, dodge or cast.
        if matches!(hazard, Some((0..=15, true))) && s.body.grounded {
            button = [RIGHT - 85., 389.];
        } else if s.body.dodge_cooldown == 0 && (threat || matches!(hazard, Some((0..=5, _)))) {
            button = [RIGHT - 80., 522.];
        }
        if self.start != Some(button)
            || !(142. ..RIGHT - 67.).contains(&self.finger[0])
            || !(61. ..838.).contains(&self.finger[1])
        {
            if self.start.is_some() {
                game.touch(2, Up, self.finger);
            }
            game.touch(2, Down, button);
            self.start = Some(button);
            self.finger = button;
        }
        self.finger[0] += turn[0];
        self.finger[1] += turn[1];
        game.touch(2, Move, self.finger);
        game.tick();
    }

    fn lift(&mut self, game: &mut Pilot) {
        game.touch(1, Up, [272., 528.]);
        game.touch(2, Up, self.finger);
        *self = Self::default();
    }
}

#[test]
fn two_thumbs_return_from_the_court() {
    let mut play = Play::new(0, [1440, 720], Default::default()).unwrap();
    play.resize([1440, 720], [WIDTH, 900.], [90., 0., 90., 34.])
        .unwrap();
    let mut game = Pilot {
        play,
        frame: 0,
        script: std::env::var_os("OVERSLOP_RECORD").map(|_| String::new()),
    };
    tap(&mut game, 900., 643.);
    shop(&mut game);
    let mut hands = Thumbs::default();
    let (mut casts, mut jumps, mut dodges, mut court) = (0, 0, 0, false);
    let mut wave = 0;
    for _ in 0..36000 {
        let s = game.state();
        if wave != s.wave {
            wave = s.wave;
            eprintln!(
                "Round {wave}, frame {}, {} HP, {} kills, {} CR",
                game.frame, s.health, s.kills, s.credits
            );
        }
        if s.health == 0 || s.wave == 31 {
            break;
        }
        if s.gate != 0 {
            game.tick();
        } else if s.horde.remaining() > 0 {
            court |= s.in_court();
            hands.fight(&mut game, &s);
            let next = game.state();
            casts += u32::from(next.cast.age == 1);
            jumps += u32::from(next.events & 1 != 0);
            dodges += u32::from(next.events & 2 != 0);
            if next.horde.remaining() == 0 && next.health > 0 {
                hands.lift(&mut game);
                shop(&mut game);
            }
        } else if s.ammo < s.capacity() && s.reload == 0 {
            tap(&mut game, RIGHT - 141., 811.);
        } else {
            game.tick();
        }
    }
    let s = game.state();
    eprintln!(
        "{} ticks, {} kills, {} hp • {casts} casts {jumps} jumps {dodges} dodges",
        s.time, s.kills, s.health
    );
    assert_eq!(s.wave, 31);
    assert!(s.health > 0 && court && !s.in_court());
    assert!(casts > 0 && jumps > 0 && dodges > 0);
    assert_eq!((s.tier[1], s.power_tier[1], s.defense.count()), (3, 3, 2));

    assert_eq!(s.perks.count_ones(), 8);
    assert!(s.defense.active().all(|i| s.defense.rank[i] == 2));

    if let Some(script) = game.script {
        std::fs::create_dir_all("target/pilot").unwrap();
        std::fs::write("target/pilot/court.touch", script).unwrap();
        // The return to the basin can happen well after the last touch.
        std::fs::write("target/pilot/court.frames", format!("{}\n", game.frame)).unwrap();
        eprintln!("{} frames in mobile/target/pilot/court.touch", game.frame);
    }
}

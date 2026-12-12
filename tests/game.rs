//! These checks drive the same 60 Hz game as the native window and the capture.
use exact_game_core::{InputEvent, InputKind, Player, Sim};
use exact_game_scenario::{
    drive_history, Condition, ConditionValue, Expect, History, Pin, PlayerStart, Scenario, Start,
    Step,
};
use rogue_shooter_exact::{bindings, Args, State, TheGame, IDENTITY, SEED};

const P: Player = Player(0);

fn start() -> Start {
    Start::new(&Args::default(), SEED, IDENTITY).player(PlayerStart::from_bindings(P, &bindings()))
}

/// The portable drive used by `./game prove` includes a save point mid-animation.
pub fn drive() -> Scenario {
    Scenario::new("fire, inspect, reload and switch targets", start())
        .step(Step::hold(P, "fire", 15))
        .step(Step::press(P, "inspect"))
        .step(Step::advance(35))
        .step(Step::press(P, "reload"))
        .step(Step::advance(60))
        .expect(Expect::pin(Pin::default()))
        .step(Step::advance(54))
        .step(Step::axis(P, "look", [-0.47, 0.045]))
        .step(Step::axis(P, "look", [0.0, 0.0]))
        .step(Step::press(P, "fire"))
        .expect(Expect::world(Condition::new(
            "three center hits and one left hit",
            |read| {
                let s = *read.resource::<State>();
                ConditionValue::new(
                    s.shots == 4 && s.hits == 4 && s.ammo == 23 && s.impact[0] == 0,
                    format!("{s:?}"),
                )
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
fn sustained_fire_waits_seven_ticks_and_resumes_after_auto_reload() {
    let mut sim = game();
    input(&mut sim, InputKind::Pressed("fire".into()));
    let s = step(&mut sim, 7);
    assert_eq!((s.shots, s.flash, s.impact[1]), (1, 6, 6));
    let s = step(&mut sim, 1);
    assert_eq!((s.shots, s.hits, s.flash), (2, 2, 0));
    let s = step(&mut sim, 154);
    assert_eq!((s.shots, s.ammo, s.flash), (24, 0, 0));
    let last = step(&mut sim, 6);
    assert_eq!((last.flash, last.reload), (6, 0));
    let s = step(&mut sim, 71);
    assert_eq!((s.reload, s.ammo), (71, 0));
    let s = step(&mut sim, 1);
    assert_eq!((s.reload, s.ammo), (72, 24));
    let s = step(&mut sim, 32);
    assert_eq!((s.reload, s.shots, s.hits), (104, 24, 24));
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
fn look_and_walk_are_bounded_and_settle_after_release() {
    let mut sim = game();
    input(&mut sim, InputKind::Axis("move".into(), [1.0, 1.0]));
    let s = step(&mut sim, 90);
    assert_eq!((s.x, s.y), (2.0, 1.5));
    assert!(s.stride > 0.0);
    input(&mut sim, InputKind::Axis("move".into(), [0.0; 2]));
    input(&mut sim, InputKind::Axis("look".into(), [1.0, -1.0]));
    let s = step(&mut sim, 1);
    assert_eq!((s.yaw, s.pitch), (0.73, -0.28));
    assert!(s.sway_x.abs() > 0.0 && s.sway_y.abs() > 0.0);
    input(&mut sim, InputKind::Axis("look".into(), [0.0; 2]));
    let s = step(&mut sim, 60);
    assert!(s.walk < 0.001 && s.sway_x.abs() < 0.001 && s.sway_y.abs() < 0.001);
}

fn right_target(look: [f32; 2]) -> Scenario {
    Scenario::new("one tap at the right target", start())
        .step(Step::axis(P, "look", look))
        .step(Step::axis(P, "look", [0.0; 2]))
        .step(Step::press(P, "fire"))
        .expect(Expect::world(Condition::new(
            "only target 3 was hit",
            |read| {
                let s = *read.resource::<State>();
                ConditionValue::new(
                    s.hits == 1 && s.impact[2] == 0 && s.impact[0] > 0 && s.impact[1] > 0,
                    format!("{s:?}"),
                )
            },
        )))
}

#[test]
fn hitting_the_right_target_requires_both_look_axes() {
    right_target([0.425, 0.077]).run::<TheGame>().assert();
}

#[test]
fn seeded_ray_below_the_target_is_refused() {
    assert!(!right_target([0.425, 0.0]).run::<TheGame>().passed());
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
    assert_eq!((hit.shots, hit.hits, hit.impact[2]), (1, 1, 0));
    host.session.advance(1)?;
    host.apply(Event::Focus(false))?;
    host.session.advance(12)?;
    let after = *host.sim().world().resource::<State>();
    assert_eq!((after.yaw, after.pitch), (hit.yaw, hit.pitch));
    assert_eq!(after.shots, 1);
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

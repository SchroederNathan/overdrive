//! Translate native touches into the same input history as a keyboard and mouse.
//! Contact ownership stays with the finger that started each action. The
//! renderer receives a snapshot of the stick and button highlights, never the
//! native event stream. Nothing about the host is part of a combat tick.
use crate::{build::ShopAction, preferences::Preferences, State};
use exact_game_core::{data, Inbound, InputKind};

// The native sheet omits the keyboard-only grapple binding. Its
// button hit bands and painted rows share a single layout.
pub(crate) const SETTING_ROWS: usize = 9;
pub(crate) const SETTING_TOP: f32 = 138.5;
pub(crate) const SETTING_STEP: f32 = 65.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Down,
    Move,
    Up,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Panel {
    Title,
    Live,
    Map,
    Build(u8),
    Pause,
    Settings,
    Ending,
    Gate,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Layout {
    pub width: f32,
    pub edge: f32,
    pub top: f32,
    pub bottom: f32,
}

impl Layout {
    // Symmetric horizontal bounds keep the sight centred on either orientation.
    pub fn usable(self) -> f32 {
        self.width - self.edge * 2.
    }

    pub fn button(self, key: Button) -> [f32; 3] {
        let right = self.width - self.edge;
        let y = self.bottom;
        use Button::*;
        match key {
            Fire => [right - 228., 525. - y * 0.45, 82.],
            Jump => [right - 85., 403. - y * 0.4, 58.],
            Dodge => [right - 80., 543. - y * 0.55, 56.],
            Slide => [right - 111., 681. - y * 0.75, 56.],
            Hook => [right - 234., 326. - y * 0.32, 60.],
            Power => [right - 371., 673. - y * 0.75, 58.],
            Swap => [right - 428., 819. - y, 52.],
            Punch => [right - 379., 461. - y * 0.4, 55.],
        }
    }

    pub fn stick(self) -> [f32; 2] {
        [self.edge + 195., 545. - 0.55 * self.bottom]
    }

    pub fn sheet(self) -> ([f32; 2], f32) {
        let scale = (self.usable() / 1280.).min((900. - self.top - self.bottom) / 900.);
        (
            [
                (self.width - 1280. * scale) * 0.5,
                self.top + (900. - self.top - self.bottom - 900. * scale) * 0.5,
            ],
            scale,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Button {
    Fire,
    Jump,
    Dodge,
    Slide,
    Hook,
    Power,
    Swap,
    Punch,
}
pub(crate) const BUTTONS: [Button; 8] = [
    Button::Fire,
    Button::Jump,
    Button::Dodge,
    Button::Slide,
    Button::Hook,
    Button::Power,
    Button::Swap,
    Button::Punch,
];
const ACTIONS: [&str; BUTTONS.len() + 2] = [
    "fire", "jump", "dodge", "slide", "grapple", "deploy", "cycle", "punch", "sprint", "tactical",
];

#[derive(Clone, Copy, Debug)]
pub(crate) struct Overlay {
    pub layout: Layout,
    pub held: u16,
    pub stick: [f32; 2],
    pub travel: [f32; 2],
}

impl Overlay {
    pub fn active(&self, key: Button) -> bool {
        self.held & (1 << key as u16) != 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tap {
    Start,
    Store(u8),
    Key(&'static str),
    Set(usize, i16),
    Defaults,
}

#[derive(Clone, Copy, Debug)]
enum Role {
    Stick,
    Aim(Option<Button>),
    Tap(Tap),
}

#[derive(Clone, Copy, Debug)]
struct Finger {
    id: u64,
    role: Role,
    start: [f32; 2],
    at: [f32; 2],
}

pub(crate) type DisplayPad = std::sync::Arc<std::sync::Mutex<Overlay>>;

pub struct Controls {
    display: DisplayPad,
    fingers: Vec<Finger>,
    points: f32,
    started: bool,
    panel: Panel,
    overlay: Overlay,
    previous: u16,
    released: u16,
    taps: u16,
    look: [f32; 2],
    axes: [[f32; 2]; 2],
    tap: Option<Tap>,
    browse: Option<u8>,
    settings: Option<Preferences>,
}

impl Default for Controls {
    fn default() -> Self {
        Self::new()
    }
}

impl Controls {
    pub fn new() -> Self {
        let layout = Layout {
            width: 1600.,
            edge: 0.,
            top: 0.,
            bottom: 0.,
        };
        let overlay = Overlay {
            layout,
            held: 0,
            stick: layout.stick(),
            travel: [0.; 2],
        };
        Self {
            display: std::sync::Arc::new(std::sync::Mutex::new(overlay)),
            fingers: Vec::with_capacity(5),
            points: 1.,
            started: false,
            panel: Panel::Title,
            overlay,
            previous: 0,
            released: 0,
            taps: 0,
            look: [0.; 2],
            axes: [[0.; 2]; 2],
            tap: None,
            browse: None,
            settings: None,
        }
    }

    /// Install the game renderer with a snapshot of the local controls.
    pub fn producers(
        &self,
    ) -> impl Fn(&mut exact_game_render_core::Renderer) + Send + Sync + 'static {
        let display = self.display.clone();
        move |renderer| crate::render::phone(renderer, display.clone())
    }

    fn publish(&self) {
        *self.display.lock().expect("display pad") = self.overlay;
    }

    pub fn started(&self) -> bool {
        self.started
    }

    /// Insets are UIKit points / Android pixels in left, top, right, bottom order.
    pub fn resize(&mut self, width: f32, height: f32, [left, top, right, bottom]: [f32; 4]) {
        if width < 1. || height < 1. {
            return;
        }
        self.points = 900. / height;
        let scaled = width * self.points;
        self.overlay.layout = Layout {
            width: scaled,
            edge: (left.max(right) * self.points).min(scaled * 0.14),
            top: (top * self.points).min(60.),
            bottom: (bottom * self.points).min(70.),
        };
        self.cancel();
    }

    pub fn preferences(&mut self, prefs: Preferences) {
        self.settings = Some(prefs);
    }

    fn cancel(&mut self) {
        self.fingers.clear();
        self.taps = 0;
        self.look = [0.; 2];
        self.tap = None;
        self.overlay.held = 0;
        self.overlay.stick = self.overlay.layout.stick();
        self.overlay.travel = [0.; 2];
        self.publish();
    }

    fn screen(&mut self, s: &State) {
        let panel = if !self.started {
            Panel::Title
        } else if s.health == 0 {
            Panel::Ending
        } else if s.map {
            Panel::Map
        } else if s.paused && s.options.open {
            Panel::Settings
        } else if s.paused {
            Panel::Pause
        } else if s.choosing {
            Panel::Build(s.shop.tab)
        } else if s.gate != 0 {
            Panel::Gate
        } else {
            Panel::Live
        };
        if panel != self.panel {
            self.cancel();
            self.panel = panel;
        }
    }

    /// Flush all holds on background, rotation and capture loss. An existing
    /// map or menu is already safe to return to.
    pub fn suspend(&mut self, s: &State) {
        self.screen(s);
        self.cancel();
        if matches!(self.panel, Panel::Live | Panel::Gate) {
            self.tap = Some(Tap::Key("pause"));
        }
    }

    pub fn back(&mut self, s: &State) {
        self.screen(s);
        self.cancel();
        // A confirmed shortcut survives contact loss, but Back closes Build.
        self.browse = None;
        self.tap = match self.panel {
            Panel::Settings => Some(Tap::Key("options")),
            Panel::Map => Some(Tap::Key("map")),
            Panel::Build(_) => Some(Tap::Key("build")),
            Panel::Live | Panel::Pause | Panel::Gate => Some(Tap::Key("pause")),
            _ => None,
        };
    }

    fn pick(&self, s: &State, [x, y]: [f32; 2]) -> Option<Role> {
        let layout = self.overlay.layout;
        let right = layout.width - layout.edge;
        let dx = x - layout.width * 0.5;
        let key = |name| Some(Role::Tap(Tap::Key(name)));
        match self.panel {
            Panel::Title => {
                (dx.abs() < 333. && (548. ..=749.).contains(&y)).then_some(Role::Tap(Tap::Start))
            }
            Panel::Gate => None,
            Panel::Map => key("map"),
            Panel::Ending => (s.hurt >= crate::sim::FALL_IMPACT + crate::hud::RETRY_DELAY
                && (590. ..=720.).contains(&y)
                && dx.abs() <= 210.)
                .then_some(Role::Tap(Tap::Key("retry"))),
            Panel::Pause => {
                if dx.abs() > 292. {
                    None
                } else if (494. ..608.).contains(&y) {
                    key("pause")
                } else if (618. ..742.).contains(&y) {
                    key("options")
                } else {
                    None
                }
            }
            Panel::Settings => {
                if dx.abs() > 459. {
                    return None;
                }
                if y >= 741. && y < 853. {
                    if dx < -150. {
                        key("options")
                    } else if dx > 150. {
                        key("pause")
                    } else {
                        Some(Role::Tap(Tap::Defaults))
                    }
                } else if (SETTING_TOP..SETTING_TOP + SETTING_STEP * SETTING_ROWS as f32)
                    .contains(&y)
                    && dx.abs() > 296.
                {
                    let row = ((y - SETTING_TOP) / SETTING_STEP) as usize;
                    Some(Role::Tap(Tap::Set(row, if dx < 0. { -1 } else { 1 })))
                } else {
                    None
                }
            }
            Panel::Build(tab) => {
                let ([u, v], k) = layout.sheet();
                let pos = [(x - u) / k, (y - v) / k];
                match crate::hud::shop_hit(pos, tab)? {
                    ShopAction::Tab(i) if i == tab => None,
                    ShopAction::Tab(i) => key(if (tab + 1) % 3 == i { "next" } else { "dodge" }),
                    ShopAction::Pick(i) => key(match i {
                        crate::build::REPAIR => "inspect",
                        crate::build::RESERVE => "gloves",
                        8 => "nine",
                        _ => crate::arsenal::KEYS[i],
                    }),
                    ShopAction::Reroll => key("reload"),
                    ShopAction::Close => key("build"),
                }
            }
            Panel::Live => {
                if y < 194. + layout.top && x < layout.edge + 342. {
                    return key("build");
                }
                if y < 228. + layout.top && x > right - 214. {
                    return key("map");
                }
                if y < 134. + layout.top && x > right - 368. {
                    return key("pause");
                }
                if y > 761. - layout.bottom && x > right - 344. {
                    return key("reload");
                }
                for button in BUTTONS {
                    let [u, v, r] = layout.button(button);
                    if (x - u).hypot(y - v) <= r + 5. {
                        return Some(match button {
                            Button::Power if s.power == 0 => Role::Tap(Tap::Store(2)),
                            Button::Swap if s.inventory.count_ones() == 1 => {
                                Role::Tap(Tap::Store(1))
                            }
                            _ => Role::Aim(Some(button)),
                        });
                    }
                }
                if x < layout.width * 0.42
                    && !self.fingers.iter().any(|f| matches!(f.role, Role::Stick))
                {
                    Some(Role::Stick)
                } else {
                    Some(Role::Aim(None))
                }
            }
        }
    }

    pub fn touch(&mut self, s: &State, id: u64, phase: Phase, xy: [f32; 2]) {
        if !xy.iter().all(|x| x.is_finite()) {
            return;
        }
        // Shortcuts open Build one tick before selecting the requested tab.
        // Do not let a trailing contact act on the intervening sheet.
        if s.choosing && self.browse.is_some_and(|tab| tab != s.shop.tab) {
            return;
        }
        self.screen(s);
        let at = xy.map(|p| p * self.points);
        let existing = self.fingers.iter().position(|f| f.id == id);
        if phase == Phase::Down {
            if existing.is_some() || self.fingers.len() >= 10 {
                return;
            }
            let Some(role) = self.pick(s, at) else {
                return;
            };
            self.fingers.push(Finger {
                id,
                role,
                start: at,
                at,
            });
            return;
        }
        let Some(i) = existing else {
            return;
        };
        let f = self.fingers[i];
        if phase == Phase::Move {
            if matches!(f.role, Role::Aim(_)) {
                // Horizontal and vertical turns cover the same angular
                // distance per point. The game applies sensitivity/invert.
                self.look[0] += (at[0] - f.at[0]) * 0.0036;
                self.look[1] -= (at[1] - f.at[1]) * 0.0036;
            }
            self.fingers[i].at = at;
            return;
        }
        self.fingers.swap_remove(i);
        if let Role::Aim(Some(button)) = f.role {
            // A second thumb can take over the hold. Only the last lift
            // separates a held action from a fresh press in the same tick.
            if self
                .fingers
                .iter()
                .any(|f| matches!(f.role, Role::Aim(Some(b)) if b == button))
            {
                return;
            }
            let mask = 1 << button as u16;
            if self.previous & mask != 0 {
                self.previous &= !mask;
                self.released |= mask;
            } else if phase == Phase::Up {
                self.taps |= mask;
            }
        } else if phase == Phase::Cancel {
            return;
        } else if let Role::Tap(action) = f.role {
            if !matches!(self.pick(s,at),Some(Role::Tap(other)) if action==other) {
                return;
            }
            match action {
                Tap::Start => {
                    self.started = true;
                    self.screen(s);
                }
                Tap::Set(row, amount) => self.settings.get_or_insert(s.prefs).adjust(row, amount),
                Tap::Defaults => self.settings = Some(Preferences::default()),
                _ => self.tap = Some(action),
            }
        }
    }

    pub fn inputs(&mut self, s: &State) -> Vec<InputKind> {
        let browse = self.browse.take();
        self.screen(s);
        if let (Some(tab), Panel::Build(active)) = (browse, self.panel) {
            if active != tab {
                self.tap = Some(Tap::Key(if (active + 1) % 3 == tab {
                    "next"
                } else {
                    "dodge"
                }));
            }
        }
        let mut out = Vec::new();
        let mut held = 0;
        let mut travel = [0.; 2];
        let mut stick = self.overlay.layout.stick();
        for f in &self.fingers {
            match f.role {
                Role::Aim(Some(button)) => held |= 1 << button as u16,
                Role::Stick => {
                    stick = f.start;
                    let [x, y] = [f.at[0] - f.start[0], f.start[1] - f.at[1]];
                    let len = x.hypot(y);
                    let scale = ((len - 10.) / 98.).clamp(0., 1.) / len.max(1.);
                    travel = [x * scale, y * scale];
                    if len >= 73. {
                        held |= 1 << BUTTONS.len();
                    }
                    if len >= 124. {
                        held |= 1 << (BUTTONS.len() + 1);
                    }
                }
                _ => {}
            }
        }
        for (i, name) in ACTIONS.iter().enumerate() {
            let mask = 1 << i;
            let was = self.previous & mask != 0;
            let now = held & mask != 0;
            let short = self.taps & mask != 0;
            if self.released & mask != 0 {
                out.push(InputKind::Released((*name).into()));
            }
            if !was && (now || short) {
                out.push(InputKind::Pressed((*name).into()));
            }
            if !now && (was || short) {
                out.push(InputKind::Released((*name).into()));
            }
        }
        self.taps = 0;
        self.released = 0;
        self.previous = held;
        self.overlay.held = held;
        self.overlay.travel = travel;
        self.overlay.stick = stick;
        self.publish();
        let look = std::mem::take(&mut self.look);
        for (i, (name, axis)) in [("move", travel), ("look", look)].into_iter().enumerate() {
            if self.axes[i] != axis {
                out.push(InputKind::Axis(name.into(), axis));
                self.axes[i] = axis;
            }
        }
        if let Some(Tap::Store(tab)) = self.tap {
            self.browse = Some(tab);
            self.tap = Some(Tap::Key("build"));
        }
        if let Some(Tap::Key(name)) = self.tap.take() {
            out.push(InputKind::Pressed(name.into()));
            out.push(InputKind::Released(name.into()));
        }
        if let Some(prefs) = self.settings.take() {
            out.push(InputKind::Message(Inbound {
                topic: "preferences".into(),
                payload: data::encode(&prefs),
            }));
        }
        out
    }
}

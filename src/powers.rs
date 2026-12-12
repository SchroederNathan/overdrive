//! One saved cast per player. A swap changes the next cast only, even if
//! the current one is still in the glove or between two links of an arc.
use crate::{enemies::Bot, world, State};
mod visual;
use exact_game_core::{math::Vec3, Data};
pub(crate) use visual::{draw, uniform};

const GRAVITY: u32 = 1;
const FIRE: u32 = 2;
const STORM: u32 = 3;
pub(crate) const RELEASE: u32 = 15;
const COLLAPSE: u32 = 72;
const ECHO: u32 = 27;
const FALL: f32 = 0.004;

#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Cast {
    pub kind: u32,
    pub age: u32,
    // Both clocks start at one. Zero impact means the orb is still moving.
    pub impact: u32,
    pub center: Vec3,
    velocity: Vec3,
    tier: u32,
    wide: bool,
    echo: bool,
    chain: [Vec3; 6],
    links: u32,
    visited: u32,
}

pub fn casting(s: &State) -> bool {
    (1..30).contains(&s.cast.age)
}

pub fn cooldown(s: &State) -> u32 {
    let base = [0, 600, 480, 540][s.power as usize];
    if s.has(8) {
        base * 3 / 4
    } else {
        base
    }
}

fn xyz([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3::new(x, y, z)
}
fn point(p: Vec3) -> [f32; 3] {
    [p.x, p.y, p.z]
}

// Aim for the part of the body nearest the cast's elevation. A pool of
// fire at a titan's feet is a hit even when its head is many metres away.
fn contact(b: &Bot, from: Vec3) -> Vec3 {
    let h = b.height();
    Vec3::new(b.x, b.y, from.z.max(b.z + h * 0.16).min(b.z + h * 0.84))
}

impl Cast {
    fn radius(self) -> f32 {
        let base = [0., 12., 8., 10.][self.kind as usize];
        if self.wide {
            base * 1.35
        } else {
            base
        }
    }

    fn damage(self, base: u32) -> u32 {
        base * (4 + self.tier) / 5
    }

    fn fly(&mut self, s: &State) {
        if self.age == RELEASE {
            self.center = xyz(s.eye());
            self.velocity = xyz(s.direction()) * 0.68 + Vec3::Z * 0.036;
        }
        let mut next = self.center + self.velocity;
        self.velocity.z -= FALL;
        let clear = |v: Vec3| {
            let [x, y, z] = point(v);
            let deck = world::span_support(x, y, self.center.z + 0.04);
            world::clear(point(self.center), point(v))
                && !deck.is_some_and(|h| z <= h)
                && !world::water(x, y).is_some_and(|h| z <= h)
        };
        let obstructed = !clear(next);
        if obstructed {
            // Keep the field on the near face, with a little headroom for
            // rays from the centre. No attacks through a wall or a ledge.
            let mut last = self.center;
            for _ in 0..7 {
                let middle = (next + last) * 0.5;
                if clear(middle) {
                    last = middle;
                } else {
                    next = middle;
                }
            }
            next = last;
        }
        self.center = next;
        if obstructed
            || self.age >= RELEASE + 76
            || s.horde.bots.iter().any(|b| {
                let r = b.width() * 0.48 + 0.21;
                b.hp > 0 && (contact(b, next) - next).length_squared() <= r * r
            })
        {
            self.impact = 1;
        }
    }

    fn burst(self, s: &mut State, amount: u32) {
        s.events |= 1 << 20;
        s.effect(point(self.center), 4, 4 - self.kind);
        let r = self.radius();
        for b in &mut s.horde.bots {
            let to = contact(b, self.center);
            if b.hp > 0
                && (to - self.center).length_squared() <= r * r
                && world::clear(point(self.center), point(to))
            {
                if self.kind == FIRE {
                    // Kill effects read burn before the next field tick.
                    b.burn = b.burn.max(46);
                }
                b.hp = b.hp.saturating_sub(amount);
                b.flash = 5;
            }
        }
    }

    fn link(&mut self, s: &mut State, echo: bool) {
        let from = if self.links == 0 {
            self.center
        } else {
            self.chain[self.links as usize - 1]
        };
        let r = self.radius() * if self.links == 0 { 1. } else { 0.78 };
        let mut best = r * r;
        let mut hit = None;
        for (i, b) in s.horde.bots.iter().enumerate() {
            if b.hp == 0 || self.visited & (1 << i) != 0 {
                continue;
            }
            let to = contact(b, from);
            let d = (to - from).length_squared();
            if d < best && world::clear(point(from), point(to)) {
                best = d;
                hit = Some(i);
            }
        }
        if let Some(i) = hit {
            let b = &mut s.horde.bots[i];
            self.visited |= 1 << i;
            self.chain[self.links as usize] = xyz(b.center());
            self.links += 1;
            b.hp = b.hp.saturating_sub(self.damage(66) >> u32::from(echo));
            b.flash = 5;
            if b.kind < 12 {
                b.charge = 0;
                b.freeze = b.freeze.max(60);
            }
            let at = b.center();
            s.effect(at, 4, 1);
        }
    }

    fn field(&mut self, s: &mut State) {
        let t = self.impact - 1;
        let r = self.radius();
        let center = point(self.center);
        let echo = self.echo && t >= ECHO;
        let active = match self.kind {
            GRAVITY => {
                if t < COLLAPSE {
                    for b in &mut s.horde.bots {
                        let to = contact(b, self.center);
                        if b.hp > 0
                            && b.kind < 12
                            && (to - self.center).length_squared() <= r * r
                            && world::clear(center, point(to))
                        {
                            b.pull_towards(center, 0.205);
                        }
                    }
                }
                if t == COLLAPSE || echo && t == COLLAPSE + ECHO {
                    self.burst(s, self.damage(86) >> u32::from(t > COLLAPSE));
                }
                t < COLLAPSE + if self.echo { ECHO + 20 } else { 20 }
            }
            FIRE => {
                if t == 0 || echo && t == ECHO {
                    self.burst(s, self.damage(48) >> u32::from(echo));
                }
                if t < 180 && t % 6 == 0 {
                    for b in &mut s.horde.bots {
                        let to = contact(b, self.center);
                        if b.hp > 0
                            && (to - self.center).length_squared() <= r * r
                            && world::clear(center, point(to))
                        {
                            b.burn = b.burn.max(46);
                            if t != 0 && t % 30 == 0 {
                                b.hp = b.hp.saturating_sub(self.damage(10));
                                b.flash = 3;
                            }
                        }
                    }
                }
                t < 180
            }
            STORM => {
                let pulse = if echo { t - ECHO } else { t };
                if pulse == 0 {
                    s.events |= 1 << 20;
                    self.visited = 0;
                    self.links = 0;
                    s.effect(center, 4, 1);
                }
                if pulse <= 15 && pulse % 3 == 0 {
                    self.link(s, echo);
                }
                pulse < 26 || self.echo && !echo
            }
            _ => false,
        };
        if !active {
            *self = Self::default();
        }
    }
}

pub(crate) fn tick(s: &mut State, pressed: bool) {
    s.deploy = s.deploy.saturating_sub(1);
    if pressed && s.deploy == 0 && s.power != 0 {
        s.deploy = cooldown(s);
        s.cast = Cast {
            kind: s.power,
            tier: s.power_tier[s.power as usize].clamp(1, 3),
            wide: s.has(9),
            echo: s.has(10),
            ..Cast::default()
        };
        s.inspect = 0;
        s.gloves = 0;
        s.recovery = 0;
        s.events |= 1 << 19;
    }
    if s.cast.kind == 0 {
        return;
    }
    let mut c = s.cast;
    c.age += 1;
    if c.impact > 0 {
        c.impact += 1;
    } else if c.age >= RELEASE {
        c.fly(s);
    }
    if c.impact > 0 {
        c.field(s);
    }
    s.cast = c;
}

#[cfg(test)]
#[path = "powers/tests.rs"]
mod tests;

//! Find the silhouette closest to the crosshair, including thin cables
//! that a fan of extra rays would often miss. The final cast is exact.
use super::{visit, Block, Mesh, Placement, Vec3};
use crate::world::{self, Grip, GRAPPLE_RANGE};

const SLOPE: f32 = 0.12; // Just under seven degrees.
const RADIUS: f32 = 6.;
const LIMIT: f32 = GRAPPLE_RANGE * GRAPPLE_RANGE;

fn xyz([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3::new(x, y, z)
}
fn point(p: Vec3) -> [f32; 3] {
    [p.x, p.y, p.z]
}

#[derive(Clone, Copy)]
struct Candidate {
    aim: Vec3,
    score: f32,
}

struct Search {
    eye: Vec3,
    axis: Vec3,
    // Several edges can project onto the same point. Keep a few distinct
    // alternatives in case the first is too close, occluded or off the map.
    best: [Candidate; 4],
}

impl Search {
    // Only the rim of a projected triangle can be closest to a ray which
    // missed its interior. Minimize angle along the edge a + t * edge.
    fn edge(&mut self, a: Vec3, edge: Vec3, inside: Vec3) {
        let z = a.dot(self.axis);
        let dz = edge.dot(self.axis);
        if z.max(z + dz) <= 2. || z.min(z + dz) >= GRAPPLE_RANGE {
            return;
        }
        let e2 = edge.length_squared();
        let p = a.dot(edge);
        let den = z * e2 - p * dz;
        let t = if den > 0. {
            ((dz * a.length_squared() - z * p) / den).clamp(0., 1.)
        } else if dz > 0. {
            1.
        } else {
            0.
        };
        let mut q = a + edge * t;
        if q.length_squared() > LIMIT {
            // A long span may cross the reach sphere partway along its edge.
            if e2 <= 0. {
                return;
            }
            let mid = -p / e2;
            let rest = LIMIT - (a + edge * mid).length_squared();
            if rest <= 0. {
                return;
            }
            let half = exact_game_core::math::sqrt(rest / e2);
            // The half-width is positive. Intersect the finite segment
            // without pulling the runtime clamp panic formatter into Wasm.
            let near = t.max(mid - half).min(mid + half);
            if !(0. ..=1.).contains(&near) {
                return;
            }
            q = a + edge * near;
        }
        let depth = q.dot(self.axis);
        if depth <= 2. {
            return;
        }
        let offset = (q - self.axis * depth).length_squared();
        if offset > RADIUS * RADIUS || offset > depth * depth * SLOPE * SLOPE {
            return;
        }
        // Prefer the closer surface when two silhouettes nearly coincide.
        let score = offset / (depth * depth) + 0.00032 * q.length_squared() / LIMIT;
        if score >= self.best[3].score {
            return;
        }
        // Aim a few centimetres inside the face. Landing exactly on the
        // mathematical rim can miss after a float round trip in mesh space.
        let inset = inside - q;
        let aim = q + inset * (0.05 / inset.length().max(0.45));
        let depth = aim.dot(self.axis);
        let width = (depth * SLOPE).min(RADIUS);
        if depth <= 2. || (aim - self.axis * depth).length_squared() > width * width {
            return;
        }
        let i = self
            .best
            .iter()
            .position(|c| (c.aim - aim).length_squared() < 0.01)
            .unwrap_or(3);
        if self.best[i].score > score {
            self.best[i] = Candidate { aim, score };
            for k in (1..=i).rev() {
                if self.best[k - 1].score <= score {
                    break;
                }
                self.best.swap(k - 1, k);
            }
        }
    }

    // Recast only the finalists. The first actual surface along that ray
    // wins, never a grip through a facade or on a proxy bounding box.
    fn resolve(self, tick: u32) -> Option<Grip> {
        for Candidate { aim, score } in self.best {
            if !score.is_finite() {
                break;
            }
            if let Some(mut hit) = world::cast(point(self.eye), point(aim), tick, false) {
                let to = xyz(hit.point) - self.eye;
                if to.length_squared() <= aim.length_squared() + 0.2
                    && world::clear_at(point(self.eye), hit.point, tick)
                {
                    hit.assisted = true;
                    return Some(hit);
                }
            }
        }
        None
    }

    fn block(&mut self, b: Block) {
        let center = Vec3::new(b.x, b.y, (b.base + b.top) * 0.5) - self.eye;
        let x = Vec3::X * b.hx;
        let y = Vec3::Y * b.hy;
        let z = Vec3::Z * ((b.top - b.base) * 0.5);
        for u in [-1., 1.] {
            for v in [-1., 1.] {
                self.edge(center + y * u + z * v - x, x * 2., center);
                self.edge(center + z * u + x * v - y, y * 2., center);
                self.edge(center + x * u + y * v - z, z * 2., center);
            }
        }
    }

    // A conservative sphere against the cone. Once the shortlist fills,
    // a wider angle cannot beat the last candidate even at zero distance.
    fn overlaps(&self, center: Vec3, radius2: f32) -> bool {
        let z = center.dot(self.axis);
        if z < 2. && (2. - z) * (2. - z) > radius2 {
            return false;
        }
        let depth = z.clamp(0., GRAPPLE_RANGE);
        let gap = center - self.axis * depth;
        let slope2 = self.best[3].score.min(SLOPE * SLOPE);
        let width2 = (depth * depth * slope2).min(RADIUS * RADIUS);
        // (width + (1 + slope) * radius)^2 <= 2*width^2 + 3*radius^2.
        gap.length_squared() <= 2. * width2 + 3. * radius2
    }

    fn mesh(&mut self, item: &Placement, mesh: &Mesh, tick: u32) {
        // Invert Placement::local, including the shear on pitched decks,
        // then pose the moving hull or hoist at this exact simulation tick.
        let [x, y, z] = item.axes;
        let up = Vec3::Z / z.z;
        let planar = |axis: Vec3| (axis - up * axis.dot(z)) / axis.length_squared();
        let mut basis = [planar(x), planar(y), up];
        let mut center = item.origin;
        if let Some(hinge) = item.moving() {
            let angle = hinge.phase(tick);
            center = hinge.pivot + hinge.turn(center - hinge.pivot, angle);
            basis = basis.map(|e| hinge.turn(e, angle));
        }
        let origin = center - self.eye;
        let transform = |p: Vec3| basis[0] * p.x + basis[1] * p.y + basis[2] * p.z;
        let [x, y, z] = basis.map(|e| Vec3::new(e.x.abs(), e.y.abs(), e.z.abs()));
        for (r, faces) in mesh.groups() {
            let mid = origin + transform(Vec3::new(r.x, r.y, (r.base + r.top) * 0.5));
            let extent = x * r.hx + y * r.hy + z * ((r.top - r.base) * 0.5);
            if !self.overlaps(mid, extent.length_squared()) {
                continue;
            }
            for &[a, u, v] in faces {
                let a = origin + transform(a);
                let u = transform(u);
                let v = transform(v);
                let middle = a + (u + v) * (1. / 3.);
                let radius2 = u.length_squared().max(v.length_squared());
                if !self.overlaps(middle, radius2) {
                    continue;
                }
                self.edge(a, u, middle);
                self.edge(a, v, middle);
                self.edge(a + u, v - u, middle);
            }
        }
    }
}

pub(in crate::world) fn assist(eye: [f32; 3], axis: [f32; 3], tick: u32) -> Option<Grip> {
    let mut search = Search {
        eye: xyz(eye),
        axis: xyz(axis),
        best: [Candidate {
            aim: Vec3::ZERO,
            score: f32::INFINITY,
        }; 4],
    };
    let delta = xyz(axis) * GRAPPLE_RANGE;
    let mid = search.eye + delta * 0.5;
    let span = delta.x.abs().max(delta.y.abs()) * 0.5 + RADIUS;
    for &b in world::nearby(mid.x, mid.y, span) {
        if b.padded(RADIUS).obstructs(eye, point(delta)) {
            search.block(b);
        }
    }
    visit(eye, point(search.eye + delta), RADIUS, |item, mesh| {
        search.mesh(item, mesh, tick)
    });
    search.resolve(tick)
}

#[cfg(test)]
mod tests {
    use super::*;
    use exact_game_core::math::sin_cos;

    #[test]
    fn grapple_assist_across_the_basin_is_visible_close_and_in_reach() {
        let mut extra = [0; 3];
        for [x, y] in world::STARTS {
            for (band, height) in [0., 12., 28.].into_iter().enumerate() {
                let eye = [x, y, world::floor(x, y) + height + 1.65];
                for yaw in (0..360).step_by(20) {
                    let (sn, cs) = sin_cos((yaw as f32).to_radians());
                    for pitch in [0_f32, 11., 25., 39., 53., 67.] {
                        let (up, run) = sin_cos(pitch.to_radians());
                        let axis = [sn * run, cs * run, up];
                        let direct = world::anchor_at(eye, axis, 77);
                        let grip = world::grapple_at(eye, axis, 77);
                        if let Some(hit) = direct {
                            let actual = grip.unwrap();
                            assert!(!actual.assisted);
                            assert_eq!((actual.point, actual.riding), hit);
                        } else if let Some(hit) = grip {
                            assert!(hit.assisted);
                            assert!(world::clear_at(eye, hit.point, 77));
                            let delta = xyz(hit.point) - xyz(eye);
                            let depth = delta.dot(xyz(axis));
                            let off = (delta - xyz(axis) * depth).length();
                            assert!(delta.length() <= GRAPPLE_RANGE && depth > 1.97);
                            assert!(off <= RADIUS + 0.001 && off <= depth * SLOPE + 0.001);
                            extra[band] += 1;
                        }
                    }
                }
            }
        }
        assert!(extra.iter().all(|&n| n > 50), "{extra:?}");
    }

    #[test]
    fn grapple_assist_never_reaches_through_a_close_wall_or_beyond_range() {
        for (eye, dir) in [
            ([4., 8., 1.65], [1., 0., 0.]),
            ([0., 0., 1.65], [0., 0., 0.]),
            ([0., 0., 91.], [0., 0., -1.]),
            ([0., 0., 1.65], [0., 0., 1.]),
        ] {
            assert!(world::grapple_at(eye, dir, 0).is_none(), "{eye:?} {dir:?}");
        }
    }

    #[test]
    fn grapple_assist_catches_airship_rims_in_their_current_pose() {
        use crate::{landscape, State};
        use exact_game_core::data;
        let mut count = 0;
        for ship in landscape::scenery().iter().filter(|d| d.id == 74) {
            let (_, [x, y, z], [k, ..], yaw) = ship.item.placement();
            let (sn, cs) = sin_cos(yaw);
            let mut s = State::default();
            s.body.x = x - sn * k * 16.;
            s.body.y = y - cs * k * 16.;
            s.body.z = z - (s.body.eye() - s.body.z);
            s.body.grounded = false;
            s.yaw = yaw;
            s.time = 46;
            let (pitch, grip) = (1..60)
                .find_map(|degrees| {
                    s.pitch = (degrees as f32).to_radians();
                    s.grip()
                        .filter(|g| g.assisted && g.riding.is_some())
                        .map(|g| (s.pitch, g))
                })
                .expect("a near miss above the airship");
            let step = |tick| crate::motion::Control {
                yaw,
                pitch,
                tick,
                grapple: true,
                ..Default::default()
            };
            s.body.step(step(47));
            assert_eq!(s.body.tether, Some(grip.point));
            let mut restored: crate::motion::Motion = data::decode(&data::encode(&s.body)).unwrap();
            for tick in 48..=57 {
                restored.step(step(tick));
                s.body.step(step(tick));
                assert_eq!(s.body, restored);
                assert_eq!(s.body.tether, Some(grip.riding.unwrap().at(tick)));
            }
            count += 1;
        }
        assert_eq!(count, 3);
    }
}

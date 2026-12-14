//! Static sun visibility and reflection hits. Two orthographic projections
//! share one RGBA8 texture. RG holds sun-facing height in 1/192 metres. BA
//! holds top-down elevation and RGB332 paint for the water reflection rays.
//! Rasterize at registration, so camera motion can never move shadow edges.
use super::*;

#[cfg(feature = "handheld")]
pub(crate) const SIDE: usize = 1536;
#[cfg(not(feature = "handheld"))]
pub(crate) const SIDE: usize = 2048;
const SCALE: f32 = SIDE as f32 / 1120.;

struct Surface {
    points: Vec<Vec3>,
    tris: Vec<([usize; 3], u8)>,
}

fn paint(rgb: &[u8]) -> u8 {
    rgb[0] & 224 | (rgb[1] >> 3) & 28 | rgb[2] >> 6
}

fn surfaces() -> Vec<Option<Surface>> {
    archive::field()
        .enumerate()
        .map(|(id, model)| {
            // Preserve model indices, but never expand animated characters,
            // effect cards or other non-casters into a second CPU mesh.
            if !matches!(id, 19..=21|27..=29|35..=37|39|45|48..=50|52..=54|56..=59|67..=73|75..=79|81..=84|87|90..=93|98|101..=121|130..=134|137..=144|152..=156) {
                return None;
            }
            // Only the silhouette and static fittings survive the filter.
            // Remap once per mesh so a forest never transforms detached leaf UVs.
            let bytes = model.points();
            let mut remap = vec![usize::MAX; bytes.len()/16];
            let mut points = Vec::new();
            let tris = model.faces()
                .chunks_exact(10)
                .filter(|f| match id {
                    // Keep the connected silhouettes. Exclude airborne, moving or
                    // sub-pixel fittings, leaves still cast the shadow of the crown.
                    19 | 20 => f[6..9] != [[0x84, 0x96, 0x9c], [0xe2, 0x65, 0x2f]][id - 19],
                    27 => f[9] <= 1, // omit the ladder and suspended load
                    37 => f[9] != 3,
                    59 | 71..=88 | 130 | 132..=134 | 137..=144 | 152..=156 => f[9] == 0,
                    90..=93 => f[9] < 2,
                    102..=117 => !matches!(f[9], 1 | 3 | 5 | 7 | 9 | 10),
                    _ => true,
                })
                .map(|f| {
                    let tri = corners(f).map(|i| {
                        if remap[i] == usize::MAX {
                            remap[i] = points.len();
                            let v = &bytes[i*16..];
                            let coord = |j| f32::from_le_bytes(v[j..j+4].try_into().unwrap());
                            points.push(Vec3::new(coord(0),coord(4),coord(8)));
                        }
                        remap[i]
                    });
                    (tri, paint(&f[6..9]))
                })
                .collect();
            Some(Surface { points, tris })
        })
        .collect()
}

// A ray to the sun travels (-.78,-.54,+1). All points along that ray
// share a projected position. Project a vertex once, then reuse both
// views on every triangle that meets it. Keep the original depth.
#[derive(Clone, Copy)]
struct Projection {
    sun: Vec3,
    top: Vec3,
}

impl Projection {
    fn new(p: Vec3) -> Self {
        let x = p.x + 560.;
        let y = p.y + 200.;
        Self {
            sun: Vec3::new(
                (x + p.z * 0.78) * SCALE - 0.5,
                (y + p.z * 0.54) * SCALE - 0.5,
                p.z,
            ),
            top: Vec3::new(x * SCALE - 0.5, y * SCALE - 0.5, p.z),
        }
    }
}

struct Atlas {
    pixels: Vec<[u8; 4]>,
    vertices: Vec<Projection>,
}

impl Atlas {
    fn draw(&mut self, item: Item, parts: &[Option<Surface>]) {
        let (id, [x, y, z], [w, d, h], a) = item.placement();
        let Some(mesh) = &parts[id] else { return };
        let [gx, gy] = if matches!(id, 35 | 52 | 53 | 118..=121 | 152..=156) {
            item.grade()
        } else {
            [0.; 2]
        };
        let (s, c) = sin_cos(a);
        self.vertices.clear();
        self.vertices.extend(mesh.points.iter().map(|p| {
            let u = p.x * w * c + p.y * d * s;
            let v = p.y * d * c - p.x * w * s;
            Projection::new(Vec3::new(x + u, y + v, z + p.z * h + gx * u + gy * v))
        }));
        for &([i, j, k], color) in &mesh.tris {
            self.projected(self.vertices[i], self.vertices[j], self.vertices[k], color);
        }
    }

    fn face(&mut self, [a, b, c]: [Vec3; 3], color: u8) {
        self.projected(
            Projection::new(a),
            Projection::new(b),
            Projection::new(c),
            color,
        );
    }

    #[inline(always)]
    fn projected(&mut self, a: Projection, b: Projection, c: Projection, color: u8) {
        self.raster::<true>(a.sun, b.sun, c.sun, color);
        self.raster::<false>(a.top, b.top, c.top, color);
    }

    #[inline(always)]
    fn raster<const SUN: bool>(&mut self, a: Vec3, b: Vec3, c: Vec3, color: u8) {
        let u = b - a;
        let v = c - a;
        let det = u.x * v.y - u.y * v.x;
        if det.abs() < 0.037 {
            return;
        }
        // Most leaf tips fit between two texel centers. Reject those in
        // float space before the four saturating integer conversions. All
        // projected coordinates come from finite terrain and mesh data.
        let lo = |a: f32, b: f32| if a < b { a } else { b };
        let hi = |a: f32, b: f32| if a > b { a } else { b };
        let x0 = lo(lo(a.x, b.x), c.x).ceil();
        let x1 = hi(hi(a.x, b.x), c.x);
        if x0 > x1 {
            return;
        }
        let y0 = lo(lo(a.y, b.y), c.y).ceil();
        let y1 = hi(hi(a.y, b.y), c.y);
        if y0 > y1 {
            return;
        }
        let x0 = x0 as usize;
        let x1 = (x1 as usize).min(SIDE - 1);
        let y0 = y0 as usize;
        let y1 = (y1 as usize).min(SIDE - 1);
        if x0 > x1 || y0 > y1 {
            return;
        }
        let inv = det.recip();
        let (du, dv) = (v.y * inv, -u.y * inv);
        let dx = x0 as f32 - a.x;
        for y in y0..=y1 {
            let dy = y as f32 - a.y;
            let mut m = (dx * v.y - dy * v.x) * inv;
            let mut n = (dy * u.x - dx * u.y) * inv;
            let first = y * SIDE + x0;
            let end = y * SIDE + x1;
            for cell in &mut self.pixels[first..end + 1] {
                // Evaluate all edges together. On the two projected grids
                // the subpixel triangles alternate between taken and missed.
                if (m >= -0.0001) & (n >= -0.0001) & (m + n <= 1.0001) {
                    let z = a.z + u.z * m + v.z * n;
                    if SUN {
                        let depth = ((z + 96.) * 192. + 0.5) as u16;
                        if depth > u16::from_be_bytes([cell[0], cell[1]]) {
                            [cell[0], cell[1]] = depth.to_be_bytes();
                        }
                    } else {
                        let top = (z + 64.5) as u8;
                        if top >= cell[2] {
                            cell[2] = top;
                            cell[3] = color;
                        }
                    }
                }
                m += du;
                n += dv;
            }
        }
    }
}

fn bake() -> Vec<[u8; 4]> {
    let mut map = Atlas {
        pixels: vec![[0; 4]; SIDE * SIDE],
        vertices: Vec::new(),
    };
    let pigments = [
        [122, 158, 79],
        [136, 169, 152],
        [201, 107, 55],
        [125, 88, 160],
    ]
    .map(|c| paint(&c));
    for j in 0..250 {
        for i in 0..250 {
            let x = -500. + 4. * i as f32;
            let y = -140. + 4. * j as f32;
            let at = |u, v| Vec3::new(x + u, y + v, ground(x + u, y + v));
            let (a, b, c, d) = (at(0., 0.), at(4., 0.), at(4., 4.), at(0., 4.));
            let color = pigments[sector(x, y)];
            map.face([a, b, c], color);
            map.face([a, c, d], color);
        }
    }
    // Close only the subpixel gaps between boards. Use the actual
    // bearing height, grade and sag so light still passes under the span.
    for span in spans().iter().filter(|s| !s.arch()) {
        let [u, v] = span.axis;
        let pair = |i| {
            let t = span.half * (i as f32 / 12. - 1.);
            let x = span.center[0] + u * t;
            let y = span.center[1] + v * t;
            let z = span.top_at(x, y).unwrap() - 0.06;
            [
                Vec3::new(x - v * 0.81, y + u * 0.81, z),
                Vec3::new(x + v * 0.81, y - u * 0.81, z),
            ]
        };
        for i in 0..24 {
            let [a, b] = pair(i);
            let [c, d] = pair(i + 1);
            map.face([a, b, c], paint(&[148, 85, 39]));
            map.face([c, b, d], paint(&[148, 85, 39]));
        }
    }
    let parts = surfaces();
    for d in scenery() {
        map.draw(d.item, &parts);
    }
    crate::meadow::trees(|t| map.draw(t, &parts));
    // A vertical sheet has zero area from overhead. Record a narrow
    // band of aerated water in front of the rock for reflected rays.
    for (i, [x, y]) in FALLS.iter().copied().enumerate() {
        let crest = (floor(x, y + 0.1) + 64.5) as u8;
        for &[offset, width] in SPILLWAYS[i] {
            let col = |u: f32| ((u + 560.) * SCALE).round() as usize;
            let row = |v: f32| ((v + 200.) * SCALE).round() as usize;
            for j in row(y - 1.39)..row(y - 0.16) {
                for k in col(x + offset - width * 0.5)..col(x + offset + width * 0.5) {
                    let cell = &mut map.pixels[j * SIDE + k];
                    cell[2] = crest;
                    cell[3] = 0;
                }
            }
        }
    }
    map.pixels
}

pub(crate) fn texture() -> Vec<u8> {
    bake().into_flattened()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeated_canopies_only_project_points_referenced_by_shadow_faces() {
        let parts = surfaces();
        for (id, surface) in parts.iter().enumerate() {
            let Some(surface) = surface else { continue };
            let mut used = vec![false; surface.points.len()];
            for (triangle, _) in &surface.tris {
                for &i in triangle {
                    used[i] = true;
                }
            }
            let waste = used.into_iter().filter(|p| !p).count();
            assert_eq!(waste, 0, "model {id} still transforms unused vertices");
        }
    }

    #[test]
    fn the_static_atlas_only_decodes_scenery() {
        let parts = surfaces();
        for id in (0..14).chain([30, 31, 60, 89]) {
            assert!(parts[id].is_none());
        }
        for id in [19, 52, 92, 102, 121] {
            assert!(!parts[id].as_ref().unwrap().tris.is_empty());
        }
    }

    #[test]
    fn visibility_tracks_the_actual_roofs_and_the_open_air_above_them() {
        let data = bake();
        let sample = |u: f32, v: f32| {
            let x = ((u + 560.) * SIDE as f32 / 1120.) as usize;
            let y = ((v + 200.) * SIDE as f32 / 1120.) as usize;
            data[x + y * SIDE]
        };
        let mut lit = 0;
        let mut decks = 0;
        for s in spans().iter().filter(|s| !s.arch()) {
            let [x, y, ..] = s.center;
            let h = s.top_at(x, y).unwrap();
            let [r, g, _, _] = sample(x + h * 0.78, y + h * 0.54);
            let sun = u16::from_be_bytes([r, g]) as f32 / 192. - 96.;
            assert!(sun > h - 0.6, "missing deck above {x},{y}: {sun} for {h}");
            lit += usize::from((sun - h).abs() < 0.36);
            let [_, _, top, _] = sample(x, y);
            assert!(top as f32 - 64. >= h - 1.1);
            decks += 1;
        }
        assert!(lit > decks / 2);
        for b in blocks().iter().filter(|b| b.kind >= wards::FIRST) {
            let [_, _, top, _] = sample(b.x, b.y);
            assert!(
                top as f32 - 64. >= b.top - 1.,
                "{b:?} is missing in the water survey"
            );
        }
    }
}

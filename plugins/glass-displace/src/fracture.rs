use crate::glass::{HeightSample, ProceduralSettings, Shape, hash01};
use std::f32::consts::TAU;

type Point = [f32; 2];

pub(crate) struct Surface {
    pub height: HeightSample,
    pub slope: Point,
}

pub(crate) struct Fracture {
    pattern: Pattern,
    scale: f32,
    width: f32,
    seed: u32,
    aspect: f32,
}

enum Pattern {
    Sheet(Vec<Node>),
    Impact(Vec<Sector>),
}

#[derive(Clone, Copy)]
struct Face {
    id: u32,
    tilt: Point,
}

impl Face {
    fn new(id: u32) -> Self {
        let (sin, cos) = (hash01(id ^ 1267) * TAU).sin_cos();
        let amount = 0.09 + 0.48 * hash01(id ^ 449);
        Self {
            id,
            tilt: [cos * amount, sin * amount],
        }
    }
}

// Distance and inward direction of the closest cut, in pattern coordinates.
struct Edge {
    distance: f32,
    inward: Point,
}

impl Edge {
    fn consider(&mut self, distance: f32, normal: Point) {
        if distance.abs() < self.distance {
            self.distance = distance.abs();
            self.inward = normal.map(|v| v * distance.signum());
        }
    }
}

impl Fracture {
    pub fn prepare(s: ProceduralSettings, bounds: [f32; 4]) -> Option<Self> {
        let (pattern, scale, aspect) = match s.shape {
            Shape::Shards => {
                let mut nodes = Vec::new();
                let (sin, cos) = s.rotation.sin_cos();
                let margin = s.shard_size + s.crack_width;
                // Prune in layer space; tile size, preview scale and crop must never
                // affect the sequence of cuts or the IDs of the visible fragments.
                let visible = |polygon: &[Point]| {
                    let mut sides = [false; 4];
                    for &[x, y] in polygon {
                        let u = (x * cos - y * sin) * s.shard_size + s.center[0];
                        let v = (x * sin + y * cos) * s.shard_size + s.center[1];
                        sides[0] |= u >= bounds[0] - margin;
                        sides[1] |= v >= bounds[1] - margin;
                        sides[2] |= u <= bounds[2] + margin;
                        sides[3] |= v <= bounds[3] + margin;
                    }
                    sides.into_iter().all(|side| side)
                };
                let r = 131072.;
                split(
                    &mut nodes,
                    &[[-r, -r], [r, -r], [r, r], [-r, r]],
                    s.seed,
                    0,
                    &visible,
                );
                (Pattern::Sheet(nodes), s.shard_size, 1.)
            }
            Shape::ImpactGlass => (Pattern::Impact(sectors(s)), s.size * 0.5, s.aspect),
            _ => return None,
        };
        Some(Self {
            pattern,
            scale,
            width: s.crack_width * 0.5 / scale,
            seed: s.seed,
            aspect,
        })
    }

    pub fn sample(&self, [x, y]: Point) -> Surface {
        let mut p = [x / self.scale, y * self.aspect / self.scale];
        let mut edge = Edge {
            distance: f32::INFINITY,
            inward: [0.; 2],
        };
        let (face, gain) = match &self.pattern {
            Pattern::Sheet(nodes) => {
                warp(&mut p, self.seed, 1., 1.);
                let mut i = 0;
                loop {
                    let Some(&node) = nodes.get(i) else {
                        return flat();
                    };
                    match node {
                        Node::Cut {
                            normal,
                            offset,
                            children,
                        } => {
                            let d = dot(normal, p) - offset;
                            edge.consider(d, normal);
                            i = children[usize::from(d >= 0.)];
                        }
                        Node::Piece(face) => break (face, 1.),
                    }
                }
            }
            Pattern::Impact(sectors) => {
                if dot(p, p) >= 1. {
                    return flat();
                }
                let scale = 0.24 * (dot(p, p) * 120.).min(1.);
                warp(&mut p, self.seed, scale, 4.);
                let radius = dot(p, p).sqrt();
                let angle = p[1].atan2(p[0]).rem_euclid(TAU);
                let index = sectors
                    .partition_point(|s| s.start <= angle)
                    .saturating_sub(1);
                let (face, gain) = sectors[index].sample(angle, radius, &mut edge);
                if gain <= 0. {
                    return flat();
                }
                (face, gain)
            }
        };
        // Correct bevel width and direction for an elliptical impact.
        edge.inward[1] *= self.aspect;
        let stretch = dot(edge.inward, edge.inward).sqrt().max(0.001);
        let bevel = if self.width > 0. {
            (1. - edge.distance / (self.width * stretch)).max(0.)
        } else {
            0.
        };
        let mut slope = face.tilt;
        for (v, n) in slope.iter_mut().zip(edge.inward) {
            *v = (*v - n * (2.4 * bevel.sqrt() / stretch)) * gain;
        }
        Surface {
            height: HeightSample {
                value: (0.62 + face.tilt[0] * 0.45) * (1. - bevel) * gain,
                facet_id: face.id,
            },
            slope,
        }
    }
}

fn flat() -> Surface {
    Surface {
        height: HeightSample {
            value: 0.,
            facet_id: 0,
        },
        slope: [0.; 2],
    }
}

fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

// Continuous, piecewise linear bends. All incident edges use the same warp,
// so a T junction remains closed even at the smallest scale.
fn warp(p: &mut Point, seed: u32, scale: f32, frequency: f32) {
    for (axis, phase) in [(0, seed), (1, seed ^ 0x4281_ab23)] {
        let t = (p[1 - axis] * 3.7 + p[axis] * 1.3) * frequency;
        let noise = |x: f32| {
            let u = x.floor();
            let value = |i: i32| hash01(phase ^ i as u32) - 0.5;
            let a = value(u as i32);
            let b = value((u as i32).saturating_add(1));
            a + (b - a) * (x - u)
        };
        p[axis] += scale * (0.095 * noise(t) + 0.016 * noise(t * 4.91 + 18.));
    }
}

#[derive(Clone, Copy)]
enum Node {
    Cut {
        normal: Point,
        offset: f32,
        children: [usize; 2],
    },
    Piece(Face),
}

// A crack traverses the remaining convex piece and arrests at earlier cuts.
// Splitting across a long chord limits slivers without imposing a grid.
fn split(
    nodes: &mut Vec<Node>,
    polygon: &[Point],
    id: u32,
    depth: u32,
    visible: &impl Fn(&[Point]) -> bool,
) -> usize {
    let index = nodes.len();
    if polygon.len() < 3 || !visible(polygon) {
        return usize::MAX;
    }
    let origin = polygon[0];
    let mut area = 0.;
    let mut longest = 0.;
    let mut chord = [1., 0.];
    for (i, &[x, y]) in polygon.iter().enumerate() {
        let [u, v] = polygon[(i + 1) % polygon.len()];
        area += (x - origin[0]) * (v - origin[1]) - (y - origin[1]) * (u - origin[0]);
        for &[a, b] in &polygon[..i] {
            let d = [x - a, y - b];
            let length = dot(d, d);
            if length > longest {
                longest = length;
                chord = d;
            }
        }
    }
    nodes.push(Node::Piece(Face::new(id)));
    if area.abs() < 0.55 + 5.5 * hash01(id).powi(2) || depth >= 80 {
        return index;
    }
    let (sin, cos) = ((hash01(id ^ 3889) - 0.5) * 2.2).sin_cos();
    let normal = [
        chord[0] * cos - chord[1] * sin,
        chord[1] * cos + chord[0] * sin,
    ]
    .map(|x| x / longest.sqrt());
    let (mut low, mut high) = (f32::INFINITY, f32::NEG_INFINITY);
    for &p in polygon {
        let v = dot(normal, p);
        low = low.min(v);
        high = high.max(v);
    }
    let offset = low + (high - low) * (0.23 + 0.54 * hash01(id ^ 2017));
    let mut parts = [
        Vec::with_capacity(polygon.len() + 1),
        Vec::with_capacity(polygon.len() + 1),
    ];
    let mut a = *polygon.last().unwrap();
    let mut da = dot(a, normal) - offset;
    for &b in polygon {
        let db = dot(b, normal) - offset;
        if (da >= 0.) != (db >= 0.) {
            let t = da / (da - db);
            let hit = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            for part in &mut parts {
                part.push(hit);
            }
        }
        parts[usize::from(db >= 0.)].push(b);
        a = b;
        da = db;
    }
    let key = id.wrapping_mul(1664525).wrapping_add(1013904223);
    let children = [0, 1].map(|i| {
        split(
            nodes,
            &parts[i],
            key ^ (i as u32 * 0x9e3779b9),
            depth + 1,
            visible,
        )
    });
    // Skip distant ancestors when all visible pixels lie on one side.
    nodes[index] = match children {
        [usize::MAX, usize::MAX] => return usize::MAX,
        [usize::MAX, i] | [i, usize::MAX] => nodes[i],
        _ => Node::Cut {
            normal,
            offset,
            children,
        },
    };
    index
}

struct Sector {
    start: f32,
    span: f32,
    left_reach: f32,
    right_reach: f32,
    tangent: Point,
    bands: Vec<Band>,
}

struct Band {
    left: f32,
    right: f32,
    bow: f32,
    face: Face,
    fork: Option<(Face, f32)>,
}

// Relative damage controls, not a material calibration. Higher resistance
// limits branching and shortens cracks as the driving stress dissipates.
fn sectors(s: ProceduralSettings) -> Vec<Sector> {
    let damage = (0.16 + 0.84 * s.impact_strength) / (0.75 + 0.65 * s.thickness);
    // Keep the same seeded paths throughout an animation. Changing the
    // angular divisor would rotate every existing crack when a ray appears.
    let count = 19_u32;
    let ray = |i: u32| {
        let id = s.seed ^ (i % count).wrapping_mul(0x85ebca6b);
        let jitter = if i.is_multiple_of(count) {
            0.
        } else {
            hash01(id ^ 1001) * 0.82 - 0.41
        };
        let reach = (0.26 + 0.86 * damage) * (0.42 + 0.58 * hash01(id ^ 2557).powi(2));
        ((i as f32 + jitter) * TAU / count as f32, reach.min(0.98))
    };
    (0..count)
        .map(|i| {
            let (start, left_reach) = ray(i);
            let (end, right_reach) = ray(i + 1);
            let mut bands = Vec::with_capacity(16);
            let mut radius = 0.025;
            for j in 0..16_u32 {
                let id = s.seed ^ (i * 31 + j).wrapping_mul(0x9e3779b9);
                let step = (0.014 + 0.034 * s.thickness + radius * 0.46)
                    * (0.55 + 1.05 * hash01(id))
                    / (0.5 + damage);
                radius += step;
                // Let arcs slide through the fading tips instead of replacing
                // the outermost face whenever the shorter ray crosses an arc.
                let r = if j == 15 { 2. } else { radius };
                let opening = ((damage * 0.38 - hash01(id ^ 621)) * 8.).clamp(0., 1.);
                bands.push(Band {
                    left: r + step * (hash01(id ^ 713) - 0.5) * 0.47,
                    right: r + step * (hash01(id ^ 197) - 0.5) * 0.47,
                    bow: step * (hash01(id ^ 344) - 0.5) * 0.32,
                    face: Face::new(id),
                    fork: (j > 0 && opening > 0.).then(|| (Face::new(id ^ 2093), 0.62 * opening)),
                });
                if radius > 1.8 {
                    break;
                }
            }
            let (sin, cos) = ((start + end) * 0.5).sin_cos();
            Sector {
                start,
                span: end - start,
                left_reach,
                right_reach,
                tangent: [-sin, cos],
                bands,
            }
        })
        .collect()
}

impl Sector {
    fn sample(&self, angle: f32, r: f32, edge: &mut Edge) -> (Face, f32) {
        let t = ((angle - self.start) / self.span).clamp(0., 1.);
        let reach = self.left_reach + (self.right_reach - self.left_reach) * t;
        let gain = ((reach - r) / (0.32 * reach)).clamp(0., 1.) * (1. - 0.65 * r);
        if gain <= 0. {
            return (self.bands[0].face, 0.);
        }
        let width = self.span * r;
        edge.consider(t * width, self.tangent);
        edge.consider((t - 1.) * width, self.tangent);
        let radial = [self.tangent[1], -self.tangent[0]];
        let mut inner = 0.;
        for band in &self.bands {
            let outer = band.left + (band.right - band.left) * t + band.bow * 4. * t * (1. - t);
            edge.consider(r - outer, radial);
            if r <= outer {
                if let Some((fork, opening)) = band.fork {
                    // Start on the parent ray and terminate at the next arc.
                    let d = t - opening * ((r - inner) / (outer - inner).max(0.001) - 0.22).max(0.);
                    edge.consider(d * width, self.tangent);
                    if d < 0. {
                        return (fork, gain);
                    }
                }
                return (band.face, gain);
            }
            inner = outer;
        }
        (self.bands.last().unwrap().face, gain)
    }
}

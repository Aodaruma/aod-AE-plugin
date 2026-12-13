#[cfg(test)]
thread_local! {
    static PREPARED_PROCEDURAL_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HeightSource {
    Procedural,
    CustomMap,
    InputLuma,
    InputAlpha,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Shape {
    Sphere,
    RoundedRectangle,
    Diamond,
    Ring,
    Shards,
    ImpactGlass,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum MapChannel {
    Luma,
    Alpha,
    Red,
    Green,
    Blue,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Sampling {
    Nearest,
    Bilinear,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum EdgeMode {
    Transparent,
    Clamp,
    Tile,
    Mirror,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DebugView {
    Final,
    Height,
    Normal,
    Displacement,
    FacetId,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ProceduralSettings {
    pub shape: Shape,
    pub center: [f32; 2],
    pub size: f32,
    pub aspect: f32,
    pub rotation: f32,
    pub roundness: f32,
    pub ring_width: f32,
    pub shard_size: f32,
    pub crack_width: f32,
    pub impact_strength: f32,
    pub thickness: f32,
    pub seed: u32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct HeightSample {
    pub value: f32,
    pub facet_id: u32,
}

pub(crate) struct PreparedProcedural {
    settings: ProceduralSettings,
    half_width: f32,
    half_height: f32,
    rotation_cos: f32,
    rotation_sin: f32,
    rounded_exponent: f32,
    ring_half_band: f32,
    fracture: Option<crate::fracture::Fracture>,
}

impl PreparedProcedural {
    #[cfg(test)]
    pub(crate) fn new(settings: ProceduralSettings) -> Self {
        Self::prepare(settings, [-128., -128., 128., 128.])
    }

    pub(crate) fn prepare(settings: ProceduralSettings, bounds: [f32; 4]) -> Self {
        #[cfg(test)]
        PREPARED_PROCEDURAL_BUILDS.with(|builds| builds.set(builds.get() + 1));
        let half_width = (settings.size * 0.5).max(1.0e-4);
        let half_height = (half_width / settings.aspect.max(1.0e-4)).max(1.0e-4);
        let rotation_cos = settings.rotation.cos();
        let rotation_sin = settings.rotation.sin();
        let rounded_exponent = 16.0 - settings.roundness.clamp(0.0, 1.0) * 14.0;
        let ring_half_band = settings.ring_width.clamp(0.01, 1.0) * 0.5;
        Self {
            settings,
            half_width,
            half_height,
            rotation_cos,
            rotation_sin,
            rounded_exponent,
            ring_half_band,
            fracture: crate::fracture::Fracture::prepare(settings, bounds),
        }
    }

    pub(crate) fn height(&self, x: f32, y: f32) -> HeightSample {
        let [local_x, local_y] = self.local(x, y);

        match self.settings.shape {
            Shape::Sphere => {
                let nx = local_x / self.half_width;
                let ny = local_y / self.half_height;
                let radius = nx.hypot(ny);
                HeightSample {
                    value: (1.0 - radius * radius).max(0.0).sqrt(),
                    facet_id: 0,
                }
            }
            Shape::RoundedRectangle => {
                let nx = local_x / self.half_width;
                let ny = local_y / self.half_height;
                let distance = (nx.abs().powf(self.rounded_exponent)
                    + ny.abs().powf(self.rounded_exponent))
                .powf(1.0 / self.rounded_exponent);
                HeightSample {
                    value: (1.0 - distance).clamp(0.0, 1.0),
                    facet_id: 0,
                }
            }
            Shape::Diamond => {
                let nx = local_x / self.half_width;
                let ny = local_y / self.half_height;
                HeightSample {
                    value: (1.0 - nx.abs() - ny.abs()).clamp(0.0, 1.0),
                    facet_id: 0,
                }
            }
            Shape::Ring => {
                let nx = local_x / self.half_width;
                let ny = local_y / self.half_height;
                let distance = (nx.hypot(ny) - 0.65).abs();
                HeightSample {
                    value: (1.0 - distance / self.ring_half_band).clamp(0.0, 1.0),
                    facet_id: 0,
                }
            }
            Shape::Shards | Shape::ImpactGlass => {
                self.fracture
                    .as_ref()
                    .unwrap()
                    .sample([local_x, local_y])
                    .height
            }
        }
    }

    fn local(&self, x: f32, y: f32) -> [f32; 2] {
        let dx = x - self.settings.center[0];
        let dy = y - self.settings.center[1];
        [
            dx * self.rotation_cos + dy * self.rotation_sin,
            -dx * self.rotation_sin + dy * self.rotation_cos,
        ]
    }

    pub(crate) fn shard_slope(&self, x: f32, y: f32, strength: f32) -> Option<[f32; 2]> {
        let [u, v] = self.fracture.as_ref()?.sample(self.local(x, y)).slope;
        let scale = strength * 0.01;
        Some([
            (u * self.rotation_cos - v * self.rotation_sin) * scale,
            (u * self.rotation_sin + v * self.rotation_cos) * scale,
        ])
    }
}

#[cfg(test)]
fn procedural_height(x: f32, y: f32, settings: ProceduralSettings) -> HeightSample {
    PreparedProcedural::new(settings).height(x, y)
}

pub(crate) fn central_difference<F>(
    x: f32,
    y: f32,
    radius: f32,
    strength: f32,
    mut height_at: F,
) -> [f32; 2]
where
    F: FnMut(f32, f32) -> f32,
{
    let radius = radius.max(0.25);
    let dx = (height_at(x + radius, y) - height_at(x - radius, y)) / (2.0 * radius);
    let dy = (height_at(x, y + radius) - height_at(x, y - radius)) / (2.0 * radius);
    let nx = -dx * strength;
    let ny = -dy * strength;
    [finite(nx), finite(ny)]
}

pub(crate) fn map_level(value: f32, black: f32, white: f32, invert: bool) -> f32 {
    let denominator = white - black;
    let mut normalized = if denominator.abs() <= 1.0e-6 {
        if value >= white { 1.0 } else { 0.0 }
    } else {
        ((value - black) / denominator).clamp(0.0, 1.0)
    };
    if invert {
        normalized = 1.0 - normalized;
    }
    finite(normalized).clamp(0.0, 1.0)
}

pub(crate) fn facet_color(id: u32) -> [f32; 3] {
    [
        hash01(id ^ 0x68BC_21EB),
        hash01(id ^ 0x02E5_BE93),
        hash01(id ^ 0x967A_889B),
    ]
}

fn cell_hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut value =
        seed ^ (x as u32).wrapping_mul(0x9E37_79B9) ^ (y as u32).wrapping_mul(0x85EB_CA6B);
    value ^= value >> 16;
    value = value.wrapping_mul(0x7FEB_352D);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846C_A68B);
    value ^ (value >> 16)
}

pub(crate) fn hash01(value: u32) -> f32 {
    (cell_hash(value as i32, (value >> 16) as i32, 0xC2B2_AE35) as f64 / u32::MAX as f64) as f32
}

fn finite(value: f32) -> f32 {
    if value.is_finite() { value } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(shape: Shape) -> ProceduralSettings {
        ProceduralSettings {
            shape,
            center: [50.0, 50.0],
            size: 100.0,
            aspect: 1.0,
            rotation: 0.0,
            roundness: 0.5,
            ring_width: 0.25,
            shard_size: 48.0,
            crack_width: 1.5,
            impact_strength: 0.6,
            thickness: 0.4,
            seed: 42,
        }
    }

    fn legacy_procedural_height(x: f32, y: f32, settings: ProceduralSettings) -> HeightSample {
        let half_width = (settings.size * 0.5).max(1.0e-4);
        let half_height = (half_width / settings.aspect.max(1.0e-4)).max(1.0e-4);
        let dx = x - settings.center[0];
        let dy = y - settings.center[1];
        let cos = settings.rotation.cos();
        let sin = settings.rotation.sin();
        let local_x = dx * cos + dy * sin;
        let local_y = -dx * sin + dy * cos;
        let nx = local_x / half_width;
        let ny = local_y / half_height;
        let radius = nx.hypot(ny);

        match settings.shape {
            Shape::Sphere => HeightSample {
                value: (1.0 - radius * radius).max(0.0).sqrt(),
                facet_id: 0,
            },
            Shape::RoundedRectangle => {
                let exponent = 16.0 - settings.roundness.clamp(0.0, 1.0) * 14.0;
                let distance =
                    (nx.abs().powf(exponent) + ny.abs().powf(exponent)).powf(1.0 / exponent);
                HeightSample {
                    value: (1.0 - distance).clamp(0.0, 1.0),
                    facet_id: 0,
                }
            }
            Shape::Diamond => HeightSample {
                value: (1.0 - nx.abs() - ny.abs()).clamp(0.0, 1.0),
                facet_id: 0,
            },
            Shape::Ring => {
                let half_band = settings.ring_width.clamp(0.01, 1.0) * 0.5;
                let distance = (radius - 0.65).abs();
                HeightSample {
                    value: (1.0 - distance / half_band).clamp(0.0, 1.0),
                    facet_id: 0,
                }
            }
            _ => unreachable!("only the original basic shapes are compared"),
        }
    }

    #[test]
    fn basic_shapes_match_legacy_height_bitwise() {
        for shape in [
            Shape::Sphere,
            Shape::RoundedRectangle,
            Shape::Diamond,
            Shape::Ring,
        ] {
            let mut controls = settings(shape);
            controls.aspect = 1.37;
            controls.rotation = 0.43;
            controls.roundness = 0.63;
            controls.ring_width = 0.31;
            let prepared = PreparedProcedural::new(controls);
            for [x, y] in [
                [3.25, -7.5],
                [36.125, 41.75],
                [50.0, 50.0],
                [63.5, 57.25],
                [112.0, 91.0],
            ] {
                let expected = legacy_procedural_height(x, y, controls);
                let actual = prepared.height(x, y);
                assert_eq!(
                    actual.value.to_bits(),
                    expected.value.to_bits(),
                    "{shape:?}"
                );
                assert_eq!(actual.facet_id, expected.facet_id, "{shape:?}");
            }
        }
    }

    #[test]
    fn prepared_procedural_builds_render_constants_once() {
        let controls = settings(Shape::ImpactGlass);
        PREPARED_PROCEDURAL_BUILDS.with(|builds| builds.set(0));
        let prepared = PreparedProcedural::new(controls);
        for x in 0..16 {
            let _ = prepared.height(x as f32 * 3.25, 42.0);
        }
        PREPARED_PROCEDURAL_BUILDS.with(|builds| assert_eq!(builds.get(), 1));

        PREPARED_PROCEDURAL_BUILDS.with(|builds| builds.set(0));
        for x in 0..16 {
            let _ = procedural_height(x as f32 * 3.25, 42.0, controls);
        }
        PREPARED_PROCEDURAL_BUILDS.with(|builds| assert_eq!(builds.get(), 16));
    }

    #[test]
    fn bounded_shapes_are_high_at_center_and_zero_outside() {
        for shape in [Shape::Sphere, Shape::RoundedRectangle, Shape::Diamond] {
            let controls = settings(shape);
            assert!(procedural_height(50.0, 50.0, controls).value > 0.9);
            assert_eq!(procedural_height(200.0, 50.0, controls).value, 0.0);
        }
    }

    #[test]
    fn ring_peaks_away_from_center() {
        let controls = settings(Shape::Ring);
        assert_eq!(procedural_height(50.0, 50.0, controls).value, 0.0);
        assert!(procedural_height(82.5, 50.0, controls).value > 0.99);
    }

    #[test]
    fn flat_height_has_zero_normal() {
        let normal = central_difference(10.0, 20.0, 1.0, 100.0, |_, _| 0.5);
        assert_eq!(normal, [0.0, 0.0]);
    }

    #[test]
    fn central_difference_detects_ramp_direction() {
        let normal = central_difference(0.0, 0.0, 1.0, 2.0, |x, y| x + y * 2.0);
        assert!((normal[0] + 2.0).abs() < 1.0e-6);
        assert!((normal[1] + 4.0).abs() < 1.0e-6);
    }

    #[test]
    fn cracks_only_affect_the_bevel_and_crops_keep_the_same_shards() {
        for shape in [Shape::Shards, Shape::ImpactGlass] {
            let mut controls = settings(shape);
            controls.rotation = 0.47;
            controls.size = 220.;
            let whole = PreparedProcedural::new(controls);
            let crop = PreparedProcedural::prepare(controls, [15., 15., 85., 85.]);
            controls.crack_width = 0.;
            let bare = PreparedProcedural::new(controls);
            let mut changed = 0;
            let mut pieces = std::collections::HashSet::new();
            for y in 15..85 {
                for x in 15..85 {
                    let (x, y) = (x as f32, y as f32);
                    let id = whole.height(x, y).facet_id;
                    pieces.insert(id);
                    assert_eq!(id, bare.height(x, y).facet_id);
                    let slope = whole.shard_slope(x, y, 100.).unwrap();
                    assert_eq!(Some(slope), crop.shard_slope(x, y, 100.));
                    changed += usize::from(Some(slope) != bare.shard_slope(x, y, 100.));
                }
            }
            assert!(pieces.len() > 2);
            assert!((1..4900).contains(&changed));
        }
    }

    #[test]
    fn adjacent_impact_keyframes_preserve_shard_ids() {
        // These pairs used to change the number of sectors and remap the sheet.
        for seed in [1, 42, 193] {
            for (strength, thickness, ds, dt) in [(0.621, 0.4, 0.001, 0.), (0.6, 0.359, 0., 0.001)]
            {
                let mut s = settings(Shape::ImpactGlass);
                s.seed = seed;
                s.center = [0.; 2];
                s.size = 1000.;
                s.impact_strength = strength;
                s.thickness = thickness;
                let before = PreparedProcedural::new(s);
                s.impact_strength += ds;
                s.thickness += dt;
                let after = PreparedProcedural::new(s);
                let mut affected = 0;
                let mut changed = 0;
                for y in (-500..500).step_by(5) {
                    for x in (-500..500).step_by(5) {
                        let a = before.height(x as f32, y as f32).facet_id;
                        let b = after.height(x as f32, y as f32).facet_id;
                        affected += usize::from(a != 0 || b != 0);
                        changed += usize::from(a != b);
                    }
                }
                assert!(
                    changed * 50 < affected,
                    "seed {seed}, load {strength}, thickness {thickness}: {changed}/{affected}"
                );
            }
        }
    }

    #[test]
    fn impact_is_centered_bounded_and_responds_to_load_and_thickness() {
        let mut controls = settings(Shape::ImpactGlass);
        controls.size = 200.;
        let count = |controls| {
            let field = PreparedProcedural::new(controls);
            assert_eq!(field.height(50., 50.).value, 0.);
            assert_eq!(field.shard_slope(151., 50., 100.), Some([0.; 2]));
            let mut ids = std::collections::HashSet::new();
            for y in -50..150 {
                for x in -50..150 {
                    ids.insert(field.height(x as f32, y as f32).facet_id);
                }
            }
            ids.len()
        };
        let default = count(controls);
        controls.impact_strength = 1.;
        let hard = count(controls);
        assert!(hard > default);
        controls.thickness = 1.;
        assert!(count(controls) < hard);
    }

    #[test]
    fn map_levels_support_inversion_and_reversed_range() {
        assert!((map_level(0.5, 0.0, 1.0, false) - 0.5).abs() < 1.0e-6);
        assert!((map_level(0.25, 0.0, 1.0, true) - 0.75).abs() < 1.0e-6);
        assert!((map_level(0.25, 1.0, 0.0, false) - 0.75).abs() < 1.0e-6);
    }

    #[test]
    fn facet_debug_color_is_stable_and_bounded() {
        let color = facet_color(1234);
        assert!(color.iter().all(|value| (0.0..=1.0).contains(value)));
        assert_eq!(color, facet_color(1234));
    }
}

#![allow(clippy::drop_non_drop, clippy::question_mark)]
use ae::pf::*;
use after_effects as ae;
use utils::ToPixel;

#[derive(Eq, PartialEq, Hash, Clone, Copy, Debug)]
enum Params {
    Operation,
    Channels,
    Radius,
    Shape,
    Map,
    MapChannel,
    InvertMap,
}
#[derive(Default)]
struct Plugin;
ae::define_effect!(Plugin, (), Params);
const PLUGIN_DESCRIPTION: &str =
    "Applies spatially varying minimum and maximum filters using a radius map.";

impl AdobePluginGlobal for Plugin {
    fn params_setup(&self, p: &mut Parameters<Params>, _: InData, _: OutData) -> Result<(), Error> {
        for (id, name, opts, default) in [
            (
                Params::Operation,
                "Operation",
                &["Maximum", "Minimum"][..],
                1,
            ),
            (
                Params::Channels,
                "Channels",
                &["Alpha", "Color", "Color & Alpha"][..],
                1,
            ),
            (
                Params::Shape,
                "Shape",
                &["Circle", "Square", "Horizontal", "Vertical"][..],
                1,
            ),
            (
                Params::MapChannel,
                "Map Channel",
                &["Luminance", "Red", "Green", "Blue", "Alpha"][..],
                1,
            ),
        ] {
            p.add(
                id,
                name,
                PopupDef::setup(|d| {
                    d.set_options(opts);
                    d.set_default(default);
                }),
            )?;
        }
        p.add(
            Params::Radius,
            "Radius (px)",
            FloatSliderDef::setup(|d| {
                d.set_valid_min(0.0);
                d.set_valid_max(100.0);
                d.set_slider_min(0.0);
                d.set_slider_max(32.0);
                d.set_default(5.0);
                d.set_precision(1);
            }),
        )?;
        p.add(Params::Map, "Radius Map", LayerDef::setup(|_| {}))?;
        p.add(
            Params::InvertMap,
            "Invert Map",
            CheckBoxDef::setup(|d| {
                d.set_default(false);
            }),
        )?;
        Ok(())
    }
    fn handle_command(
        &mut self,
        cmd: ae::Command,
        input: InData,
        mut out: OutData,
        p: &mut Parameters<Params>,
    ) -> Result<(), Error> {
        match cmd {
            ae::Command::About => out.set_return_msg(&format!(
                "AOD_MinimaxMap {}\r{PLUGIN_DESCRIPTION}",
                env!("CARGO_PKG_VERSION")
            )),
            ae::Command::GlobalSetup => out.set_out_flag2(OutFlags2::SupportsSmartRender, false),
            ae::Command::Render {
                in_layer,
                mut out_layer,
            } => {
                let operation = p.get(Params::Operation)?.as_popup()?.value();
                let channels = p.get(Params::Channels)?.as_popup()?.value();
                let radius = p.get(Params::Radius)?.as_float_slider()?.value() as f32;
                let shape = p.get(Params::Shape)?.as_popup()?.value();
                let map_channel = p.get(Params::MapChannel)?.as_popup()?.value();
                let invert = p.get(Params::InvertMap)?.as_checkbox()?.value();
                let map_param = p.checkout(Params::Map)?;
                let map_layer = map_param.as_layer()?.value();
                let map = map_layer.as_ref().map(read_image);
                let src = read_image(&in_layer);
                let settings = Settings {
                    operation,
                    channels,
                    radius,
                    shape,
                    map_channel,
                    invert,
                    sx: f32::from(input.downsample_x()).max(0.001),
                    sy: f32::from(input.downsample_y()).max(0.001),
                };
                let scattered =
                    if settings.operation == 1 && settings.channels != 2 && map.is_some() {
                        Some(mapped_maximum(&src, map.as_ref(), &settings))
                    } else {
                        None
                    };
                let kind = out_layer.world_type();
                out_layer.iterate(0, out_layer.height() as i32, None, |x, y, mut dst| {
                    let pixel = if let Some(image) = scattered.as_ref() {
                        image
                            .pixels
                            .get(y as usize * image.width + x as usize)
                            .copied()
                            .unwrap_or_else(clear)
                    } else {
                        filter_at(&src, map.as_ref(), x as usize, y as usize, &settings)
                    };
                    match kind {
                        ae::aegp::WorldType::U8 => dst.set_from_u8(pixel.to_pixel8()),
                        ae::aegp::WorldType::U15 => dst.set_from_u16(pixel.to_pixel16()),
                        _ => dst.set_from_f32(pixel),
                    }
                    Ok(())
                })?;
            }
            _ => {}
        }
        Ok(())
    }
}
fn mapped_maximum(src: &Image, map: Option<&Image>, s: &Settings) -> Image {
    mapped_maximum_impl(src, map, s, true)
}
fn mapped_maximum_impl(src: &Image, map: Option<&Image>, s: &Settings, optimize: bool) -> Image {
    let mut output = src.clone();
    // A fully opaque rectangle already contains every possible alpha contribution.
    // For black pixels it also contains every possible premultiplied RGB contribution.
    let stride = src.width + 1;
    let mut opaque = if optimize {
        vec![0_u64; stride * (src.height + 1)]
    } else {
        Vec::new()
    };
    if optimize {
        for y in 0..src.height {
            let mut row = 0_u64;
            for x in 0..src.width {
                row += u64::from(src.pixels[y * src.width + x].alpha >= 1.0);
                opaque[(y + 1) * stride + x + 1] = opaque[y * stride + x + 1] + row;
            }
        }
    }
    for y in 0..src.height {
        for x in 0..src.width {
            let source = src.pixels[y * src.width + x];
            if source.alpha <= 0.0 {
                continue;
            }
            let radius = s.radius.max(0.0)
                * map_value(map, x, y, src.width, src.height, s.map_channel, s.invert);
            if radius <= 0.0 {
                continue;
            }
            let rx = (radius * s.sx).ceil() as i32;
            let ry = (radius * s.sy).ceil() as i32;
            if optimize
                && source.alpha == 1.0
                && (s.channels == 1
                    || (source.red == 0.0 && source.green == 0.0 && source.blue == 0.0))
            {
                let x0 = (x as i32 - rx).max(0) as usize;
                let y0 = (y as i32 - ry).max(0) as usize;
                let x1 = (x as i32 + rx + 1).min(src.width as i32) as usize;
                let y1 = (y as i32 + ry + 1).min(src.height as i32) as usize;
                let count = opaque[y1 * stride + x1] + opaque[y0 * stride + x0]
                    - opaque[y0 * stride + x1]
                    - opaque[y1 * stride + x0];
                if count == ((x1 - x0) * (y1 - y0)) as u64 {
                    continue;
                }
            }
            for dy in -ry..=ry {
                for dx in -rx..=rx {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if nx < 0 || ny < 0 || nx >= src.width as i32 || ny >= src.height as i32 {
                        continue;
                    }
                    let (ux, uy) = (dx as f32 / s.sx, dy as f32 / s.sy);
                    let distance = match s.shape {
                        2 => ux.abs().max(uy.abs()),
                        3 if dy == 0 => ux.abs(),
                        4 if dx == 0 => uy.abs(),
                        3 | 4 => continue,
                        _ => ux.hypot(uy),
                    };
                    let coverage = (radius - distance + 1.0).clamp(0.0, 1.0);
                    if coverage <= 0.0 {
                        continue;
                    }
                    let dest = &mut output.pixels[ny as usize * src.width + nx as usize];
                    let alpha = source.alpha * coverage;
                    if s.channels == 1 {
                        if alpha > dest.alpha {
                            *dest = PixelF32 {
                                alpha,
                                red: source.red * coverage,
                                green: source.green * coverage,
                                blue: source.blue * coverage,
                            };
                        }
                    } else {
                        dest.alpha = dest.alpha.max(alpha);
                        dest.red = dest.red.max(source.red * coverage);
                        dest.green = dest.green.max(source.green * coverage);
                        dest.blue = dest.blue.max(source.blue * coverage);
                    }
                }
            }
        }
    }
    output
}

#[derive(Clone)]
struct Image {
    width: usize,
    height: usize,
    pixels: Vec<PixelF32>,
}
fn clear() -> PixelF32 {
    PixelF32 {
        alpha: 0.0,
        red: 0.0,
        green: 0.0,
        blue: 0.0,
    }
}
fn read_image(layer: &Layer) -> Image {
    let (width, height) = (layer.width(), layer.height());
    let mut pixels = Vec::with_capacity(width * height);
    for y in 0..height {
        for x in 0..width {
            pixels.push(match layer.world_type() {
                ae::aegp::WorldType::U8 => layer.as_pixel8(x, y).to_pixel32(),
                ae::aegp::WorldType::U15 => layer.as_pixel16(x, y).to_pixel32(),
                _ => *layer.as_pixel32(x, y),
            });
        }
    }
    Image {
        width,
        height,
        pixels,
    }
}
struct Settings {
    operation: i32,
    channels: i32,
    radius: f32,
    shape: i32,
    map_channel: i32,
    invert: bool,
    sx: f32,
    sy: f32,
}
fn map_value(
    map: Option<&Image>,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    channel: i32,
    invert: bool,
) -> f32 {
    let Some(map) = map.filter(|m| m.width > 0 && m.height > 0) else {
        return 1.0;
    };
    let mx = (x * map.width / width.max(1)).min(map.width - 1);
    let my = (y * map.height / height.max(1)).min(map.height - 1);
    let p = map.pixels[my * map.width + mx];
    let value = match channel {
        2 => p.red,
        3 => p.green,
        4 => p.blue,
        5 => p.alpha,
        _ => 0.2126 * p.red + 0.7152 * p.green + 0.0722 * p.blue,
    };
    let value = if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if invert { 1.0 - value } else { value }
}
fn extreme(src: &Image, x: usize, y: usize, radius: f32, s: &Settings) -> PixelF32 {
    let center = src.pixels[y * src.width + x];
    if radius <= 0.0 {
        return center;
    }
    let mut result = center;
    let (rx, ry) = ((radius * s.sx).ceil() as i32, (radius * s.sy).ceil() as i32);
    let maximum = s.operation == 1;
    let choose = |a: f32, b: f32| if maximum { a.max(b) } else { a.min(b) };
    for dy in -ry..=ry {
        for dx in -rx..=rx {
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            if nx < 0 || ny < 0 || nx >= src.width as i32 || ny >= src.height as i32 {
                continue;
            }
            let (ux, uy) = (dx as f32 / s.sx, dy as f32 / s.sy);
            let inside = match s.shape {
                2 => ux.abs() <= radius && uy.abs() <= radius,
                3 => dy == 0 && ux.abs() <= radius,
                4 => dx == 0 && uy.abs() <= radius,
                _ => ux * ux + uy * uy <= radius * radius,
            };
            if !inside {
                continue;
            }
            let q = src.pixels[ny as usize * src.width + nx as usize];
            if s.channels == 1 {
                if (maximum && q.alpha > result.alpha) || (!maximum && q.alpha < result.alpha) {
                    result = q;
                }
            } else {
                result.red = choose(result.red, q.red);
                result.green = choose(result.green, q.green);
                result.blue = choose(result.blue, q.blue);
                if s.channels == 3 {
                    result.alpha = choose(result.alpha, q.alpha);
                }
            }
        }
    }
    if s.channels == 1 && !maximum {
        let factor = if center.alpha > 0.0 {
            result.alpha / center.alpha
        } else {
            0.0
        };
        result.red = center.red * factor;
        result.green = center.green * factor;
        result.blue = center.blue * factor;
    }
    if s.channels == 2 {
        result.red = result.red.min(center.alpha);
        result.green = result.green.min(center.alpha);
        result.blue = result.blue.min(center.alpha);
        result.alpha = center.alpha;
    }
    result
}
fn filter_at(src: &Image, map: Option<&Image>, x: usize, y: usize, s: &Settings) -> PixelF32 {
    if x >= src.width || y >= src.height {
        return clear();
    }
    let radius =
        s.radius.max(0.0) * map_value(map, x, y, src.width, src.height, s.map_channel, s.invert);
    let low = radius.floor();
    let t = radius - low;
    let a = extreme(src, x, y, low, s);
    if t <= 0.00001 {
        return a;
    }
    let b = extreme(src, x, y, low + 1.0, s);
    let mix = |a: f32, b: f32| a + (b - a) * t;
    PixelF32 {
        alpha: mix(a.alpha, b.alpha),
        red: mix(a.red, b.red),
        green: mix(a.green, b.green),
        blue: mix(a.blue, b.blue),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn settings() -> Settings {
        Settings {
            operation: 1,
            channels: 1,
            radius: 1.0,
            shape: 1,
            map_channel: 5,
            invert: false,
            sx: 1.0,
            sy: 1.0,
        }
    }
    fn input() -> Image {
        let mut p = vec![clear(); 25];
        p[12] = PixelF32 {
            alpha: 1.0,
            red: 1.0,
            green: 0.0,
            blue: 0.0,
        };
        Image {
            width: 5,
            height: 5,
            pixels: p,
        }
    }
    #[test]
    fn max_alpha_expands_and_keeps_color() {
        let p = filter_at(&input(), None, 3, 2, &settings());
        assert_eq!((p.alpha, p.red), (1.0, 1.0));
        assert_eq!(filter_at(&input(), None, 3, 3, &settings()).alpha, 0.0);
    }
    #[test]
    fn min_alpha_erodes() {
        let mut s = settings();
        s.operation = 2;
        assert_eq!(filter_at(&input(), None, 2, 2, &s).alpha, 0.0);
    }
    #[test]
    fn black_map_blocks_and_white_map_applies() {
        let src = input();
        let mut m = Image {
            width: 5,
            height: 5,
            pixels: vec![clear(); 25],
        };
        assert_eq!(filter_at(&src, Some(&m), 3, 2, &settings()).alpha, 0.0);
        m.pixels[13].alpha = 1.0;
        assert_eq!(filter_at(&src, Some(&m), 3, 2, &settings()).alpha, 1.0);
    }
    #[test]
    fn fractional_map_interpolates_radius() {
        let src = input();
        let mut m = Image {
            width: 5,
            height: 5,
            pixels: vec![clear(); 25],
        };
        m.pixels[13].alpha = 0.5;
        assert_eq!(filter_at(&src, Some(&m), 3, 2, &settings()).alpha, 0.5);
    }
    #[test]
    fn inverted_map_and_no_map() {
        let src = input();
        let m = Image {
            width: 5,
            height: 5,
            pixels: vec![clear(); 25],
        };
        let mut s = settings();
        s.invert = true;
        assert_eq!(filter_at(&src, Some(&m), 3, 2, &s).alpha, 1.0);
        assert_eq!(filter_at(&src, None, 3, 2, &s).alpha, 1.0);
    }
    #[test]
    fn mapped_maximum_expands_from_white_source_into_black_background() {
        let src = input();
        let mut map = Image {
            width: 5,
            height: 5,
            pixels: vec![clear(); 25],
        };
        map.pixels[12].alpha = 1.0;
        let out = mapped_maximum(&src, Some(&map), &settings());
        assert_eq!(out.pixels[13].alpha, 1.0);
        assert_eq!(out.pixels[14].alpha, 0.0);
    }
    #[test]
    fn mapped_maximum_respects_different_strengths_on_separate_letters() {
        let mut src = Image {
            width: 9,
            height: 3,
            pixels: vec![clear(); 27],
        };
        src.pixels[10] = PixelF32 {
            alpha: 1.0,
            red: 1.0,
            green: 0.0,
            blue: 0.0,
        };
        src.pixels[16] = src.pixels[10];
        let mut map = Image {
            width: 9,
            height: 3,
            pixels: vec![clear(); 27],
        };
        map.pixels[10].alpha = 1.0;
        map.pixels[16].alpha = 0.0;
        let out = mapped_maximum(&src, Some(&map), &settings());
        assert_eq!(out.pixels[11].alpha, 1.0);
        assert_eq!(out.pixels[15].alpha, 0.0);
    }

    #[test]
    fn optimization_matches_original_for_all_shapes_and_map_strengths() {
        let mut src = Image {
            width: 30,
            height: 22,
            pixels: vec![clear(); 660],
        };
        let mut map = Image {
            width: 30,
            height: 22,
            pixels: vec![clear(); 660],
        };
        for y in 1..21 {
            for x in 1..29 {
                let idx = y * 30 + x;
                src.pixels[idx] = if (x + y) % 11 == 0 {
                    PixelF32 {
                        alpha: 0.5,
                        red: 0.2,
                        green: 0.1,
                        blue: 0.0,
                    }
                } else {
                    PixelF32 {
                        alpha: 1.0,
                        red: 0.0,
                        green: 0.0,
                        blue: 0.0,
                    }
                };
                map.pixels[idx].alpha = ((x * 7 + y * 3) % 5) as f32 / 4.0;
            }
        }
        for shape in 1..=4 {
            for channels in [1, 3] {
                for scale in [1.0, 0.5] {
                    let mut s = settings();
                    s.radius = 4.3;
                    s.shape = shape;
                    s.channels = channels;
                    s.sx = scale;
                    s.sy = scale;
                    let reference = mapped_maximum_impl(&src, Some(&map), &s, false);
                    let actual = mapped_maximum(&src, Some(&map), &s);
                    for (a, b) in reference.pixels.iter().zip(&actual.pixels) {
                        assert_eq!(
                            (a.alpha, a.red, a.green, a.blue),
                            (b.alpha, b.red, b.green, b.blue)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn opaque_interiors_match_original_with_transparent_and_colored_edges() {
        let (width, height) = (60, 50);
        let mut src = Image {
            width,
            height,
            pixels: vec![clear(); width * height],
        };
        let mut map = Image {
            width,
            height,
            pixels: vec![clear(); width * height],
        };
        for y in 3..47 {
            for x in 3..57 {
                let idx = y * width + x;
                src.pixels[idx] = PixelF32 {
                    alpha: 1.0,
                    red: 0.0,
                    green: 0.0,
                    blue: 0.0,
                };
                if x > 45 {
                    src.pixels[idx].red = 0.6;
                }
                map.pixels[idx].alpha = ((x + y) % 5) as f32 / 4.0;
            }
        }
        for shape in 1..=4 {
            for channels in [1, 3] {
                let mut s = settings();
                s.radius = 4.5;
                s.shape = shape;
                s.channels = channels;
                let expected = mapped_maximum_impl(&src, Some(&map), &s, false);
                let actual = mapped_maximum(&src, Some(&map), &s);
                for (a, b) in expected.pixels.iter().zip(&actual.pixels) {
                    assert_eq!(
                        (a.alpha, a.red, a.green, a.blue),
                        (b.alpha, b.red, b.green, b.blue)
                    );
                }
            }
        }
    }

    #[test]
    #[ignore = "performance measurement"]
    fn benchmark_black_artwork() {
        use std::time::Instant;
        let (width, height) = (640, 360);
        let mut src = Image {
            width,
            height,
            pixels: vec![clear(); width * height],
        };
        let mut map = Image {
            width,
            height,
            pixels: vec![clear(); width * height],
        };
        for y in 30..330 {
            for x in 30..610 {
                if (x / 90) % 2 == 0 || (y / 100) % 2 == 0 {
                    src.pixels[y * width + x] = PixelF32 {
                        alpha: 1.0,
                        red: 0.0,
                        green: 0.0,
                        blue: 0.0,
                    };
                }
                map.pixels[y * width + x].alpha = if x < 320 { 1.0 } else { 0.5 };
            }
        }
        let mut s = settings();
        s.channels = 3;
        s.radius = 15.0;
        let start = Instant::now();
        let a = mapped_maximum_impl(&src, Some(&map), &s, false);
        let before = start.elapsed();
        let start = Instant::now();
        let b = mapped_maximum(&src, Some(&map), &s);
        let after = start.elapsed();
        assert!(
            a.pixels
                .iter()
                .zip(&b.pixels)
                .all(|(a, b)| a.alpha == b.alpha
                    && a.red == b.red
                    && a.green == b.green
                    && a.blue == b.blue)
        );
        eprintln!(
            "before={before:?} after={after:?} speedup={:.2}x",
            before.as_secs_f64() / after.as_secs_f64()
        );
    }
}

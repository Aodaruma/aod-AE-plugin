// These warnings originate in the upstream entry-point macro.
#![allow(clippy::drop_non_drop, clippy::question_mark)]

use ae::pf::*;
use after_effects as ae;
use utils::ToPixel;
use utils::image::{TRANSPARENT, lerp_pixel, read_pixel};

mod geometry;
use geometry::{Axis, Frame, Mask};

const PLUGIN_DESCRIPTION: &str = "Clips an image with a rotatable rectangle, strip or half-plane using independent horizontal and vertical controls.";

#[derive(Eq, PartialEq, Hash, Clone, Copy, Debug)]
enum Params {
    Center,
    Angle,
    Horizontal,
    EnableWidth,
    WidthUnits,
    SeparateWidth,
    Width,
    HalfWidth,
    Left,
    Right,
    EndHorizontal,
    Vertical,
    EnableHeight,
    HeightUnits,
    SeparateHeight,
    Height,
    HalfHeight,
    Top,
    Bottom,
    EndVertical,
    Feather,
    Recenter,
    AntiAlias,
}

struct AxisParams {
    group: (Params, Params, &'static str),
    enable: Params,
    units: Params,
    separate: Params,
    half: Params,
    size: (Params, &'static str),
    edges: [(Params, &'static str); 2],
}

const HORIZONTAL: AxisParams = AxisParams {
    group: (Params::Horizontal, Params::EndHorizontal, "Horizontal"),
    enable: Params::EnableWidth,
    units: Params::WidthUnits,
    separate: Params::SeparateWidth,
    half: Params::HalfWidth,
    size: (Params::Width, "Width"),
    edges: [(Params::Left, "Left"), (Params::Right, "Right")],
};
const VERTICAL: AxisParams = AxisParams {
    group: (Params::Vertical, Params::EndVertical, "Vertical"),
    enable: Params::EnableHeight,
    units: Params::HeightUnits,
    separate: Params::SeparateHeight,
    half: Params::HalfHeight,
    size: (Params::Height, "Height"),
    edges: [(Params::Top, "Top"), (Params::Bottom, "Bottom")],
};

#[derive(Default)]
struct Plugin {
    aegp_id: Option<ae::aegp::PluginId>,
}
ae::define_effect!(Plugin, (), Params);

fn slider(
    params: &mut Parameters<Params>,
    id: Params,
    label: &str,
    signed: bool,
) -> Result<(), Error> {
    params.add(
        id,
        label,
        FloatSliderDef::setup(|d| {
            d.set_valid_min(if signed { -30000.0 } else { 0.0 });
            d.set_valid_max(30000.0);
            d.set_slider_min(if signed { -100.0 } else { 0.0 });
            d.set_slider_max(100.0);
            d.set_default(if signed { 100.0 } else { 0.0 });
            d.set_precision(2);
        }),
    )
}

fn checked(params: &Parameters<Params>, id: Params) -> Result<bool, Error> {
    Ok(params.get(id)?.as_checkbox()?.value())
}

impl AxisParams {
    fn setup(&self, params: &mut Parameters<Params>) -> Result<(), Error> {
        let (start, end, name) = self.group;
        let (size, dimension) = self.size;
        params.add_group(start, end, name, false, |p| {
            p.add_with_flags(
                self.enable,
                &format!("Enable {dimension}"),
                CheckBoxDef::setup(|d| {
                    d.set_default(true);
                }),
                ParamFlag::SUPERVISE,
                ParamUIFlags::empty(),
            )?;
            p.add_with_flags(
                self.units,
                &format!("{dimension} Units"),
                PopupDef::setup(|d| {
                    d.set_options(&["Pixels", "Percent"]);
                    d.set_default(2);
                }),
                ParamFlag::SUPERVISE,
                ParamUIFlags::empty(),
            )?;
            p.add_with_flags(
                self.separate,
                &format!("Separate {dimension}"),
                CheckBoxDef::setup(|d| {
                    d.set_default(false);
                }),
                ParamFlag::SUPERVISE,
                ParamUIFlags::empty(),
            )?;
            slider(p, size, &format!("{dimension} (%)"), true)?;
            p.add(
                self.half,
                &format!("Half at Zero ({dimension})"),
                CheckBoxDef::setup(|d| {
                    d.set_default(false);
                }),
            )?;
            for (id, label) in self.edges {
                slider(p, id, &format!("{label} (%)"), false)?;
            }
            Ok(())
        })
    }

    fn read(&self, p: &Parameters<Params>, length: f64) -> Result<Axis, Error> {
        if !checked(p, self.enable)? {
            return Ok(Axis::Off);
        }
        let unit = if p.get(self.units)?.as_popup()?.value() == 1 {
            1.0
        } else {
            length / 100.0
        };
        let amount =
            |id| -> Result<f64, Error> { Ok(p.get(id)?.as_float_slider()?.value() * unit) };
        if checked(p, self.separate)? {
            Ok(Axis::edges(
                length,
                amount(self.edges[0].0)?,
                amount(self.edges[1].0)?,
            ))
        } else {
            Ok(Axis::size(amount(self.size.0)?, checked(p, self.half)?))
        }
    }
}

impl Plugin {
    fn update_axis(
        &self,
        input: InData,
        p: &mut Parameters<Params>,
        axis: &AxisParams,
    ) -> Result<(), Error> {
        let active = checked(p, axis.enable)?;
        let separate = checked(p, axis.separate)?;
        let unit = if p.get(axis.units)?.as_popup()?.value() == 1 {
            "px"
        } else {
            "%"
        };
        for (id, visible) in [
            (axis.units, active),
            (axis.separate, active),
            (axis.size.0, active && !separate),
            (axis.half, active && !separate),
            (axis.edges[0].0, active && separate),
            (axis.edges[1].0, active && separate),
        ] {
            if input.is_premiere() {
                if p.get(id)?.ui_flags().contains(ParamUIFlags::INVISIBLE) == visible {
                    let mut param = p.get_mut(id)?;
                    param.set_ui_flag(ParamUIFlags::INVISIBLE, !visible);
                    param.update_param_ui()?;
                }
            } else {
                let plugin_id = self.aegp_id.ok_or(Error::BadCallbackParameter)?;
                let index = p.index(id).ok_or(Error::InvalidIndex)?;
                let effect = input.effect().aegp_effect(plugin_id)?;
                let stream = effect.new_stream_by_index(plugin_id, index as i32)?;
                stream.set_dynamic_stream_flag(
                    ae::aegp::DynamicStreamFlags::Hidden,
                    false,
                    !visible,
                )?;
            }
        }
        // AE can return the setup name in PF parameter copies even after a rename.
        if active {
            for (id, label) in [axis.size, axis.edges[0], axis.edges[1]] {
                if separate != (id == axis.size.0) {
                    let mut param = p.get_mut(id)?;
                    param.set_name(&format!("{label} ({unit})"))?;
                    param.update_param_ui()?;
                }
            }
        }
        Ok(())
    }
}

impl AdobePluginGlobal for Plugin {
    fn params_setup(&self, p: &mut Parameters<Params>, _: InData, _: OutData) -> Result<(), Error> {
        p.add(
            Params::Center,
            "Center",
            PointDef::setup(|d| {
                d.set_default((50.0, 50.0));
            }),
        )?;
        p.add(
            Params::Angle,
            "Angle",
            AngleDef::setup(|d| {
                d.set_default(0.0);
            }),
        )?;
        HORIZONTAL.setup(p)?;
        VERTICAL.setup(p)?;
        slider(p, Params::Feather, "Feather (px)", false)?;
        p.add(
            Params::Recenter,
            "Recenter",
            CheckBoxDef::setup(|d| {
                d.set_default(false);
            }),
        )?;
        p.add(
            Params::AntiAlias,
            "Anti-alias",
            CheckBoxDef::setup(|d| {
                d.set_default(true);
            }),
        )?;
        Ok(())
    }

    fn handle_command(
        &mut self,
        cmd: ae::Command,
        input: InData,
        mut out: OutData,
        params: &mut Parameters<Params>,
    ) -> Result<(), Error> {
        match cmd {
            ae::Command::About => out.set_return_msg(&format!(
                "AOD_ImageClip {}\r\r{PLUGIN_DESCRIPTION}\rCopyright (c) {} Aodaruma",
                env!("CARGO_PKG_VERSION"),
                env!("BUILD_YEAR"),
            )),
            ae::Command::GlobalSetup => {
                out.set_out_flag(OutFlags::SendUpdateParamsUi, true);
                out.set_out_flag2(OutFlags2::ParamGroupStartCollapsedFlag, true);
                out.set_out_flag2(OutFlags2::SupportsSmartRender, true);
                if !input.is_premiere() {
                    self.aegp_id = Some(
                        ae::aegp::suites::Utility::new()?.register_with_aegp("AOD_ImageClip")?,
                    );
                }
            }
            ae::Command::UserChangedParam { .. } => out.set_out_flag(OutFlags::RefreshUi, true),
            ae::Command::UpdateParamsUi => {
                let mut p = params.cloned();
                self.update_axis(input, &mut p, &HORIZONTAL)?;
                self.update_axis(input, &mut p, &VERTICAL)?;
            }
            ae::Command::Render {
                in_layer,
                out_layer,
            } => {
                let origin = input.pre_effect_source_origin();
                let origin = ae::Point {
                    h: -origin.h,
                    v: -origin.v,
                };
                render(
                    Some(in_layer),
                    out_layer,
                    read_mask(params, input)?,
                    Some(origin),
                )?;
            }
            ae::Command::SmartPreRender { mut extra } => {
                let mask = read_mask(params, input)?;
                let mut request = extra.output_request();
                let target: ae::Rect = request.rect.into();
                // Include the second bilinear tap only for fractional translations.
                request.rect = translate(target, mask.shift).into();
                let result = extra.callbacks().checkout_layer(
                    0,
                    0,
                    &request,
                    input.current_time(),
                    input.time_step(),
                    input.time_scale(),
                )?;
                let back = mask.shift.map(|v| -v);
                let mut bounds = translate(result.result_rect.into(), back);
                bounds.left = bounds.left.max(target.left);
                bounds.top = bounds.top.max(target.top);
                bounds.right = bounds.right.min(target.right);
                bounds.bottom = bounds.bottom.min(target.bottom);
                if bounds.left < bounds.right && bounds.top < bounds.bottom {
                    extra.set_result_rect(bounds);
                }
                extra.set_max_result_rect(translate(result.max_result_rect.into(), back));
                extra.set_pre_render_data(mask);
            }
            ae::Command::SmartRender { extra } => {
                let mask = *extra
                    .pre_render_data::<Mask>()
                    .ok_or(Error::BadCallbackParameter)?;
                let cb = extra.callbacks();
                let source = cb.checkout_layer_pixels(0)?;
                let result = cb.checkout_output().and_then(|output| {
                    if let Some(output) = output {
                        render(source, output, mask, None)?;
                    }
                    Ok(())
                });
                let checkin = cb.checkin_layer_pixels(0);
                result?;
                checkin?;
            }
            _ => {}
        }
        Ok(())
    }
}

fn translate(rect: ae::Rect, [x, y]: [f64; 2]) -> ae::Rect {
    if rect.right <= rect.left || rect.bottom <= rect.top {
        return rect;
    }
    ae::Rect {
        left: rect.left.saturating_add(x.floor() as i32),
        top: rect.top.saturating_add(y.floor() as i32),
        right: rect.right.saturating_add(x.ceil() as i32),
        bottom: rect.bottom.saturating_add(y.ceil() as i32),
    }
}

fn read_mask(p: &Parameters<Params>, input: InData) -> Result<Mask, Error> {
    let ratio = |v: ae::RationalScale| {
        if v.num > 0 && v.den > 0 {
            f64::from(v.num) / f64::from(v.den)
        } else {
            1.0
        }
    };
    let frame = Frame {
        size: [f64::from(input.width()), f64::from(input.height())],
        scale: [ratio(input.downsample_x()), ratio(input.downsample_y())],
        pixel_aspect: ratio(input.pixel_aspect_ratio()),
    };
    let (x, y) = p.get(Params::Center)?.as_point()?.value();
    Ok(Mask::new(
        frame,
        [
            HORIZONTAL.read(p, frame.size[0])?,
            VERTICAL.read(p, frame.size[1])?,
        ],
        [f64::from(x), f64::from(y)],
        p.get(Params::Angle)?.as_angle()?.float_value()?,
        p.get(Params::Feather)?.as_float_slider()?.value(),
        checked(p, Params::AntiAlias)?,
        checked(p, Params::Recenter)?,
    ))
}

fn render(
    source: Option<Layer>,
    mut output: Layer,
    mask: Mask,
    legacy: Option<ae::Point>,
) -> Result<(), Error> {
    let dst = legacy.unwrap_or_else(|| output.origin());
    let src = legacy
        .or_else(|| source.as_ref().map(|l| l.origin()))
        .unwrap_or(dst);
    let [dx, dy] = mask.shift;
    let (tx, ty) = ((dx - dx.floor()) as f32, (dy - dy.floor()) as f32);
    let fetch = |x: i32, y: i32| {
        if let Some(layer) = &source {
            read_pixel(layer, x as usize, y as usize)
        } else {
            TRANSPARENT
        }
    };
    let kind = output.world_type();
    output.iterate(0, output.height() as i32, None, |x, y, mut dest| {
        let (x, y) = (x + dst.h, y + dst.v);
        let alpha = mask.coverage([f64::from(x) + 0.5 + dx, f64::from(y) + 0.5 + dy]);
        let mut pixel = TRANSPARENT;
        if alpha > 0.0 {
            let ix = x - src.h + dx.floor() as i32;
            let iy = y - src.v + dy.floor() as i32;
            let row = |j| {
                let first = fetch(ix, j);
                if tx == 0.0 {
                    first
                } else {
                    lerp_pixel(first, fetch(ix + 1, j), tx)
                }
            };
            pixel = row(iy);
            if ty != 0.0 {
                pixel = lerp_pixel(pixel, row(iy + 1), ty);
            }
            pixel.alpha *= alpha;
            pixel.red *= alpha;
            pixel.green *= alpha;
            pixel.blue *= alpha;
        }
        match kind {
            ae::aegp::WorldType::U8 => dest.set_from_u8(pixel.to_pixel8()),
            ae::aegp::WorldType::U15 => dest.set_from_u16(pixel.to_pixel16()),
            ae::aegp::WorldType::F32 | ae::aegp::WorldType::None => dest.set_from_f32(pixel),
        }
        Ok(())
    })
}

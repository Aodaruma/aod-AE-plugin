// All mask dimensions are measured in full-resolution layer pixels.
#[derive(Clone, Copy, Debug)]
pub enum Axis {
    Off,
    Half,
    Band { start: f64, end: f64, outside: bool },
}

impl Axis {
    pub fn size(value: f64, half_at_zero: bool) -> Self {
        if value == 0.0 && half_at_zero {
            Self::Half
        } else {
            let radius = value.abs() * 0.5;
            Self::Band {
                start: -radius,
                end: radius,
                outside: value < 0.0,
            }
        }
    }

    pub fn edges(length: f64, first: f64, last: f64) -> Self {
        Self::Band {
            start: first - length * 0.5,
            end: length * 0.5 - last,
            outside: false,
        }
    }

    fn coverage(self, pos: f64, softness: f64) -> f64 {
        // Subtract two ramps so even a subpixel strip fades to zero as it closes.
        let step = |distance: f64| {
            if softness > 0.0 {
                (0.5 + distance / softness).clamp(0.0, 1.0)
            } else {
                f64::from(distance >= 0.0)
            }
        };
        match self {
            Self::Off => 1.0,
            Self::Half => 1.0 - step(pos),
            Self::Band {
                start,
                end,
                outside,
            } => {
                let inside = (step(pos - start) - step(pos - end)).max(0.0);
                if outside { 1.0 - inside } else { inside }
            }
        }
    }

    fn shift(self, layer_center: f64) -> f64 {
        match self {
            Self::Band {
                start,
                end,
                outside: false,
            } if start < end => (start + end) * 0.5 - layer_center,
            _ => 0.0,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Frame {
    pub size: [f64; 2],
    pub scale: [f64; 2],
    pub pixel_aspect: f64,
}

#[derive(Clone, Copy)]
pub struct Mask {
    axes: [Axis; 2],
    center: [f64; 2],
    rows: [[f64; 2]; 2],
    softness: [f64; 2],
    // Destination -> source translation in preview pixels.
    pub shift: [f64; 2],
}

impl Mask {
    pub fn new(
        frame: Frame,
        axes: [Axis; 2],
        center: [f64; 2],
        angle: f64,
        feather: f64,
        aa: bool,
        recenter: bool,
    ) -> Self {
        let [sx, sy] = frame.scale;
        let par = frame.pixel_aspect;
        let (s, c) = angle.rem_euclid(360.0).to_radians().sin_cos();
        let rows = [[c / sx, s / (par * sy)], [-s * par / sx, c / sy]];
        let softness = rows.map(|[x, y]| if aa { feather.max(x.hypot(y)) } else { feather });
        let mut mask = Self {
            axes,
            center,
            rows,
            softness,
            shift: [0.0; 2],
        };
        if recenter {
            let midpoint = mask.local([frame.size[0] * sx * 0.5, frame.size[1] * sy * 0.5]);
            let u = axes[0].shift(midpoint[0]);
            let v = axes[1].shift(midpoint[1]);
            mask.shift = [(c * u - s * v / par) * sx, (s * u * par + c * v) * sy];
        }
        mask
    }

    fn local(&self, point: [f64; 2]) -> [f64; 2] {
        let dx = point[0] - self.center[0];
        let dy = point[1] - self.center[1];
        self.rows.map(|[x, y]| dx * x + dy * y)
    }

    pub fn coverage(&self, source: [f64; 2]) -> f32 {
        let [u, v] = self.local(source);
        (self.axes[0].coverage(u, self.softness[0]) * self.axes[1].coverage(v, self.softness[1]))
            as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_a_strip_is_continuous_unless_half_is_requested() {
        for softness in [0.0, 1.0, 12.0] {
            assert_eq!(Axis::size(0.0, false).coverage(0.0, softness), 0.0);
            assert_eq!(Axis::size(0.0, true).coverage(-10.0, softness), 1.0);
            assert_eq!(Axis::size(0.0, true).coverage(10.0, softness), 0.0);
            assert_eq!(Axis::edges(80.0, 60.0, 30.0).coverage(15.0, softness), 0.0);
        }
        assert!((Axis::size(0.01, true).coverage(0.0, 1.0) - 0.01).abs() < 1e-8);
        for x in [0.0, 3.0, 5.0, 6.0, 12.0] {
            let pos = Axis::size(10.0, false).coverage(x, 6.0);
            let neg = Axis::size(-10.0, false).coverage(x, 6.0);
            assert_eq!(pos + neg, 1.0);
        }
    }

    #[test]
    fn rotated_crop_uses_full_resolution_pixels_and_pixel_aspect() {
        let frame = Frame {
            size: [80.0, 40.0],
            scale: [0.5, 0.5],
            pixel_aspect: 2.0,
        };
        let mask = Mask::new(
            frame,
            [Axis::edges(80.0, 40.0, 30.0), Axis::Off],
            [20.0, 10.0],
            90.0,
            0.0,
            true,
            true,
        );
        assert!((mask.shift[1] - 5.0).abs() < 1e-6);
        assert_eq!(mask.coverage([5.0, 15.0]), 1.0);
        assert_eq!(mask.coverage([5.0, 21.0]), 0.0);
    }
}

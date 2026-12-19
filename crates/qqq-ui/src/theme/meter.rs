//! The same color ramp drives page meters, dock strips and dock arcs.
use super::{Theme, lerp, options::Rgb};
use eframe::egui::{Color32, Pos2, Rect, Shape, Stroke, Vec2, epaint::PathStroke, pos2, vec2};
use serde::Deserialize;

const TICKS: [f32; 4] = [0.25, 0.5, 0.75, 0.9];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Signal {
    load: [u8; 6],
    fps: [u8; 6],
    colors: [Rgb; 5],
}

impl Signal {
    pub(super) fn validate(&self) -> Result<(), String> {
        if self.load[5] > 100 || !self.load.windows(2).all(|p| p[0] < p[1]) {
            return Err("signal.load: expected six increasing percentages in 0..100".into());
        }
        if !self.fps.windows(2).all(|p| p[0] > p[1]) {
            return Err("signal.fps: expected six decreasing frame rates".into());
        }
        Ok(())
    }

    fn paint(&self, base: Color32, value: f64, stops: &[u8; 6]) -> MeterPaint {
        // Each interval contributes 0..1. Descending FPS stops reverse the slope.
        let level = stops
            .windows(2)
            .map(|pair| {
                let a = f64::from(pair[0]);
                let b = f64::from(pair[1]);
                ((value - a) / (b - a)).clamp(0.0, 1.0) as f32
            })
            .sum();
        MeterPaint::Signal(Gradient {
            base,
            level,
            colors: self.colors,
        })
    }
}

impl Theme {
    pub fn load_meter(&self, percent: f64, base: Color32) -> MeterPaint {
        match &self.signal {
            Some(s) => s.paint(base, percent, &s.load),
            None => MeterPaint::Flat(self.level_color(percent, base)),
        }
    }

    pub fn fps_meter(&self, fps: f64, base: Color32) -> MeterPaint {
        match &self.signal {
            Some(s) => s.paint(base, fps, &s.fps),
            None => MeterPaint::Flat(self.fps_color(fps, base)),
        }
    }

    /// Available capacity has no high-load warning.
    pub fn capacity_meter(&self, base: Color32) -> MeterPaint {
        self.load_meter(0.0, base)
    }
}

#[derive(Clone, Copy)]
pub enum MeterPaint {
    Flat(Color32),
    Signal(Gradient),
}

#[derive(Clone, Copy)]
pub struct Gradient {
    base: Color32,
    level: f32,
    colors: [Rgb; 5],
}

impl Gradient {
    /// The tail always identifies the metric. The tip shows the exact current level.
    fn at(self, t: f32) -> Color32 {
        let t = t.clamp(0.0, 1.0);
        let base = lerp(self.base, Color32::WHITE, 0.30 * (1.0 - t));
        let heat = self.level * ((t - 0.42) / 0.58).clamp(0.0, 1.0);
        let index = (heat as usize).min(self.colors.len() - 1);
        let to = self.colors[index].0;
        if index == 0 {
            // Stagger the channel transitions so blue passes through lilac
            // instead of neutral gray on the way to amber.
            let early = 1.0 - (1.0 - heat).powi(3);
            return Color32::from_rgb(
                lerp(base, to, early).r(),
                lerp(base, to, heat).g(),
                lerp(base, to, heat.powi(3)).b(),
            );
        }
        lerp(self.colors[index - 1].0, to, heat - index as f32)
    }

    /// Four-point glint with a white keyline so it stays distinct on a pale track.
    fn glint(self, shapes: &mut Vec<Shape>, at: Pos2, radius: f32) {
        let color = self.at(1.0);
        shapes.push(Shape::circle_filled(at, radius + 1.0, Color32::WHITE));
        shapes.push(Shape::circle_filled(at, radius, color));
        let arm = radius * 0.84;
        for long in [Vec2::X, Vec2::Y] {
            let short = long.rot90() * arm * 0.32;
            shapes.push(Shape::convex_polygon(
                vec![at - long * arm, at + short, at + long * arm, at - short],
                Color32::WHITE,
                Stroke::NONE,
            ));
        }
    }

    fn strip(self, shapes: &mut Vec<Shape>, mut rect: Rect, share: f32, track: Color32) {
        let h = rect.height();
        let y = rect.center().y;
        // The wide cards have space for the three ascending signal bars from the sidebar.
        if h >= 7.0 && rect.width() >= 100.0 {
            for i in 0..3 {
                let size = vec2(2.4, 4.0 + 3.5 * i as f32);
                let origin = pos2(rect.left() + 4.0 * i as f32, y + 5.5 - size.y);
                shapes.push(Shape::rect_filled(
                    Rect::from_min_size(origin, size),
                    1.0,
                    self.base,
                ));
            }
            rect.min.x += 17.0;
        }
        let r = h * 0.5;
        let rail = rect.shrink2(vec2(r, 0.0));
        let start = rail.left_center();
        let length = rail.width() * share.clamp(0.0, 1.0);
        shapes.push(Shape::rect_filled(rect, r, lerp(track, self.base, 0.055)));
        if length > 0.0 {
            let points = (0..=24)
                .map(|i| start + vec2(length * i as f32 / 24.0, 0.0))
                .collect();
            shapes.push(Shape::circle_filled(start, r, self.at(0.0)));
            shapes.push(Shape::line(
                points,
                PathStroke::new_uv(h, move |_, p| self.at((p.x - start.x) / length)),
            ));
        }
        for tick in TICKS {
            let x = start.x + rail.width() * tick;
            let d = vec2(h * 0.18, -h * 0.5);
            let center = pos2(x, y);
            shapes.push(Shape::line_segment(
                [center - d, center + d],
                Stroke::new(1.2, Color32::WHITE),
            ));
        }
        if length > 0.0 {
            self.glint(shapes, start + vec2(length, 0.0), r + 1.6);
        }
    }
}

impl MeterPaint {
    pub fn tip(self) -> Color32 {
        match self {
            Self::Flat(color) => color,
            Self::Signal(gradient) => gradient.at(1.0),
        }
    }

    /// Rounded track shared by the page meters and the dock.
    pub fn strip(self, shapes: &mut Vec<Shape>, rect: Rect, share: f32, track: Color32) {
        let color = match self {
            Self::Signal(gradient) => return gradient.strip(shapes, rect, share, track),
            Self::Flat(color) => color,
        };
        let radius = rect.height() * 0.5;
        shapes.push(Shape::rect_filled(rect, radius, track));
        let width = rect.width() * share.clamp(0.0, 1.0);
        if width > 0.0 {
            let fill = Rect::from_min_size(rect.min, vec2(width, rect.height()));
            shapes.push(Shape::rect_filled(fill, radius.min(width * 0.5), color));
        }
    }

    pub fn arc(
        self,
        shapes: &mut Vec<Shape>,
        center: Pos2,
        radius: f32,
        width: f32,
        share: f32,
        track: Color32,
    ) {
        // Leave space for the marker at either end, clear of the bottom label.
        let (start, sweep, track) = match self {
            Self::Flat(_) => (135.0, 270.0, track),
            Self::Signal(g) => (150.0, 240.0, lerp(track, g.base, 0.07)),
        };
        let radius = radius - width * 0.5;
        let point = |t: f32| center + Vec2::angled((start + sweep * t).to_radians()) * radius;
        let path = |end: f32| {
            let count = (48.0 * end).ceil().max(1.0) as usize;
            (0..=count)
                .map(|i| point(end * i as f32 / count as f32))
                .collect()
        };
        shapes.push(Shape::line(path(1.0), Stroke::new(width, track)));
        if matches!(self, Self::Signal(_)) {
            shapes.push(Shape::circle_filled(point(1.0), width * 0.5, track));
            shapes.push(Shape::circle_filled(point(0.0), width * 0.5, track));
        }
        if share > 0.0 {
            let stroke = match self {
                Self::Flat(color) => PathStroke::new(width, color),
                Self::Signal(g) => {
                    shapes.push(Shape::circle_filled(point(0.0), width * 0.5, g.at(0.0)));
                    PathStroke::new_uv(width, move |_, p| {
                        // Put the angle wrap in the label gap, away from the first vertex.
                        let angle = ((p - center).angle().to_degrees() - 90.0).rem_euclid(360.0);
                        g.at((angle + 90.0 - start) / (sweep * share))
                    })
                }
            };
            shapes.push(Shape::line(path(share), stroke));
        }
        if let Self::Signal(g) = self {
            for tick in TICKS {
                let at = point(tick);
                let d = (at - center).normalized() * width * 0.5;
                shapes.push(Shape::line_segment(
                    [at - d, at + d],
                    Stroke::new(1.1, Color32::WHITE),
                ));
            }
            if share > 0.0 {
                g.glint(shapes, point(share), width * 0.5 + 1.4);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn rising_load_and_falling_fps_follow_the_same_continuous_ramp() {
        let packs = crate::ThemePacks::load(
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../themes"),
        );
        let skin = packs.resolve("elyms");
        let signal = skin.signal.as_ref().unwrap();
        let base = skin.primary.main;
        let load = |v| skin.load_meter(v, base).tip();
        let fps = |v| skin.fps_meter(v, base).tip();
        let mut previous = base;
        for (i, (&usage, &rate)) in signal.load.iter().zip(&signal.fps).enumerate() {
            let expected = if i == 0 { base } else { signal.colors[i - 1].0 };
            let (usage, rate) = (f64::from(usage), f64::from(rate));
            assert_eq!(load(usage), expected);
            assert_eq!(fps(rate), expected);
            for delta in [-0.0001, 0.0001] {
                assert_eq!(load(usage + delta), expected);
                assert_eq!(fps(rate + delta), expected);
            }
            if i > 0 {
                let mid = load((usage + f64::from(signal.load[i - 1])) / 2.0);
                assert_ne!(mid, previous);
                assert_ne!(mid, expected);
                assert_eq!(mid, fps((rate + f64::from(signal.fps[i - 1])) / 2.0));
            }
            previous = expected;
        }
        assert_eq!(load(120.0), previous);
        assert_eq!(fps(144.0), base);
        assert_eq!(
            skin.capacity_meter(skin.secondary.main).tip(),
            skin.secondary.main
        );
    }
}

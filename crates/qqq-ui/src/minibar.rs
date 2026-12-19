//! Compact status bar shown while the window is docked to a screen edge:
//! CPU, memory, GPU and graphics memory, and the frame rate of the foreground
//! application while frame monitoring is on. Themes select strips or dials.
//! Dragging the bar moves the window; double-clicking it or pressing the
//! expand button restores the full window.

use crate::{
    i18n, pixel,
    theme::{self, BarStyle, SideStyle},
};
use eframe::egui::{self, Color32, FontId, Pos2, Rect, Sense, Shape, Vec2, pos2, vec2};
use qqq_domain::SampleState;
use qqq_engine::{AppConfig, DockEdge, MonitorView};

/// Frame rate that lights a whole strip or ring.
const FULL_FPS: f64 = 120.0;

struct Gauge {
    icon: &'static str,
    label: &'static str,
    normal: Color32,
    value: Option<f64>,
    /// The value is a percentage rather than frames per second.
    percent: bool,
    /// Current rather than stale or unavailable.
    live: bool,
}

impl Gauge {
    fn share(&self) -> f32 {
        let full = if self.percent { 100.0 } else { FULL_FPS };
        (self.value.unwrap_or_default() / full).clamp(0.0, 1.0) as f32
    }

    /// Color of the lit segments: warm for a high load or a low frame rate.
    fn paint(&self, skin: &theme::Theme) -> theme::MeterPaint {
        match self.value {
            Some(value) if self.live && self.percent => skin.load_meter(value, self.normal),
            Some(fps) if self.live => skin.fps_meter(fps, self.normal),
            _ => theme::MeterPaint::Flat(skin.dock.label.map_or(skin.rail_muted, |c| c.0)),
        }
    }

    /// The value as the top bar prints it.
    fn text(&self) -> String {
        match self.value {
            Some(value) if self.percent => format!("{value:.0}%"),
            Some(fps) => format!("{fps:.0}"),
            None => "—".into(),
        }
    }
}

/// Latest value of a metric and whether it is current; stale values stay visible but dimmed.
fn reading(view: &MonitorView, device: &str, metric: &str) -> (Option<f64>, bool) {
    match view.reading(device, metric) {
        Some(r) => match r.effective_state(view.now) {
            SampleState::Ready => (r.value, true),
            SampleState::Stale => (r.value, false),
            _ => (None, false),
        },
        None => (None, false),
    }
}

fn cpu_gauge(skin: &theme::Theme, view: &MonitorView) -> Gauge {
    let (value, live) = reading(view, "cpu", "usage");
    Gauge {
        icon: "cpu",
        label: "CPU",
        normal: skin.dock.cpu.map_or(skin.primary.main, |c| c.0),
        value,
        percent: true,
        live,
    }
}

fn gauges(skin: &theme::Theme, view: &MonitorView, gpu: &str, frames: bool) -> Vec<Gauge> {
    let t = i18n::t();
    let gauge = |icon, label, normal, (value, live)| Gauge {
        icon,
        label,
        normal,
        value,
        percent: true,
        live,
    };
    let mut gauges = vec![
        cpu_gauge(skin, view),
        gauge(
            "memory",
            t.memory_short,
            skin.dock.memory.map_or(skin.accent.main, |c| c.0),
            reading(view, "memory", "usage"),
        ),
        gauge(
            "gpu",
            "GPU",
            skin.dock.gpu.map_or(skin.highlight.main, |c| c.0),
            reading(view, gpu, "usage"),
        ),
        gauge(
            "vram",
            t.gpu_memory_short,
            skin.dock.vram.map_or(skin.secondary.main, |c| c.0),
            reading(view, gpu, "memory_usage"),
        ),
    ];
    if frames {
        gauges.push(Gauge {
            percent: false,
            ..gauge(
                "frames",
                "FPS",
                skin.dock.fps.map_or(skin.fps.main, |c| c.0),
                reading(view, "frames", "fps"),
            )
        });
    }
    gauges
}

/// Paint the background and border in disjoint areas so each can be hidden independently.
fn backdrop(
    ui: &egui::Ui,
    skin: &theme::Theme,
    rect: Rect,
    background: Option<u8>,
    border: Option<u8>,
) {
    let ctx = ui.ctx();
    let rect = pixel::snap_rect(ctx, rect);
    let dock = &skin.dock;
    let opacity = |percent: u8| 1.0 - f32::from(percent) / 100.0;
    let fill = opacity(background.unwrap_or(dock.background_transparency));
    let outline = dock
        .border
        .map_or(skin.primary.main, |c| c.0)
        .gamma_multiply(opacity(border.unwrap_or(dock.border_transparency)));
    let radius = skin.radius.min((rect.height() * 0.33) as u8);
    let width = pixel::unit(ctx, if radius == 0 { 2.0 } else { 1.0 });
    let inner = rect.shrink(width);
    if fill > 0.0 {
        skin.dock_fill(ui, inner, radius.saturating_sub(width.round() as u8), fill);
    }
    if radius == 0 {
        for strip in [
            Rect::from_x_y_ranges(inner.x_range(), rect.top()..=inner.top()),
            Rect::from_x_y_ranges(inner.x_range(), inner.bottom()..=rect.bottom()),
            Rect::from_x_y_ranges(rect.left()..=inner.left(), inner.y_range()),
            Rect::from_x_y_ranges(inner.right()..=rect.right(), inner.y_range()),
        ] {
            ui.painter().rect_filled(strip, 0.0, outline);
        }
    } else {
        ui.painter()
            .rect_stroke(rect, radius, (width, outline), egui::StrokeKind::Inside);
    }
}

/// Draw the bar into the whole window. Returns true when the full window should come back.
pub fn show(
    ui: &mut egui::Ui,
    skin: &theme::Theme,
    view: &MonitorView,
    edge: DockEdge,
    gpu: &str,
    config: &AppConfig,
) -> bool {
    let mut restore = false;
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ui, |ui| {
            let ctx = ui.ctx().clone();
            let rect = ui.max_rect();
            let gauges = gauges(skin, view, gpu, config.frame_monitoring);
            let response = ui
                .interact(rect, ui.id().with("dock-bar"), Sense::click_and_drag())
                .on_hover_cursor(egui::CursorIcon::Grab);
            if response.drag_started_by(egui::PointerButton::Primary) {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            restore |= response.double_clicked();
            let summary = gauges
                .iter()
                .map(|g| format!("{} {}", g.label, g.text()))
                .collect::<Vec<_>>()
                .join(i18n::t().list_separator);
            response
                .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, true, &summary));

            backdrop(
                ui,
                skin,
                rect,
                config.dock_background_transparency,
                config.dock_border_transparency,
            );
            let mut shapes = Vec::new();
            let inner = rect.shrink(pixel::unit(&ctx, 2.0));
            let button = match edge {
                DockEdge::Top => horizontal(ui, &mut shapes, inner, &gauges, skin),
                DockEdge::Left | DockEdge::Right => vertical(ui, &mut shapes, inner, &gauges, skin),
            };
            ui.painter().extend(shapes);
            restore |= ui
                .scope_builder(egui::UiBuilder::new().max_rect(button), |ui| {
                    let label = i18n::t().restore_window;
                    theme::expand_button(ui, label, button.size())
                })
                .inner
                .clicked();
        });
    restore
}

/// Show the live CPU cell over a checkerboard in the settings page.
pub fn preview(ui: &mut egui::Ui, view: &MonitorView, background: Option<u8>, border: Option<u8>) {
    let (rect, _) = ui.allocate_exact_size(vec2(128.0, 40.0), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let skin = theme::current(ui.ctx());
    let shades = [0.14, 0.30].map(|t| theme::lerp(skin.paper, skin.ink, t));
    ui.painter().rect_filled(rect, 0.0, shades[0]);
    for y in 0..5 {
        for x in (y % 2..16).step_by(2) {
            let min = rect.min + vec2(x as f32, y as f32) * 8.0;
            ui.painter()
                .rect_filled(Rect::from_min_size(min, Vec2::splat(8.0)), 0.0, shades[1]);
        }
    }
    let bar = rect.shrink(3.0);
    backdrop(ui, &skin, bar, background, border);
    let mut shapes = Vec::new();
    horizontal_gauge(
        ui,
        &mut shapes,
        bar.shrink(pixel::unit(ui.ctx(), 2.0)),
        &cpu_gauge(&skin, view),
        &skin,
    );
    ui.painter().extend(shapes);
}

/// One row: grip, the gauges with icon, label, value and level strip, then the
/// expand button. Returns the button's rect.
fn horizontal(
    ui: &egui::Ui,
    shapes: &mut Vec<Shape>,
    inner: Rect,
    gauges: &[Gauge],
    skin: &theme::Theme,
) -> Rect {
    let ctx = ui.ctx();
    let grip = Rect::from_min_size(inner.min, vec2(16.0, inner.height()));
    let edge = skin.dock.separator.map_or(skin.rail_edge, |c| c.0);
    grip_dots(ctx, shapes, grip.center(), [2, 4], edge);
    let button = Rect::from_center_size(
        pos2(inner.right() - 16.0, inner.center().y),
        vec2(26.0, 24.0),
    );
    let cells = Rect::from_x_y_ranges(grip.right()..=button.left() - 4.0, inner.y_range());
    let width = cells.width() / gauges.len() as f32;
    for (index, gauge) in gauges.iter().enumerate() {
        let cell = Rect::from_min_size(
            pos2(cells.left() + index as f32 * width, cells.top()),
            vec2(width, cells.height()),
        );
        if index > 0 {
            separator(
                ctx,
                shapes,
                cell.left(),
                cell.y_range().shrink(6.0),
                true,
                edge,
            );
        }
        horizontal_gauge(ui, shapes, cell, gauge, skin);
    }
    button
}

fn horizontal_gauge(
    ui: &egui::Ui,
    shapes: &mut Vec<Shape>,
    cell: Rect,
    gauge: &Gauge,
    skin: &theme::Theme,
) {
    let ctx = ui.ctx();
    let thickness = skin
        .dock
        .thickness
        .map_or_else(|| pixel::unit(ctx, 2.0) * 1.5, f32::from);
    let row = cell.top() + 12.0 - (thickness - 3.0).max(0.0) * 0.5;
    let x = icon_label(ui, shapes, pos2(cell.left() + 8.0, row), gauge, skin);
    let text = gauge.text();
    let font = &skin.fonts.named("dock").value;
    let bounds = vec2((cell.right() - x - 10.0).max(1.0), 16.0);
    let (ink, shadow) = value_colors(gauge, skin);
    let line = font.layout(ui, &text, "", font.font.size * (2.0 / 3.0), bounds, ink);
    let size = line.size();
    let at = pos2(
        (cell.right() - 8.0 - size.x).max(x + 4.0),
        row - size.y * 0.5,
    );
    line.paint(shapes, pixel::snap(ctx, at), ink, shadow);
    let strip = Rect::from_min_max(
        pos2(cell.left() + 8.0, cell.bottom() - 4.0 - thickness),
        pos2(cell.right() - 8.0, cell.bottom() - 4.0),
    );
    level_strip(ctx, shapes, strip, gauge, skin);
}

/// Grip, the dials stacked, then the expand button. Returns the button's rect.
fn vertical(
    ui: &egui::Ui,
    shapes: &mut Vec<Shape>,
    inner: Rect,
    gauges: &[Gauge],
    skin: &theme::Theme,
) -> Rect {
    let ctx = ui.ctx();
    let grip = Rect::from_min_size(inner.min, vec2(inner.width(), 14.0));
    let edge = skin.dock.separator.map_or(skin.rail_edge, |c| c.0);
    grip_dots(ctx, shapes, grip.center(), [4, 2], edge);
    let footer = Rect::from_min_max(pos2(inner.left(), inner.bottom() - 32.0), inner.max);
    let button = Rect::from_center_size(footer.center(), vec2(26.0, 24.0));
    for y in [grip.bottom(), footer.top()] {
        separator(ctx, shapes, y, inner.x_range().shrink(6.0), false, edge);
    }
    let cells = Rect::from_x_y_ranges(inner.x_range(), grip.bottom()..=footer.top());
    let height = cells.height() / gauges.len() as f32;
    let radius = inner.width() / 2.0 - 2.0;
    let thickness = skin.dock.thickness.unwrap_or(4) as f32;
    for (index, gauge) in gauges.iter().enumerate() {
        let top = cells.top() + index as f32 * height;
        let center = pos2(cells.center().x, top + height * 0.5);
        let width = match skin.dock.side {
            SideStyle::Bar => {
                let strip = Rect::from_center_size(
                    center + vec2(0.0, 3.0),
                    vec2(inner.width() - 10.0, thickness),
                );
                solid_strip(shapes, strip, gauge, skin);
                inner.width() - 4.0
            }
            SideStyle::Arc | SideStyle::Dial => {
                if skin.dock.side == SideStyle::Arc {
                    gauge.paint(skin).arc(
                        shapes,
                        center,
                        radius,
                        thickness,
                        gauge.share(),
                        skin.dock.track.map_or(skin.rail_hover, |c| c.0),
                    );
                } else {
                    dial(ctx, shapes, center, radius, thickness, gauge, skin);
                }
                2.0 * (radius - thickness) - 6.0
            }
        };
        let text = gauge
            .value
            .map_or_else(|| "—".into(), |v| format!("{v:.0}"));
        let fonts = skin.fonts.named("dock");
        let (ink, shadow) = value_colors(gauge, skin);
        let line = fonts.value.layout(
            ui,
            &text,
            "",
            fonts.value.font.size * 0.8,
            vec2(width, 20.0),
            ink,
        );
        let offset = if skin.dock.side == SideStyle::Bar {
            10.0
        } else {
            line.shadow()
        };
        let at = center - line.size() * 0.5 - vec2(0.0, offset);
        line.paint(shapes, pixel::snap(ctx, at), ink, shadow);
        let ink = skin.dock.label.map_or(skin.rail_muted, |c| c.0);
        let label = label_layout(
            ui,
            gauge.label,
            fonts.small.clone(),
            inner.width() - 4.0,
            ink,
        );
        shapes.push(Shape::galley(
            center + vec2(0.0, radius * 0.78) - label.size() * 0.5,
            label,
            ink,
        ));
    }
    button
}

fn dial(
    ctx: &egui::Context,
    shapes: &mut Vec<Shape>,
    center: Pos2,
    radius: f32,
    thickness: f32,
    gauge: &Gauge,
    skin: &theme::Theme,
) {
    let segments = skin.dock.segments.unwrap_or(10) as f32;
    const SWEEP: f32 = 270.0;
    let cell = pixel::unit(ctx, 1.0);
    let cells = (radius * 2.0 / cell).ceil() as usize;
    let origin = pixel::snap(ctx, center - Vec2::splat(cells as f32 * cell / 2.0));
    let middle = cells as f32 / 2.0;
    let outer = radius / cell;
    let inner = outer - (thickness / cell).max(1.0);
    let lit = (gauge.share() * segments).ceil();
    let color = gauge.paint(skin).tip();
    let track = skin.dock.track.map_or(skin.rail_hover, |c| c.0);
    pixel::sprite(shapes, origin, cell, [cells, cells], |x, y| {
        let (dx, dy) = (x as f32 + 0.5 - middle, y as f32 + 0.5 - middle);
        let distance = dx.hypot(dy);
        if distance > outer || distance < inner {
            return None;
        }
        // Degrees clockwise from the lower-left end of the arc.
        let angle = (dy.atan2(dx).to_degrees() - 135.0).rem_euclid(360.0);
        if angle > SWEEP {
            return None;
        }
        let position = angle / SWEEP * segments;
        // A narrow gap closes each segment, like the cells of a battery meter.
        if position.fract() > 0.8 && position < segments - 0.5 {
            return None;
        }
        Some(if position.floor() < lit { color } else { track })
    });
}

/// Icon and label centred vertically on `at.y`; returns the label's right edge.
fn icon_label(
    ui: &egui::Ui,
    shapes: &mut Vec<Shape>,
    at: Pos2,
    gauge: &Gauge,
    skin: &theme::Theme,
) -> f32 {
    let ctx = ui.ctx();
    let mut x = at.x;
    if skin.dock.show_icons {
        let unit = pixel::unit(ctx, 1.5);
        let origin = pixel::snap(ctx, pos2(x, at.y - 4.5 * unit));
        skin.icons[gauge.icon].paint(
            ui.painter(),
            origin,
            unit,
            skin.dock.text.map_or(skin.rail_text, |c| c.0),
            gauge.normal,
        );
        x = origin.x + 9.0 * unit + 5.0;
    }
    let ink = skin.dock.label.map_or(skin.rail_muted, |c| c.0);
    let galley = label_layout(
        ui,
        gauge.label,
        skin.fonts.named("dock").detail.clone(),
        38.0,
        ink,
    );
    let label = pos2(x, at.y - galley.size().y / 2.0);
    let right = label.x + galley.size().x;
    shapes.push(Shape::galley(label, galley, ink));
    right
}

fn label_layout(
    ui: &egui::Ui,
    label: &str,
    mut font: FontId,
    width: f32,
    ink: Color32,
) -> std::sync::Arc<egui::Galley> {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), ink);
    let scale = (width / galley.size().x).min(17.0 / galley.size().y);
    if scale < 1.0 {
        font.size *= scale;
        ui.painter().layout_no_wrap(label.to_owned(), font, ink)
    } else {
        galley
    }
}

fn value_colors(gauge: &Gauge, skin: &theme::Theme) -> (Color32, Option<Color32>) {
    if gauge.live {
        let shadow = skin.dock.shadow.then(|| skin.value_shadow(gauge.normal));
        (skin.dock.text.map_or(skin.rail_text, |c| c.0), shadow)
    } else {
        (skin.dock.label.map_or(skin.rail_muted, |c| c.0), None)
    }
}

fn solid_strip(shapes: &mut Vec<Shape>, rect: Rect, gauge: &Gauge, skin: &theme::Theme) {
    gauge.paint(skin).strip(
        shapes,
        rect,
        gauge.share(),
        skin.dock.track.map_or(skin.rail_hover, |c| c.0),
    );
}

fn level_strip(
    ctx: &egui::Context,
    shapes: &mut Vec<Shape>,
    rect: Rect,
    gauge: &Gauge,
    skin: &theme::Theme,
) {
    let rect = pixel::snap_rect(ctx, rect);
    if skin.dock.top == BarStyle::Solid {
        solid_strip(shapes, rect, gauge, skin);
        return;
    }
    let gap = pixel::unit(ctx, 2.0);
    let auto = ((rect.width() + gap) / (gap * 3.0)).floor().max(1.0) as u8;
    let segments = skin.dock.segments.unwrap_or(auto);
    let pitch = (rect.width() + gap) / f32::from(segments);
    let lit = (gauge.share() * f32::from(segments)).ceil() as u8;
    let color = gauge.paint(skin).tip();
    let track = skin.dock.track.map_or(skin.rail_panel, |c| c.0);
    for index in 0..segments {
        let segment = Rect::from_min_size(
            pos2(rect.left() + index as f32 * pitch, rect.top()),
            vec2(pitch - gap, rect.height()),
        );
        shapes.push(Shape::rect_filled(
            pixel::snap_rect(ctx, segment),
            0.0,
            if index < lit { color } else { track },
        ));
    }
}

/// Dotted handle showing the bar can be dragged; `grid` is columns × rows.
fn grip_dots(
    ctx: &egui::Context,
    shapes: &mut Vec<Shape>,
    center: Pos2,
    grid: [usize; 2],
    color: Color32,
) {
    let dot = pixel::unit(ctx, 2.0);
    let pitch = dot * 2.0;
    let size = vec2(grid[0] as f32, grid[1] as f32) * pitch - egui::Vec2::splat(dot);
    let origin = pixel::snap(ctx, center - size / 2.0);
    for column in 0..grid[0] {
        for row in 0..grid[1] {
            shapes.push(Shape::rect_filled(
                Rect::from_min_size(
                    origin + vec2(column as f32 * pitch, row as f32 * pitch),
                    egui::Vec2::splat(dot),
                ),
                0.0,
                color,
            ));
        }
    }
}

/// Two-pixel divider, vertical at `x` or horizontal at `y`.
fn separator(
    ctx: &egui::Context,
    shapes: &mut Vec<Shape>,
    at: f32,
    span: egui::Rangef,
    vertical: bool,
    color: Color32,
) {
    let width = pixel::unit(ctx, 2.0);
    let rect = if vertical {
        Rect::from_x_y_ranges(at - width / 2.0..=at + width / 2.0, span)
    } else {
        Rect::from_x_y_ranges(span, at - width / 2.0..=at + width / 2.0)
    };
    shapes.push(Shape::rect_filled(pixel::snap_rect(ctx, rect), 0.0, color));
}

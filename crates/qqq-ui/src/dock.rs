//! Edge docking: a window pushed against the top, left or right screen edge
//! turns into a compact always-on-top status bar. Dragging the bar along its
//! edge keeps it docked, dragging it onto another edge moves it there, and
//! dragging it away from every edge restores the full window at the drop point.
//!
//! Moves are judged once the window rests with no mouse button held, so the
//! system move loop and Windows snap layouts keep working: snapping or
//! maximizing resizes the window, and only a pure move docks it.
//!
//! While a full-screen application on its monitor is in the foreground, the
//! bar lets the mouse through: a game that steers with the mouse can leave the
//! hidden pointer over the bar, and its clicks stay with the game.

use crate::{
    desktop::{Desktop, Display},
    i18n,
};
use eframe::egui::{self, CursorIcon, Pos2, Rect, Vec2, ViewportCommand, pos2, vec2};
use qqq_engine::{AppConfig, DOCK_SCALE, DockEdge, WindowPosition};
use std::{collections::BTreeMap, time::Duration};

/// Smallest inner size of the full window, in points.
pub const MIN_SIZE: Vec2 = vec2(960.0, 640.0);
/// Inner size of the horizontal bar on the top edge, in points.
pub const TOP_BAR: Vec2 = vec2(520.0, 34.0);
/// Inner size of the vertical bar on a side edge, in points.
pub const SIDE_BAR: Vec2 = vec2(52.0, 262.0);
/// Room the frame rate gauge adds along the bar, in points.
const FRAMES_TOP: f32 = 120.0;
const FRAMES_SIDE: f32 = 54.0;
/// How long the window rests before a move counts as finished, in seconds.
const SETTLE: f64 = 0.2;
/// Distance at which the full window reaches an edge; a window flush with it
/// differs only by its one-pixel frame.
const WINDOW_REACH: f32 = 2.0;
/// Distance within which a dragged bar stays on an edge.
const BAR_REACH: f32 = 24.0;

/// Default size on `edge`, longer by a gauge while frame monitoring is on.
pub fn bar_size(edge: DockEdge, frames: bool) -> Vec2 {
    let extra = if frames { 1.0 } else { 0.0 };
    match edge {
        DockEdge::Top => TOP_BAR + vec2(FRAMES_TOP * extra, 0.0),
        DockEdge::Left | DockEdge::Right => SIDE_BAR + vec2(0.0, FRAMES_SIDE * extra),
    }
}

type BarScales = BTreeMap<DockEdge, [f32; 2]>;

fn preferred_size(edge: DockEdge, frames: bool, scales: &BarScales) -> Vec2 {
    bar_size(edge, frames) * Vec2::from(scales.get(&edge).copied().unwrap_or([1.0; 2]))
}

/// Signed axes of the free edges under the pointer. The attached edge stays fixed.
fn resize_axes(edge: DockEdge, rect: Rect, at: Pos2) -> Vec2 {
    const HIT: f32 = 5.0;
    let x = if edge != DockEdge::Left && at.x - rect.left() < HIT {
        -1.0
    } else if edge != DockEdge::Right && rect.right() - at.x < HIT {
        1.0
    } else {
        0.0
    };
    let y = if edge != DockEdge::Top && at.y - rect.top() < HIT {
        -1.0
    } else if rect.bottom() - at.y < HIT {
        1.0
    } else {
        0.0
    };
    vec2(x, y)
}

fn drag_cursor(axes: Vec2) -> CursorIcon {
    match (axes.x, axes.y) {
        (0.0, 0.0) => CursorIcon::Grab,
        (0.0, _) => CursorIcon::ResizeVertical,
        (_, 0.0) => CursorIcon::ResizeHorizontal,
        (x, y) if x == y => CursorIcon::ResizeNwSe,
        _ => CursorIcon::ResizeNeSw,
    }
}

/// Snapshot in desktop pixels. Moving the top or left edge changes window-local
/// pointer coordinates, so the entire gesture uses the same desktop origin.
#[derive(Clone, Copy)]
struct Resize {
    rect: Rect,
    pointer: Pos2,
    axes: Vec2,
    scale: [f32; 2],
}

impl Resize {
    fn geometry(&self, pointer: Pos2, work: Rect, base: Vec2) -> (Pos2, [f32; 2]) {
        let mut scale = self.scale;
        let mut at = self.rect.min;
        let requested = self.rect.size() + (pointer - self.pointer) * self.axes;
        for i in 0..2 {
            if self.axes[i] == 0.0 {
                continue;
            }
            let backwards = self.axes[i] < 0.0;
            let available = if backwards {
                self.rect.max[i] - work.min[i]
            } else {
                work.max[i] - self.rect.min[i]
            };
            let size = requested[i].min(available);
            // An unchanged span may already be clipped or rounded by the display.
            if size == self.rect.size()[i] {
                continue;
            }
            scale[i] = (size / base[i]).clamp(*DOCK_SCALE.start(), *DOCK_SCALE.end());
            if backwards {
                at[i] = self.rect.max[i] - (base[i] * scale[i]).round();
            }
        }
        (at, scale)
    }
}

/// Recover the desktop pixel before choosing a monitor. Logical coordinates
/// alone can refer to two different monitors when their scales differ.
fn physical(position: WindowPosition, fallback_scale: f32) -> Pos2 {
    pos2(position.x, position.y) * position.pixels_per_point.unwrap_or(fallback_scale)
}

/// The work area and all placement calculations use physical desktop pixels.
struct Screen {
    work: Rect,
    pixels_per_point: f32,
    top: bool,
    left: bool,
    right: bool,
}

impl Display {
    fn screen(&self, ctx: &egui::Context, center: Pos2) -> Option<Screen> {
        let monitor = (self.monitor_at)(center.into())?;
        let (bounds, work) = (monitor.bounds, monitor.work);
        let open = |x: f32, y: f32| !(self.covers)([x, y]);
        Some(Screen {
            work: Rect::from_min_max(pos2(work[0], work[1]), pos2(work[2], work[3])),
            pixels_per_point: monitor
                .scale_factor
                .map_or_else(|| ctx.pixels_per_point(), |scale| scale * ctx.zoom_factor()),
            top: open(center.x, bounds[1] - 1.0),
            left: open(bounds[0] - 1.0, center.y),
            // The right and bottom of a monitor rectangle are exclusive.
            right: open(bounds[2], center.y),
        })
    }
}

impl Screen {
    /// Open edge that `rect` reaches within `reach`, preferring the one it crosses furthest.
    fn reached(&self, rect: Rect, reach: f32) -> Option<DockEdge> {
        [
            (DockEdge::Top, self.top, self.work.top() - rect.top()),
            (DockEdge::Left, self.left, self.work.left() - rect.left()),
            (
                DockEdge::Right,
                self.right,
                rect.right() - self.work.right(),
            ),
        ]
        .into_iter()
        .filter(|(_, open, overshoot)| *open && *overshoot >= -reach)
        .max_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(edge, ..)| edge)
    }
    /// A saved corner stays fixed as the bar grows. On first use, center it on the window.
    fn place(&self, edge: DockEdge, size: Vec2, center: Pos2, corner: Option<Pos2>) -> Pos2 {
        let size = (size * self.pixels_per_point).round();
        let at = self.clamp(corner.unwrap_or(center - size * 0.5), size);
        match edge {
            DockEdge::Top => pos2(at.x, self.work.top()),
            DockEdge::Left => pos2(self.work.left(), at.y),
            DockEdge::Right => pos2(self.work.right() - size.x, at.y),
        }
    }
    /// Corner that keeps a window of `size` at `at` inside the work area.
    fn clamp(&self, at: Pos2, size: Vec2) -> Pos2 {
        let work = self.work;
        pos2(
            at.x.min(work.right() - size.x).max(work.left()),
            at.y.min(work.bottom() - size.y).max(work.top()),
        )
    }
}

/// Full-window geometry to return to, in points.
#[derive(Clone, Copy)]
struct Normal {
    /// Outer position.
    position: Option<WindowPosition>,
    /// Inner size.
    size: Vec2,
    /// Outer size minus inner size: title bar and borders.
    frame: Vec2,
    maximized: bool,
}

pub struct Dock {
    edge: Option<DockEdge>,
    /// Retained while the full window is open, independently of its geometry.
    positions: BTreeMap<DockEdge, WindowPosition>,
    scales: BarScales,
    /// Work area and scale of the last placement, suspended during a system drag.
    bar_screen: Option<(Rect, f32)>,
    resize: Option<Resize>,
    normal: Normal,
    /// Last observed outer rect and when it last changed.
    last: Option<Rect>,
    changed_at: f64,
    /// Outer rect before the current move; `None` while the window rests.
    moved_from: Option<Rect>,
    /// Scale at which our pending geometry commands were issued.
    commanded_scale: Option<f32>,
    /// The bar shows the frame rate gauge.
    frames: bool,
    /// The backing bitmap can change with the physical size or mouse passthrough style.
    bar_surface: Option<(Vec2, bool)>,
    /// The mouse passes through the bar to a full-screen application.
    passthrough: bool,
}

/// Window geometry from the current frame's viewport info.
struct Window {
    outer: Rect,
    inner: Rect,
    pixels_per_point: f32,
    maximized: bool,
    now: f64,
}

impl Window {
    fn position(&self) -> WindowPosition {
        WindowPosition::new(self.outer.left(), self.outer.top(), self.pixels_per_point)
    }
}

fn window(ctx: &egui::Context) -> Option<Window> {
    ctx.input(|i| {
        let viewport = i.viewport();
        if viewport.minimized == Some(true) {
            return None;
        }
        Some(Window {
            outer: viewport.outer_rect?,
            inner: viewport.inner_rect?,
            pixels_per_point: i.pixels_per_point,
            maximized: viewport.maximized == Some(true),
            now: i.time,
        })
    })
}

impl Dock {
    pub fn new(config: &AppConfig) -> Self {
        Self {
            edge: config.dock,
            positions: config.dock_positions.clone(),
            scales: config.dock_scales.clone(),
            bar_screen: None,
            resize: None,
            normal: Normal {
                position: config.window_position,
                size: config.window_size.into(),
                frame: Vec2::ZERO,
                maximized: false,
            },
            last: None,
            changed_at: 0.0,
            moved_from: None,
            commanded_scale: None,
            frames: config.frame_monitoring,
            bar_surface: None,
            passthrough: false,
        }
    }

    /// Shows or hides the frame rate gauge, resizing a docked bar to fit.
    pub fn set_frames(&mut self, ctx: &egui::Context, desktop: &Desktop, frames: bool) {
        if frames == self.frames {
            return;
        }
        self.frames = frames;
        self.resize = None;
        if let (Some(edge), Some(window)) = (self.edge, window(ctx)) {
            self.dock(ctx, &desktop.display, edge, window.outer);
        }
    }

    pub fn edge(&self) -> Option<DockEdge> {
        self.edge
    }

    pub fn drag_bar(&mut self, edge: DockEdge, response: &egui::Response) {
        let ctx = &response.ctx;
        if let Some(resize) = self.resize {
            ctx.set_cursor_icon(drag_cursor(resize.axes));
            return;
        }
        if let Some(at) = response.hover_pos() {
            ctx.set_cursor_icon(drag_cursor(resize_axes(edge, response.rect, at)));
        }
        if response.drag_started_by(egui::PointerButton::Primary)
            && let Some(press) = ctx.input(|i| i.pointer.press_origin())
            && let Some(window) = window(ctx)
        {
            let axes = resize_axes(edge, response.rect, press);
            if axes == Vec2::ZERO {
                self.bar_screen = None;
                self.commanded_scale = None;
                self.moved_from = Some(window.outer);
                ctx.send_viewport_cmd(ViewportCommand::StartDrag);
            } else {
                let rect = window.outer * window.pixels_per_point;
                self.resize = Some(Resize {
                    rect: Rect::from_min_max(rect.min.round(), rect.max.round()),
                    pointer: ((window.inner.min + press.to_vec2()) * window.pixels_per_point)
                        .round(),
                    axes,
                    scale: self.scales.get(&edge).copied().unwrap_or([1.0; 2]),
                });
                ctx.request_repaint();
            }
        }
    }

    /// Windows may change a monitor's resolution, work area or DPI even if
    /// the window itself did not move. Refit without losing the preferred size.
    fn update_bar(&mut self, ctx: &egui::Context, display: &Display, window: &Window) -> bool {
        let (Some(edge), Some(previous)) = (self.edge, self.bar_screen) else {
            return false;
        };
        let ppp = window.pixels_per_point;
        let center = window.outer.center() * ppp;
        let saved = self.corner(edge, ppp);
        let target = saved
            .filter(|_| self.commanded_scale.is_some())
            .unwrap_or(center);
        let Some(screen) = display.screen(ctx, target) else {
            return false;
        };
        if previous != (screen.work, screen.pixels_per_point)
            || self.commanded_scale.is_some_and(|scale| scale != ppp)
        {
            self.resize = None;
            self.place(ctx, &screen, edge, center, saved);
            return true;
        }
        let Some(resize) = self.resize else {
            return false;
        };
        if self.passthrough {
            self.resize = None;
            return true;
        }
        if !(display.button_held)() {
            self.resize = None;
        } else {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        if let Some(pointer) = (display.cursor_position)() {
            let scale = self.scales.get(&edge).copied().unwrap_or([1.0; 2]);
            let (at, next) = resize.geometry(
                pointer.into(),
                screen.work,
                bar_size(edge, self.frames) * screen.pixels_per_point,
            );
            if next != scale {
                self.scales.insert(edge, next);
                self.place(ctx, &screen, edge, center, Some(at));
            }
        }
        true
    }

    /// Tracks the window and docks, re-aligns or restores it once a move ends.
    pub fn update(
        &mut self,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        desktop: &Desktop,
        edge_docking: bool,
    ) {
        let Some(window) = window(ctx) else {
            return;
        };
        // egui-winit enables the undecorated shadow on each dock. On Windows it
        // shifts the client area down one physical pixel, exposing a system border.
        #[cfg(windows)]
        if self.edge.is_some()
            && self.bar_surface.is_none()
            && let Some(native) = frame.winit_window()
        {
            use winit::platform::windows::WindowExtWindows;
            native.set_undecorated_shadow(false);
        }
        let surface = self.edge.map(|_| {
            (
                (window.inner.size() * ctx.pixels_per_point()).round(),
                self.passthrough,
            )
        });
        if surface != self.bar_surface && (desktop.shell.dock_frame)(surface.is_some()) {
            self.bar_surface = surface;
        }
        self.follow_fullscreen(ctx, desktop, window.outer);
        let Some(last) = self.last else {
            self.last = Some(window.outer);
            self.changed_at = window.now;
            match self.edge {
                // Started docked: put the bar onto its edge of the current monitor layout.
                Some(edge) => self.dock(ctx, &desktop.display, edge, window.outer),
                // The window builder interprets its initial position at the
                // startup monitor's scale. Correct it once the window exists.
                None if !window.maximized
                    && self
                        .normal
                        .position
                        .and_then(|at| at.pixels_per_point)
                        .is_some_and(|scale| scale != window.pixels_per_point) =>
                {
                    self.normal.frame = window.outer.size() - window.inner.size();
                    self.restore(ctx, desktop, None);
                }
                None if !window.maximized => self.remember(&window),
                None => {}
            }
            return;
        };
        if !same(last, window.outer) {
            self.moved_from.get_or_insert(last);
            self.last = Some(window.outer);
            self.changed_at = window.now;
        }
        if self.update_bar(ctx, &desktop.display, &window) {
            return;
        }
        if self.moved_from.is_none() && self.commanded_scale.is_none() {
            return;
        }
        if window.now - self.changed_at < SETTLE || (desktop.display.button_held)() {
            ctx.request_repaint_after(Duration::from_secs_f64(SETTLE / 2.0));
            return;
        }
        let commanded = self.commanded_scale.take().is_some();
        let moved_from = self.moved_from.take();
        let ppp = window.pixels_per_point;
        let outer = window.outer * ppp;
        let screen = desktop.display.screen(ctx, outer.center());
        if let (Some(from), Some(screen)) = (moved_from.filter(|_| !commanded), screen) {
            match self.edge {
                Some(_) => {
                    match screen.reached(outer, BAR_REACH * ppp) {
                        // Moving the bar itself always takes priority over a saved position.
                        Some(edge) => self.place(ctx, &screen, edge, outer.center(), None),
                        None => self.restore(ctx, desktop, Some(window.outer.min)),
                    }
                    return;
                }
                None if edge_docking && !window.maximized && same_size(from, window.outer) => {
                    // The title bar belongs to the outer rect; the sides use the client
                    // area because the outer rect includes invisible resize borders.
                    let frame = Rect::from_min_max(
                        pos2(window.inner.left(), window.outer.top()),
                        window.inner.max,
                    );
                    if let Some(edge) = screen.reached(frame * ppp, WINDOW_REACH * ppp) {
                        let saved = self.corner(edge, ppp);
                        self.place(ctx, &screen, edge, outer.center(), saved);
                        return;
                    }
                }
                None => {}
            }
        }
        if self.edge.is_none() && !window.maximized {
            self.remember(&window);
        }
    }

    /// Docks the window to `edge` at once, e.g. from a toolbar button.
    pub fn dock_to(&mut self, ctx: &egui::Context, desktop: &Desktop, edge: DockEdge) {
        if let Some(window) = window(ctx) {
            self.dock(ctx, &desktop.display, edge, window.outer);
        }
    }

    /// Restores the full window, at `at` or else where it was before docking.
    pub fn restore(&mut self, ctx: &egui::Context, desktop: &Desktop, at: Option<Pos2>) {
        let Normal {
            position,
            size,
            frame,
            maximized,
        } = self.normal;
        let ppp = ctx.pixels_per_point();
        let current = window(ctx).map(|w| w.position());
        // An immediate expand can precede the move settling. Dragging the bar
        // away from the edge, however, leaves its last docked position intact.
        if at.is_none()
            && self.commanded_scale.is_none()
            && let (Some(edge), Some(current)) = (self.edge, current)
        {
            self.positions.insert(edge, current);
        }
        let position = at
            .map(|p| WindowPosition::new(p.x, p.y, ppp))
            .or(position)
            .or(current)
            .map(|at| {
                let origin = physical(at, ppp);
                let center = origin + (size + frame) * (at.pixels_per_point.unwrap_or(ppp) * 0.5);
                desktop
                    .display
                    .screen(ctx, center)
                    .map_or(origin, |screen| {
                        screen.clamp(origin, (size + frame) * screen.pixels_per_point)
                    })
                    / ppp
            });
        let mut commands = vec![
            ViewportCommand::Decorations(true),
            ViewportCommand::Resizable(true),
            ViewportCommand::WindowLevel(egui::WindowLevel::Normal),
            ViewportCommand::MinInnerSize(MIN_SIZE),
            ViewportCommand::InnerSize(size),
        ];
        commands.extend(position.map(ViewportCommand::OuterPosition));
        if maximized {
            commands.push(ViewportCommand::Maximized(true));
        }
        if std::mem::take(&mut self.passthrough) {
            commands.push(ViewportCommand::MousePassthrough(false));
        }
        self.apply(ctx, commands);
        self.edge = None;
        self.bar_screen = None;
        self.resize = None;
    }

    /// Saves the full-window geometry and the bar placement for the next start.
    pub fn store(&self, ctx: &egui::Context, config: &mut AppConfig) {
        config.dock = self.edge;
        config.dock_positions.clone_from(&self.positions);
        config.dock_scales.clone_from(&self.scales);
        let window = window(ctx);
        let (size, position) = match (self.edge, &window) {
            (Some(edge), Some(window)) if self.commanded_scale.is_none() => {
                config.dock_positions.insert(edge, window.position());
                (self.normal.size, self.normal.position)
            }
            (None, Some(window)) if !window.maximized => {
                (window.inner.size(), Some(window.position()))
            }
            _ => (self.normal.size, self.normal.position),
        };
        config.window_size = [size.x.max(MIN_SIZE.x), size.y.max(MIN_SIZE.y)];
        if let Some(position) = position {
            config.window_position = Some(position);
        }
    }

    /// Lets the mouse through the bar while a full-screen application on its monitor is in
    /// the foreground, following foreground changes while docked.
    fn follow_fullscreen(&mut self, ctx: &egui::Context, desktop: &Desktop, outer: Rect) {
        let docked = self.edge.is_some();
        (desktop.display.watch_foreground)(docked);
        let center = outer.center() * ctx.pixels_per_point();
        let passthrough = docked && (desktop.display.fullscreen_at)([center.x, center.y]);
        if passthrough != self.passthrough {
            self.passthrough = passthrough;
            ctx.send_viewport_cmd(ViewportCommand::MousePassthrough(passthrough));
        }
    }

    fn remember(&mut self, window: &Window) {
        self.normal = Normal {
            position: Some(window.position()),
            size: window.inner.size(),
            frame: window.outer.size() - window.inner.size(),
            maximized: false,
        };
    }

    fn corner(&self, edge: DockEdge, ppp: f32) -> Option<Pos2> {
        self.positions.get(&edge).map(|&at| physical(at, ppp))
    }

    fn dock(&mut self, ctx: &egui::Context, display: &Display, edge: DockEdge, around: Rect) {
        let ppp = ctx.pixels_per_point();
        let center = around.center() * ppp;
        let saved = self.corner(edge, ppp);
        if let Some(screen) = display.screen(ctx, saved.unwrap_or(center)) {
            self.place(ctx, &screen, edge, center, saved);
        }
    }

    fn place(
        &mut self,
        ctx: &egui::Context,
        screen: &Screen,
        edge: DockEdge,
        center: Pos2,
        saved: Option<Pos2>,
    ) {
        let size = preferred_size(edge, self.frames, &self.scales)
            .min(screen.work.size() / screen.pixels_per_point);
        let position = screen.place(edge, size, center, saved);
        let mut commands = Vec::new();
        if self.edge.is_none() {
            self.normal.maximized = window(ctx).is_some_and(|w| w.maximized);
            if self.normal.maximized {
                commands.push(ViewportCommand::Maximized(false));
            }
            commands.extend([
                ViewportCommand::Decorations(false),
                ViewportCommand::Resizable(false),
                ViewportCommand::MinInnerSize(Vec2::ZERO),
                ViewportCommand::WindowLevel(egui::WindowLevel::AlwaysOnTop),
            ]);
        }
        commands.extend([
            ViewportCommand::InnerSize(size),
            // egui-winit converts commands with the scale of the window before it moves.
            ViewportCommand::OuterPosition(position / ctx.pixels_per_point()),
        ]);
        self.apply(ctx, commands);
        self.edge = Some(edge);
        self.bar_screen = Some((screen.work, screen.pixels_per_point));
        let at = position / screen.pixels_per_point;
        self.positions.insert(
            edge,
            WindowPosition::new(at.x, at.y, screen.pixels_per_point),
        );
    }

    fn apply(&mut self, ctx: &egui::Context, commands: Vec<ViewportCommand>) {
        for command in commands {
            ctx.send_viewport_cmd(command);
        }
        self.commanded_scale = Some(ctx.pixels_per_point());
        self.moved_from = None;
        self.changed_at = ctx.input(|i| i.time);
        ctx.request_repaint_after(Duration::from_secs_f64(SETTLE / 2.0));
    }
}

fn same(a: Rect, b: Rect) -> bool {
    (a.min - b.min).length() < 0.5 && same_size(a, b)
}

fn same_size(a: Rect, b: Rect) -> bool {
    (a.size() - b.size()).length() < 0.5
}

/// Initial window: the full window, or the bar when the last session ended docked.
pub fn viewport(config: &AppConfig) -> egui::ViewportBuilder {
    // Both modes share one surface, whose alpha support is chosen at creation.
    let builder = egui::ViewportBuilder::default()
        .with_title(i18n::t().window_title)
        .with_transparent(true);
    let (builder, position) = match config.dock {
        None => (
            builder
                .with_inner_size(config.window_size)
                .with_min_inner_size(MIN_SIZE),
            config.window_position,
        ),
        Some(edge) => (
            builder
                .with_inner_size(preferred_size(
                    edge,
                    config.frame_monitoring,
                    &config.dock_scales,
                ))
                .with_decorations(false)
                .with_resizable(false)
                .with_always_on_top(),
            config.dock_positions.get(&edge).copied(),
        ),
    };
    match position {
        Some(position) => builder.with_position([position.x, position.y]),
        None => builder,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen() -> Screen {
        Screen {
            work: Rect::from_min_max(pos2(0.0, 0.0), pos2(1920.0, 1032.0)),
            pixels_per_point: 1.0,
            top: true,
            left: true,
            right: false,
        }
    }

    fn display() -> Display {
        Display {
            monitor_at: |_| {
                Some(qqq_domain::MonitorGeometry {
                    bounds: [0.0, 0.0, 1920.0, 1080.0],
                    work: [0.0, 0.0, 1920.0, 1032.0],
                    scale_factor: Some(1.0),
                })
            },
            covers: |_| false,
            cursor_position: || None,
            button_held: || false,
            fullscreen_at: |_| false,
            watch_foreground: |_| {},
        }
    }

    #[test]
    fn resizing_a_corner_keeps_the_opposite_corner_and_does_not_start_a_move() {
        use crate::{minibar, theme};
        use egui::{Event, Modifiers, PointerButton};
        let ctx = egui::Context::default();
        let skin = theme::Theme::fallback().into();
        theme::apply(&ctx, &skin, false);
        let view = qqq_engine::MonitorView::empty();
        let edge = DockEdge::Right;
        let mut config = AppConfig {
            dock: Some(edge),
            dock_scales: [(DockEdge::Top, [1.25, 1.5])].into(),
            ..Default::default()
        };
        let mut dock = Dock::new(&config);
        let mut display = display();
        display.button_held = || true;
        display.cursor_position = || Some([1844.0, 171.0]);
        let press = pos2(2.0, 2.0);
        let frame = |dock: &mut Dock, display: &Display, rect: Rect, events| {
            let mut input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, rect.size())),
                events,
                ..Default::default()
            };
            let viewport = input.viewports.get_mut(&egui::ViewportId::ROOT).unwrap();
            viewport.outer_rect = Some(rect);
            viewport.inner_rect = Some(rect);
            let mut output = ctx.run_ui(input, |ui| {
                let window = window(ui.ctx()).unwrap();
                if dock.bar_screen.is_none() {
                    dock.place(ui.ctx(), &screen(), edge, rect.center(), None);
                } else {
                    dock.update_bar(ui.ctx(), display, &window);
                }
                let (bar, restore) = minibar::show(ui, &skin, &view, edge, "", &config);
                assert!(!restore);
                dock.drag_bar(edge, &bar);
            });
            output.textures_delta.clear();
            let commands = &output.viewport_output[&egui::ViewportId::ROOT].commands;
            assert!(
                !commands
                    .iter()
                    .any(|c| matches!(c, ViewportCommand::StartDrag))
            );
            output
        };
        let button = |pressed| Event::PointerButton {
            pos: press,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let rect = Rect::from_min_size(pos2(1868.0, 300.0), SIDE_BAR);
        frame(&mut dock, &display, rect, vec![]);
        let hover = frame(&mut dock, &display, rect, vec![Event::PointerMoved(press)]);
        assert_eq!(hover.platform_output.cursor_icon, CursorIcon::ResizeNwSe);
        frame(&mut dock, &display, rect, vec![button(true)]);
        frame(
            &mut dock,
            &display,
            rect,
            vec![Event::PointerMoved(pos2(-24.0, -129.0))],
        );
        assert!(dock.resize.is_some());
        let output = frame(&mut dock, &display, rect, vec![]);
        let next = Rect::from_min_max(pos2(1842.0, 169.0), rect.max);
        let commands = &output.viewport_output[&egui::ViewportId::ROOT].commands;
        assert!(commands.contains(&ViewportCommand::InnerSize(next.size())));
        assert!(commands.contains(&ViewportCommand::OuterPosition(next.min)));
        // The pointer is stationary on the desktop but back at (2, 2) in the new window.
        display.button_held = || false;
        frame(&mut dock, &display, next, vec![button(false)]);
        assert!(dock.resize.is_none());
        dock.store(&ctx, &mut config);
        assert_eq!(config.dock_scales[&edge], [1.5, 1.5]);
        assert_eq!(config.dock_scales[&DockEdge::Top], [1.25, 1.5]);
        assert_eq!(config.window_size, AppConfig::default().window_size);
        config.frame_monitoring = true;
        assert_eq!(viewport(&config).inner_size, Some(vec2(78.0, 474.0)));
    }

    #[test]
    fn a_corner_drag_preserves_a_screen_limited_axis_until_it_actually_changes() {
        let work = Rect::from_min_max(pos2(-1280.0, 32.0), pos2(0.0, 960.0));
        let base = TOP_BAR * 1.5;
        let rect = Rect::from_min_size(work.min, vec2(work.width(), base.y));
        let pointer = rect.left_bottom() + vec2(2.0, -2.0);
        let drag = Resize {
            rect,
            pointer,
            axes: resize_axes(DockEdge::Top, rect, pointer),
            scale: [2.0, 1.0],
        };
        assert_eq!(
            drag.geometry(pointer + vec2(-50.0, 51.0), work, base),
            (work.min, [2.0, 2.0])
        );
        assert_eq!(
            drag.geometry(pointer + vec2(500.0, -100.0), work, base),
            (pos2(-780.0, 32.0), [1.0, 0.75])
        );
    }

    #[test]
    fn a_stationary_bar_refits_on_work_area_and_dpi_changes_without_losing_its_size() {
        let ctx = egui::Context::default();
        let edge = DockEdge::Top;
        let config = AppConfig {
            dock: Some(edge),
            dock_scales: [(edge, [2.0, 1.5])].into(),
            ..Default::default()
        };
        let mut dock = Dock::new(&config);
        let rect = Rect::from_min_size(pos2(780.0, 0.0), TOP_BAR * vec2(2.0, 1.5));
        let window = Window {
            outer: rect,
            inner: rect,
            pixels_per_point: 1.0,
            maximized: false,
            now: 1.0,
        };
        dock.place(&ctx, &screen(), edge, rect.center(), None);
        dock.commanded_scale = None;
        let mut smaller = display();
        smaller.monitor_at = |_| {
            Some(qqq_domain::MonitorGeometry {
                bounds: [-1280.0, 0.0, 0.0, 720.0],
                work: [-1280.0, 40.0, 0.0, 720.0],
                scale_factor: Some(2.0),
            })
        };
        for (display, size, at) in [
            (smaller, vec2(640.0, 51.0), pos2(-1280.0, 40.0)),
            (display(), rect.size(), Pos2::ZERO),
        ] {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                assert!(dock.update_bar(ui.ctx(), &display, &window));
            });
            output.textures_delta.clear();
            let commands = &output.viewport_output[&egui::ViewportId::ROOT].commands;
            assert!(commands.contains(&ViewportCommand::InnerSize(size)));
            assert!(commands.contains(&ViewportCommand::OuterPosition(at)));
            assert_eq!(dock.scales, config.dock_scales);
            assert_eq!(dock.edge(), Some(edge));
        }
    }

    #[test]
    fn reached_edge_prefers_the_deepest_open_edge() {
        let screen = screen();
        let window = |x: f32, y: f32| Rect::from_min_size(pos2(x, y), vec2(800.0, 600.0));
        assert_eq!(screen.reached(window(300.0, 200.0), WINDOW_REACH), None);
        assert_eq!(
            screen.reached(window(300.0, 1.5), WINDOW_REACH),
            Some(DockEdge::Top)
        );
        assert_eq!(
            screen.reached(window(-40.0, 1.0), WINDOW_REACH),
            Some(DockEdge::Left)
        );
        // Another monitor continues to the right, so that edge never docks.
        assert_eq!(screen.reached(window(1200.0, 300.0), BAR_REACH), None);
    }

    #[test]
    fn bar_is_placed_flush_and_inside_the_work_area() {
        let screen = screen();
        assert_eq!(
            screen.place(DockEdge::Top, TOP_BAR, pos2(960.0, 500.0), None),
            pos2(700.0, 0.0)
        );
        assert_eq!(
            screen.place(DockEdge::Top, TOP_BAR, pos2(1900.0, 500.0), None),
            pos2(1400.0, 0.0)
        );
        assert_eq!(
            screen.place(DockEdge::Right, SIDE_BAR, pos2(1800.0, 10.0), None),
            pos2(1868.0, 0.0)
        );
        assert_eq!(
            screen.clamp(pos2(1500.0, 900.0), vec2(1280.0, 800.0)),
            pos2(640.0, 232.0)
        );
    }

    #[test]
    fn expanded_window_keeps_independent_bar_positions_across_size_changes() {
        let mut config = AppConfig {
            window_position: Some(WindowPosition::new(300.0, 40.0, 1.0)),
            dock_positions: [
                (DockEdge::Top, WindowPosition::new(1310.0, 0.0, 1.0)),
                (DockEdge::Left, WindowPosition::new(0.0, 90.5, 1.0)),
                (DockEdge::Right, WindowPosition::new(1868.0, 720.0, 1.0)),
            ]
            .into(),
            ..Default::default()
        };
        let dock = Dock::new(&config);
        let mut saved = AppConfig::default();
        dock.store(&egui::Context::default(), &mut saved);
        assert_eq!(saved.dock, None);
        assert_eq!(saved.dock_positions, config.dock_positions);
        assert_eq!(viewport(&saved).position, Some(pos2(300.0, 40.0)));

        // Adding FPS makes the bar longer. Keep its start fixed wherever it still fits.
        saved.frame_monitoring = true;
        let dock = Dock::new(&saved);
        let full = Rect::from_min_size(pos2(500.0, 180.0), MIN_SIZE);
        let placed = |edge| {
            screen().place(
                edge,
                bar_size(edge, dock.frames),
                full.center(),
                dock.corner(edge, 1.0),
            )
        };
        assert_eq!(placed(DockEdge::Left), pos2(0.0, 90.5));
        assert_eq!(placed(DockEdge::Right), pos2(1868.0, 716.0));
        assert_eq!(placed(DockEdge::Top), pos2(1280.0, 0.0));
        config.dock = Some(DockEdge::Right);
        assert_eq!(viewport(&config).position, Some(pos2(1868.0, 720.0)));
    }

    #[test]
    fn redocking_uses_the_saved_monitor_and_its_current_scale() {
        let display = Display {
            monitor_at: |[x, _]| {
                let (left, scale) = if x >= 1920.0 {
                    (1920.0, 1.5)
                } else {
                    (0.0, 1.0)
                };
                Some(qqq_domain::MonitorGeometry {
                    bounds: [left, 0.0, left + 1920.0, 1080.0],
                    work: [left, 0.0, left + 1920.0, 1040.0],
                    scale_factor: Some(scale),
                })
            },
            covers: |[x, y]| (0.0..3840.0).contains(&x) && (0.0..1080.0).contains(&y),
            ..display()
        };
        let ctx = egui::Context::default();
        let mut config = AppConfig::default();
        // Capture the observed bar position at 150%, then expand onto the 100% screen.
        let mut input = egui::RawInput::default();
        let viewport = input.viewports.get_mut(&egui::ViewportId::ROOT).unwrap();
        viewport.native_pixels_per_point = Some(1.5);
        viewport.outer_rect = Some(Rect::from_min_size(pos2(1320.0, 0.0), TOP_BAR));
        viewport.inner_rect = viewport.outer_rect;
        config.dock = Some(DockEdge::Top);
        let dock = Dock::new(&config);
        ctx.run_ui(input, |ui| dock.store(ui.ctx(), &mut config))
            .textures_delta
            .clear();
        config.dock = None;

        let redock = |config: &AppConfig, scale, origin| {
            let mut dock = Dock::new(config);
            let mut input = egui::RawInput::default();
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .unwrap()
                .native_pixels_per_point = Some(scale);
            let mut output = ctx.run_ui(input, |ui| {
                dock.dock(
                    ui.ctx(),
                    &display,
                    DockEdge::Top,
                    Rect::from_min_size(origin, MIN_SIZE),
                );
            });
            output.textures_delta.clear();
            output.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .find_map(|cmd| match cmd {
                    // egui-winit translates the command on the source display.
                    ViewportCommand::OuterPosition(at) => Some(*at * scale),
                    _ => None,
                })
                .unwrap()
        };
        let primary = pos2(80.0, 100.0);
        assert_eq!(redock(&config, 1.0, primary), pos2(1980.0, 0.0));
        config
            .dock_positions
            .insert(DockEdge::Top, WindowPosition::new(1350.0, 0.0, 1.0));
        assert_eq!(redock(&config, 1.5, pos2(1340.0, 20.0)), pos2(1350.0, 0.0));
        // Allow for the longer bar at the destination's 150%, even if the saved
        // location was captured before a display scale change.
        config.frame_monitoring = true;
        config
            .dock_positions
            .insert(DockEdge::Top, WindowPosition::new(3200.0, 0.0, 1.0));
        assert_eq!(
            redock(&config, 1.0, primary),
            pos2(3840.0 - 640.0 * 1.5, 0.0)
        );
    }
}

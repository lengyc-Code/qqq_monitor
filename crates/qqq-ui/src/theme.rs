use crate::pixel;
use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, Shadow, Stroke, vec2,
};
use qqq_engine::Language;
use std::sync::{Arc, OnceLock};

mod fonts;
mod meter;
mod options;
mod packs;
mod switch;
#[cfg(windows)]
mod window;
use fonts::Fonts;
pub use fonts::{DisplayText, for_ui as typefaces};
pub use meter::MeterPaint;
use meter::Signal;
pub use options::{BarStyle, SideStyle};
use options::{DockStyle, PackIcon, Speech, Title};
pub use packs::ThemePacks;
pub use switch::switch;

pub const BUST_SIZE: [usize; 2] = [93, 78];
pub const SECTION_GAP: f32 = 10.0;

#[derive(Clone, Copy)]
pub struct Tone {
    pub main: Color32,
    pub soft: Color32,
}

impl Tone {
    const fn new(main: Color32, soft: Color32) -> Self {
        Self { main, soft }
    }
}

/// One coherent style for egui widgets, custom drawing and the mascot.
pub struct Theme {
    pub id: String,
    name: String,
    name_zh: Option<String>,
    name_ja: Option<String>,
    pub mascot: String,
    pub title: Title,
    pub fonts: Fonts,
    pub speech: Speech,
    pub icons: std::collections::BTreeMap<&'static str, PackIcon<'static>>,
    #[cfg(windows)]
    pub(crate) window_icons: window::WindowIcons,
    pub dock: DockStyle,
    pub artwork: Texture,
    pub sprites: [Texture; 6],
    ripple_colors: Option<[Color32; 3]>,
    ripple_texture: OnceLock<egui::TextureHandle>,
    dock_ripples: [OnceLock<egui::TextureHandle>; 2],
    backdrop_texture: OnceLock<egui::TextureHandle>,
    band_texture: OnceLock<egui::TextureHandle>,
    card_padding: u8,
    pub motif: &'static pixel::Icon,
    pub dark: bool,
    /// Zero selects notched pixel corners and a diagonal hard shadow.
    pub radius: u8,
    pub lift: f32,
    pub progress: BarStyle,
    signal: Option<Signal>,
    heat_intensity: f32,
    pub page: Color32,
    pub pattern: Color32,
    pub paper: Color32,
    pub well: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub outline: Color32,
    pub line: Color32,
    pub shadow: Color32,
    pub on_primary: Color32,
    pub primary: Tone,
    pub accent: Tone,
    pub highlight: Tone,
    pub secondary: Tone,
    pub disk_write: Tone,
    pub network_send: Tone,
    pub fps: Tone,
    pub total: Tone,
    pub warm: Color32,
    pub good: Color32,
    pub warning: Color32,
    pub error: Color32,
    pub rail: Color32,
    pub rail_panel: Color32,
    pub rail_hover: Color32,
    pub rail_edge: Color32,
    pub rail_shadow: Color32,
    pub rail_text: Color32,
    pub rail_muted: Color32,
    pub band: Color32,
    pub band_dot: Color32,
    pub mark: Color32,
    pub code: Color32,
    pub link: Color32,
}

/// Textures live with the pack, so replacing a pack also retires its GPU resources.
pub struct Texture {
    pixels: egui::ColorImage,
    handle: OnceLock<egui::TextureHandle>,
}

impl Texture {
    fn new(image: &image::RgbaImage) -> Self {
        let size = [image.width() as usize, image.height() as usize];
        Self {
            pixels: egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()),
            handle: OnceLock::new(),
        }
    }

    pub fn load(
        &self,
        ctx: &egui::Context,
        name: &str,
        options: egui::TextureOptions,
    ) -> &egui::TextureHandle {
        self.handle
            .get_or_init(|| ctx.load_texture(name, self.pixels.clone(), options))
    }
}

/// Both windows read the same pack throughout each paint pass.
pub fn current(ctx: &egui::Context) -> Arc<Theme> {
    ctx.data(|d| d.get_temp::<Arc<Theme>>(egui::Id::NULL))
        .expect("theme installed before painting")
}

impl Theme {
    pub fn name(&self, language: Language) -> &str {
        match language {
            Language::Chinese => self.name_zh.as_deref(),
            Language::Japanese => self.name_ja.as_deref(),
            Language::English => None,
        }
        .unwrap_or(&self.name)
    }

    pub fn set_window_title(&self, ctx: &egui::Context) {
        let title = self
            .title
            .window
            .as_deref()
            .unwrap_or(crate::i18n::t().window_title);
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.to_owned()));
    }

    pub fn brand(&self, ui: &mut egui::Ui) {
        let title = &self.title;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let logo_size = title.motif_size.map_or_else(
                || 9.0 * pixel::unit(ui.ctx(), 1.5),
                |size| pixel::unit(ui.ctx(), f32::from(size)),
            );
            let reserved = if title.show_motif {
                logo_size + ui.spacing().item_spacing.x
            } else {
                0.0
            };
            let text_center = self.brand_line(
                ui,
                &title.text,
                title.size,
                title.color.map_or(self.primary.main, |c| c.0),
                title.shadow,
                ui.available_width() - reserved,
            );
            if title.show_motif {
                let (rect, _) =
                    ui.allocate_exact_size(egui::Vec2::splat(logo_size), egui::Sense::hover());
                let mut origin = rect.min;
                if title.motif_size.is_some() {
                    origin.y = text_center - logo_size * 0.5;
                }
                self.icons["logo"].paint(
                    ui.painter(),
                    pixel::snap(ui.ctx(), origin),
                    logo_size / 9.0,
                    self.highlight.main,
                    self.highlight.soft,
                );
            }
        });
        if !title.subtitle.is_empty() {
            self.brand_line(
                ui,
                &title.subtitle,
                title.subtitle_size,
                title.subtitle_color.map_or(self.rail_muted, |c| c.0),
                false,
                ui.available_width(),
            );
        }
        ui.add_space(14.0);
        let tagline = title.tagline.as_deref().unwrap_or(crate::i18n::t().tagline);
        if !tagline.is_empty() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let unit = pixel::unit(ui.ctx(), 1.0);
                let (rect, _) =
                    ui.allocate_exact_size(egui::Vec2::splat(9.0 * unit), egui::Sense::hover());
                self.icons["tagline"].paint(
                    ui.painter(),
                    pixel::snap(ui.ctx(), rect.min),
                    unit,
                    self.accent.soft,
                    self.accent.main,
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(tagline)
                            .font(self.fonts.base.small.clone())
                            .color(self.rail_muted),
                    )
                    .truncate(),
                );
            });
        }
    }

    /// Returns the vertical center of the visible letters, excluding line spacing and shadow.
    fn brand_line(
        &self,
        ui: &mut egui::Ui,
        text: &str,
        size: u8,
        color: Color32,
        shadow: bool,
        width: f32,
    ) -> f32 {
        let shade = self.title.shadow_color.map_or(self.accent.main, |c| c.0);
        if self.title.font == "pixel" && pixel::supports(text) {
            let ppp = ui.ctx().pixels_per_point();
            let fit = (width * ppp / pixel::text_size(text, 1.0).x).floor() / ppp;
            let unit = pixel::unit(ui.ctx(), size as f32 / 7.0).min(fit);
            if unit >= 1.0 {
                let effect = if shadow {
                    pixel::Effect::Drop(shade)
                } else {
                    pixel::Effect::Plain
                };
                let label = pixel::label(ui, text, unit, color, effect);
                let drop = if shadow { unit } else { 0.0 };
                return label.rect.center().y - drop * 0.5;
            }
        }
        let family = self.fonts.title.clone();
        let mut job = egui::text::LayoutJob::simple(
            text.to_owned(),
            FontId::new(size as f32, family),
            color,
            width,
        );
        job.wrap.max_rows = 1;
        let galley = ui.painter().layout_job(job);
        let drop = if shadow {
            pixel::unit(ui.ctx(), 2.0)
        } else {
            0.0
        };
        let (rect, response) =
            ui.allocate_exact_size(galley.size() + vec2(0.0, drop), egui::Sense::hover());
        if shadow {
            ui.painter().galley_with_override_text_color(
                rect.min + vec2(0.0, drop),
                Arc::clone(&galley),
                shade,
            );
        }
        let center = if galley.mesh_bounds.is_positive() {
            rect.top() + galley.mesh_bounds.center().y
        } else {
            rect.center().y
        };
        ui.painter().galley(rect.min, galley, color);
        response.on_hover_text(text);
        center
    }

    /// The pixel motifs and the mascot band each use one repeating texture per preset.
    fn tile(
        texture: &OnceLock<egui::TextureHandle>,
        painter: &egui::Painter,
        rect: egui::Rect,
        name: &'static str,
        make: impl FnOnce() -> egui::ColorImage,
    ) {
        let ctx = painter.ctx();
        let texture = texture
            .get_or_init(|| ctx.load_texture(name, make(), egui::TextureOptions::NEAREST_REPEAT));
        let size = texture.size_vec2() * pixel::unit(ctx, 1.0);
        let uv = egui::Rect::from_min_size(egui::Pos2::ZERO, rect.size() / size);
        painter.image(texture.id(), rect, uv, Color32::WHITE);
    }

    pub fn backdrop(&self, ui: &egui::Ui) {
        if let Some(colors) = self.ripple_colors {
            let texture = self.ripple_texture.get_or_init(|| {
                ui.ctx().load_texture(
                    "page-ripples",
                    ripple_background(
                        self.page,
                        colors,
                        [768, 576],
                        egui::Rect::from_x_y_ranges(0.0..=1.0, 0.0..=1.0),
                    ),
                    egui::TextureOptions::LINEAR,
                )
            });
            ui.painter().image(
                texture.id(),
                ui.clip_rect(),
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        Self::tile(
            &self.backdrop_texture,
            ui.painter(),
            ui.clip_rect(),
            "page-pattern",
            || {
                let mut image = egui::ColorImage::filled([128, 128], Color32::TRANSPARENT);
                for row in 0..4 {
                    for col in 0..4 {
                        let x = 12 + col * 32 + (row % 2) * 16;
                        let y = 12 + row * 32;
                        if matches!((row, col), (0, 0) | (2, 2)) {
                            for (dy, line) in self.motif.iter().enumerate() {
                                for (dx, byte) in line.bytes().enumerate() {
                                    if byte == b'#' {
                                        image[(x - 4 + dx, y - 4 + dy)] = self.pattern;
                                    }
                                }
                            }
                        } else {
                            for dx in 0..2 {
                                for dy in 0..2 {
                                    image[(x + dx, y + dy)] = self.pattern;
                                }
                            }
                        }
                    }
                }
                image
            },
        );
    }

    pub fn paint_band(&self, painter: &egui::Painter, rect: egui::Rect) {
        Self::tile(&self.band_texture, painter, rect, "mascot-band", || {
            let mut image = egui::ColorImage::filled([4, 4], self.band);
            image[(1, 1)] = self.band_dot;
            image[(3, 3)] = self.band_dot;
            image
        });
    }

    /// Sample a narrow band across the lower ripple field at the bar's aspect ratio.
    /// Bake it into the base color so transparency applies to both in one pass.
    pub fn dock_fill(&self, ui: &egui::Ui, rect: egui::Rect, radius: u8, opacity: f32) {
        let base = self.dock.background.map_or(self.rail, |c| c.0);
        let Some(colors) = self.ripple_colors else {
            ui.painter()
                .rect_filled(rect, radius, base.gamma_multiply(opacity));
            return;
        };
        let vertical = rect.height() > rect.width();
        // Cache the default five-gauge background for each orientation.
        const SCALE: f32 = 1.5;
        let texture = self.dock_ripples[usize::from(vertical)].get_or_init(|| {
            let (edge, region) = if vertical {
                (
                    qqq_engine::DockEdge::Left,
                    egui::Rect::from_x_y_ranges(0.05..=0.13, 0.48..=1.0),
                )
            } else {
                (
                    qqq_engine::DockEdge::Top,
                    egui::Rect::from_x_y_ranges(0.0..=0.60, 0.83..=0.875),
                )
            };
            let size = crate::dock::bar_size(edge, true) * SCALE;
            ui.ctx().load_texture(
                "dock-ripples",
                ripple_background(base, colors, [size.x as usize, size.y as usize], region),
                egui::TextureOptions::LINEAR,
            )
        });
        // Scale the pattern uniformly to cover larger bars and crop the excess.
        let span = rect.size() * SCALE / texture.size_vec2();
        let uv = egui::Rect::from_min_size(egui::Pos2::ZERO, span / span.max_elem().max(1.0));
        ui.painter().add(
            egui::epaint::RectShape::filled(rect, radius, Color32::WHITE.gamma_multiply(opacity))
                .with_texture(texture.id(), uv),
        );
    }

    pub fn panel(
        &self,
        ctx: &egui::Context,
        rect: egui::Rect,
        fill: Color32,
        outline: Color32,
        shadow: Option<(Color32, f32)>,
    ) -> egui::Shape {
        let shadow = shadow.filter(|(_, depth)| *depth > 0.0);
        if self.radius == 0 {
            return pixel::panel(ctx, rect, fill, outline, shadow);
        }
        let rect = pixel::snap_rect(ctx, rect);
        let radius = self.radius.min((rect.height() * 0.33) as u8);
        let face = egui::Shape::Rect(egui::epaint::RectShape::new(
            rect,
            radius,
            fill,
            Stroke::new(pixel::unit(ctx, 1.0), outline),
            egui::StrokeKind::Inside,
        ));
        let Some((color, lift)) = shadow else {
            return face;
        };
        let offset = pixel::unit(ctx, lift);
        let shade = egui::Shape::rect_filled(rect.translate(vec2(0.0, offset)), radius, color);
        egui::Shape::Vec(vec![shade, face])
    }

    pub fn shadow_offset(&self, ctx: &egui::Context, depth: f32) -> f32 {
        if depth == 0.0 {
            0.0
        } else {
            pixel::unit(ctx, depth)
        }
    }

    fn window_shadow(&self) -> Shadow {
        if self.lift == 0.0 {
            return Shadow::NONE;
        }
        let offset = self.lift.min(3.0) as i8;
        Shadow {
            offset: [if self.radius == 0 { offset } else { 0 }, offset],
            blur: self.radius,
            spread: 0,
            color: self.shadow,
        }
    }
}

/// A continuous wash behind the pixel motifs. The fixed resolution keeps the cache
/// independent of window size, DPI and scroll position.
fn ripple_background(
    page: Color32,
    [ice, violet, pink]: [Color32; 3],
    [width, height]: [usize; 2],
    region: egui::Rect,
) -> egui::ColorImage {
    let mut image = egui::ColorImage::filled([width, height], page);
    for (i, pixel) in image.pixels.iter_mut().enumerate() {
        let egui::Pos2 { x, y } = region.lerp_inside(vec2(
            (i % width) as f32 / width as f32,
            (i / width) as f32 / height as f32,
        ));
        // Bend the contours together so adjacent lines follow the same folds.
        let u = x + 0.045 * (8.0 * y + 3.0 * x).sin();
        let v = y + 0.042 * (12.0 * x - 3.0 * y).sin() + 0.012 * (29.0 * x + 6.0 * y).sin();
        for (cx, cy, radius, strength) in [
            (0.87, 0.04, 0.65, 0.17),
            (0.12, 0.84, 0.72, 0.19),
            (0.96, 1.04, 0.56, 0.14),
        ] {
            let delta = vec2((u - cx) * 1.16, v - cy);
            let falloff = 1.0 - delta.length_sq() / (radius * radius);
            if falloff <= 0.0 {
                continue;
            }
            let distance = delta.length();
            // The wide bands change hue much more slowly than the fine concentric ribs.
            let hue = (distance * 22.0 + 4.0 * u - 3.0 * v).sin();
            let color = lerp(violet, if hue > 0.0 { ice } else { pink }, hue.abs());
            let ridge = 0.5 + 0.5 * (distance * std::f32::consts::TAU * 98.0).cos();
            let opacity = strength * falloff * falloff * (0.28 + 0.72 * ridge * ridge);
            *pixel = lerp(*pixel, color, opacity);
        }
    }
    image
}

pub fn animations(ctx: &egui::Context, enabled: bool) {
    ctx.global_style_mut(|style| style.animation_time = if enabled { 0.18 } else { 0.0 });
    ctx.request_repaint();
}

pub fn apply(ctx: &egui::Context, skin: &Arc<Theme>, animate: bool) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::NULL, Arc::clone(skin)));
    skin.set_window_title(ctx);
    let mode = if skin.dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    ctx.set_theme(mode);
    let mut style = (*ctx.style_of(mode)).clone();
    style.visuals = if skin.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    let border = if skin.radius == 0 { 2.0 } else { 1.0 };
    let edge = Stroke::new(border, skin.outline);
    let visuals = &mut style.visuals;
    visuals.panel_fill = skin.page;
    visuals.window_fill = skin.paper;
    visuals.override_text_color = Some(skin.ink);
    visuals.weak_text_color = Some(skin.muted);
    visuals.extreme_bg_color = skin.well;
    visuals.faint_bg_color = skin.well;
    visuals.code_bg_color = skin.well;
    visuals.hyperlink_color = skin.link;
    visuals.warn_fg_color = skin.warning;
    visuals.error_fg_color = skin.error;
    visuals.window_corner_radius = skin.radius.into();
    visuals.menu_corner_radius = skin.radius.into();
    visuals.window_stroke = edge;
    visuals.window_shadow = skin.window_shadow();
    visuals.popup_shadow = skin.window_shadow();
    visuals.selection.bg_fill = skin.primary.soft;
    visuals.selection.stroke = Stroke::new(2.0, skin.ink);
    visuals.text_cursor.stroke = Stroke::new(2.0, skin.accent.main);
    let widgets = &mut visuals.widgets;
    for (widget, fill) in [
        (&mut widgets.noninteractive, skin.paper),
        (&mut widgets.inactive, skin.paper),
        (&mut widgets.hovered, skin.primary.soft),
        (
            &mut widgets.active,
            if skin.dark {
                skin.primary.soft
            } else {
                skin.primary.main
            },
        ),
        (&mut widgets.open, skin.primary.soft),
    ] {
        widget.corner_radius = skin.radius.min(6).into();
        widget.fg_stroke = Stroke::new(1.5, skin.ink);
        widget.bg_stroke = edge;
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.expansion = 0.0;
    }
    widgets.noninteractive.bg_stroke = Stroke::new(border, skin.line);
    style.spacing.item_spacing = vec2(10.0, 8.0);
    style.spacing.button_padding = vec2(10.0, 5.0);
    style.spacing.interact_size.y = 26.0;
    style.spacing.icon_width = 16.0;
    style.spacing.icon_width_inner = 8.0;
    skin.fonts.base.apply(&mut style);
    ctx.set_style_of(mode, style);
    animations(ctx, animate);
}

/// Installs the embedded Noto Sans CJK SC, led by `system`, the system's interface font
/// for the current language when it has one, such as a Japanese font whose kanji take
/// Japanese shapes. `system` holds the font file's bytes and the index of the face.
pub fn install_fonts(ctx: &egui::Context, skin: &Theme, system: Option<(Vec<u8>, u32)>) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "NotoSC".into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/NotoSansCJKsc-Regular.otf"
        ))),
    );
    let mut names = vec!["NotoSC".to_owned()];
    if let Some((bytes, index)) = system {
        fonts.font_data.insert(
            "System".into(),
            Arc::new(FontData {
                index,
                ..FontData::from_owned(bytes)
            }),
        );
        names.insert(0, "System".into());
    }
    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    proportional.splice(0..0, names.iter().cloned());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .extend(names);
    skin.fonts.install(&mut fonts);
    ctx.set_fonts(fonts);
}

/// Themed panel with a drop shadow. Layout, hover and keyboard
/// behavior still come from egui; only the background is custom painted.
pub struct Card {
    min_height: f32,
    clickable: bool,
}

pub fn card() -> Card {
    Card {
        min_height: 0.0,
        clickable: false,
    }
}

impl Card {
    /// Minimum outer height including the shadow, e.g. to match a neighbouring card.
    pub fn min_height(mut self, height: f32) -> Self {
        self.min_height = height;
        self
    }
    /// Make the whole card a click target with an accent shadow on hover.
    pub fn clickable(mut self) -> Self {
        self.clickable = true;
        self
    }
    /// The card always spans the available width, minus its shadow.
    pub fn show<R>(
        self,
        ui: &mut egui::Ui,
        contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let ctx = ui.ctx().clone();
        let skin = current(&ctx);
        let lift = skin.shadow_offset(&ctx, skin.lift);
        let margin = (f32::from(skin.card_padding) + pixel::unit(&ctx, 2.0)).round();
        // Scroll content can report a width larger than its viewport after a
        // wide child, so stay inside the visible clip rect as well.
        let width = ui
            .available_width()
            .min(ui.clip_rect().right() - ui.cursor().left());
        let background = ui.painter().add(egui::Shape::Noop);
        let inner = egui::Frame::new()
            .inner_margin(margin as i8)
            .outer_margin(egui::Margin {
                left: 0,
                top: 0,
                right: lift.ceil() as i8,
                bottom: lift.ceil() as i8,
            })
            .show(ui, |ui| {
                ui.set_width((width - lift.ceil() - margin * 2.0).max(40.0));
                ui.set_min_height((self.min_height - lift.ceil() - margin * 2.0).max(0.0));
                contents(ui)
            });
        let mut response = inner.response;
        if self.clickable {
            response = response
                .interact(egui::Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
        }
        let rect = egui::Rect::from_min_max(
            response.rect.min,
            response.rect.max - egui::Vec2::splat(lift.ceil()),
        );
        let shadow = if self.clickable && (response.hovered() || response.has_focus()) {
            skin.accent.main
        } else {
            skin.shadow
        };
        ui.painter().set(
            background,
            skin.panel(
                &ctx,
                rect,
                skin.paper,
                skin.outline,
                Some((shadow, skin.lift)),
            ),
        );
        egui::InnerResponse::new(inner.inner, response)
    }
}

/// Page button that sinks onto its shadow while pressed.
pub fn pixel_button(
    ui: &mut egui::Ui,
    text: &str,
    icon: Option<&pixel::Icon>,
    selected: bool,
    size: egui::Vec2,
) -> egui::Response {
    push_button(
        ui,
        text,
        icon.map(PackIcon::Pixel).as_ref(),
        selected,
        size,
        false,
        true,
    )
}

/// Pixel push button for the dark navigation frame.
pub fn nav_button(
    ui: &mut egui::Ui,
    text: &str,
    icon: &PackIcon<'_>,
    selected: bool,
    size: egui::Vec2,
) -> egui::Response {
    push_button(ui, text, Some(icon), selected, size, true, true)
}

/// Pixel push button showing only a centered icon; `label` names it for
/// assistive technology and the hover tooltip.
pub fn icon_button(
    ui: &mut egui::Ui,
    icon: &pixel::Icon,
    label: &str,
    size: egui::Vec2,
    night: bool,
) -> egui::Response {
    push_button(
        ui,
        label,
        Some(&PackIcon::Pixel(icon)),
        false,
        size,
        night,
        false,
    )
    .on_hover_text(label)
}

pub fn expand_button(ui: &mut egui::Ui, label: &str, size: egui::Vec2) -> egui::Response {
    let skin = current(ui.ctx());
    push_button(
        ui,
        label,
        Some(&skin.icons["expand"]),
        false,
        size,
        true,
        false,
    )
    .on_hover_text(label)
}

fn push_button(
    ui: &mut egui::Ui,
    text: &str,
    icon: Option<&PackIcon<'_>>,
    selected: bool,
    size: egui::Vec2,
    night: bool,
    show_text: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, selected, text));
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let ctx = ui.ctx().clone();
    let skin = current(&ctx);
    let depth = skin.lift.min(3.0);
    let lift = skin.shadow_offset(&ctx, depth);
    let pressed = response.is_pointer_button_down_on();
    let face = egui::Rect::from_min_max(rect.min, rect.max - egui::Vec2::splat(lift)).translate(
        if pressed {
            vec2(if skin.radius == 0 { lift } else { 0.0 }, lift)
        } else {
            egui::Vec2::ZERO
        },
    );
    let hovered = response.hovered() || response.has_focus();
    let (fill, shadow, outline, ink) = match (night, selected, hovered) {
        (false, true, _) => (
            skin.primary.main,
            skin.outline,
            skin.outline,
            skin.on_primary,
        ),
        (true, true, _) => (
            skin.primary.main,
            skin.accent.main,
            skin.on_primary,
            skin.on_primary,
        ),
        (false, false, true) => (skin.primary.soft, skin.accent.main, skin.outline, skin.ink),
        (false, false, false) => (skin.paper, skin.shadow, skin.outline, skin.ink),
        (true, false, true) => (
            skin.rail_hover,
            skin.accent.main,
            skin.rail_edge,
            skin.rail_text,
        ),
        (true, false, false) => (
            skin.rail_panel,
            skin.rail_shadow,
            skin.rail_edge,
            skin.rail_text,
        ),
    };
    let painter = ui.painter();
    painter.add(skin.panel(
        &ctx,
        face,
        fill,
        outline,
        (!pressed).then_some((shadow, depth)),
    ));
    let mut label_left = None;
    if let Some(icon) = icon {
        let unit = if show_text {
            pixel::unit(&ctx, 2.0)
        } else {
            let ppp = ctx.pixels_per_point();
            let fit = (face.size().min_elem() * ppp / 9.0).floor().max(1.0) / ppp;
            pixel::unit(&ctx, (size.min_elem() / 16.0).max(1.5)).min(fit)
        };
        let left = if show_text {
            face.left() + 14.0
        } else {
            face.center().x - 4.5 * unit
        };
        let origin = pixel::snap(&ctx, egui::pos2(left, face.center().y - 4.5 * unit));
        let accent = match (selected, night) {
            (true, _) => skin.paper,
            (false, true) => skin.primary.main,
            (false, false) => skin.accent.main,
        };
        icon.paint(painter, origin, unit, ink, accent);
        label_left = Some(origin.x + 9.0 * unit + 12.0);
    }
    if show_text {
        let mut font = egui::TextStyle::Button.resolve(ui.style());
        if night {
            font.size = skin.fonts.nav_size as f32;
        }
        let mut galley = painter.layout_no_wrap(text.to_owned(), font.clone(), ink);
        let free = face.right() - 6.0 - label_left.unwrap_or(face.left() + 6.0);
        let scale =
            (free / galley.size().x.max(1.0)).min((face.height() - 2.0) / galley.size().y.max(1.0));
        if scale < 1.0 {
            font.size = (font.size * scale).max(1.0);
            galley = painter.layout_no_wrap(text.to_owned(), font, ink);
        }
        let x = label_left.unwrap_or_else(|| face.center().x - galley.size().x / 2.0);
        painter.galley(
            egui::pos2(x, face.center().y - galley.size().y / 2.0),
            galley,
            ink,
        );
    }
    if response.has_focus() {
        painter.rect_stroke(
            face.expand(3.0),
            skin.radius,
            Stroke::new(2.0, skin.secondary.main),
            egui::StrokeKind::Outside,
        );
    }
    response
}

/// Compact selectable chip sized to its label.
pub fn chip(ui: &mut egui::Ui, text: &str, selected: bool) -> egui::Response {
    let width = ui
        .painter()
        .layout_no_wrap(
            text.to_owned(),
            egui::TextStyle::Button.resolve(ui.style()),
            current(ui.ctx()).ink,
        )
        .size()
        .x;
    pixel_button(ui, text, None, selected, vec2(width + 26.0, 30.0))
}

pub fn lerp(from: Color32, to: Color32, t: f32) -> Color32 {
    let channel = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    Color32::from_rgb(
        channel(from.r(), to.r()),
        channel(from.g(), to.g()),
        channel(from.b(), to.b()),
    )
}

impl Theme {
    /// Keep the shadow well below the value's brightness on a dark background.
    pub fn value_shadow(&self, color: Color32) -> Color32 {
        if self.dark {
            lerp(self.rail, color, 0.36)
        } else {
            color
        }
    }

    /// Heat tiles and their legend use the same range, with room for the text on top.
    pub fn core_fill(&self, usage: f64) -> Color32 {
        let t = (usage / 100.0).clamp(0.0, 1.0) as f32;
        let (tone, intensity) = if t < 0.6 {
            (self.primary, t / 0.6)
        } else {
            (self.accent, (t - 0.6) / 0.4)
        };
        lerp(tone.soft, tone.main, intensity * self.heat_intensity)
    }

    pub fn fps_color(&self, fps: f64, normal: Color32) -> Color32 {
        if fps < 30.0 {
            self.error
        } else if fps < 50.0 {
            self.warm
        } else {
            normal
        }
    }

    pub fn level_color(&self, percent: f64, normal: Color32) -> Color32 {
        if percent >= 90.0 {
            self.error
        } else if percent >= 75.0 {
            self.warm
        } else {
            normal
        }
    }
}

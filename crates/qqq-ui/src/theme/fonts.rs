//! Resolve pack fonts once, then use the same faces for text measurement and painting.
use super::{options::Title, packs};
use crate::{Page, pixel};
use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, TextStyle, Ui, vec2,
};
use serde::Deserialize;
use skrifa::{
    FontRef, MetadataProvider,
    outline::OutlineGlyphFormat,
    raw::{ReadError, TableProvider, types::NameId},
};
use std::{collections::BTreeMap, path::Path, sync::Arc};

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct FontConfig {
    ui_file: Option<String>,
    mono_file: Option<String>,
    heading_font: Option<String>,
    section_font: Option<String>,
    value_font: Option<String>,
    kicker_font: Option<String>,
    axis_font: Option<String>,
    body_size: Option<u8>,
    heading_size: Option<u8>,
    section_size: Option<u8>,
    value_size: Option<u8>,
    kicker_size: Option<u8>,
    axis_size: Option<u8>,
    detail_size: Option<u8>,
    label_size: Option<u8>,
    small_size: Option<u8>,
    mono_size: Option<u8>,
    nav_size: Option<u8>,
    bubble_size: Option<u8>,
    value_shadow: Option<bool>,
}

pub struct Fonts {
    pub base: Arc<Typography>,
    pages: BTreeMap<String, Arc<Typography>>,
    pub title: FontFamily,
    pub nav_size: u8,
    pub bubble_size: u8,
    files: BTreeMap<String, Arc<FontData>>,
}

pub struct Typography {
    pub body: FontId,
    pub heading: FontId,
    pub section: FontId,
    pub label: FontId,
    pub detail: FontId,
    pub small: FontId,
    pub axis: FontId,
    pub mono: FontId,
    pub value: DisplayFont,
    pub kicker: DisplayFont,
    pub value_shadow: bool,
}

impl Typography {
    pub fn apply(&self, style: &mut egui::Style) {
        for (role, font) in [
            (TextStyle::Body, &self.body),
            (TextStyle::Button, &self.body),
            (TextStyle::Heading, &self.heading),
            (TextStyle::Small, &self.small),
            (TextStyle::Monospace, &self.mono),
        ] {
            style.text_styles.insert(role, font.clone());
        }
    }

    pub fn dialog(&self) -> FontId {
        FontId::new(self.section.size + 2.0, self.heading.family.clone())
    }
}

const PAGE_FONTS: &str = "qqq.page-fonts";
const TOOLS: [&str; 4] = ["screenshots", "clipboard", "notes", "commands"];

/// The central panel and its modal use a local style. Other viewports keep their own style.
pub fn for_ui(ui: &Ui) -> Arc<Typography> {
    if let Some(fonts) = ui
        .stack()
        .iter()
        .find_map(|s| s.tags().get_downcast::<Arc<Typography>>(PAGE_FONTS))
    {
        return Arc::clone(fonts);
    }
    Arc::clone(&super::current(ui.ctx()).fonts.base)
}

impl Fonts {
    pub fn custom(&self) -> bool {
        !self.files.is_empty()
    }

    pub fn scope<R>(&self, ui: &mut Ui, page: &str, draw: impl FnOnce(&mut Ui) -> R) -> R {
        let Some(fonts) = self.pages.get(page) else {
            return draw(ui);
        };
        let info = egui::UiStackInfo::default().with_tag_value(PAGE_FONTS, Arc::clone(fonts));
        ui.scope_builder(egui::UiBuilder::new().ui_stack_info(info), |ui| {
            fonts.apply(ui.style_mut());
            draw(ui)
        })
        .inner
    }

    pub fn modal<R>(
        &self,
        ctx: &egui::Context,
        id: &str,
        page: &str,
        draw: impl FnOnce(&mut Ui) -> R,
    ) -> egui::ModalResponse<R> {
        let page = if TOOLS.contains(&page) && !self.pages.contains_key(page) {
            "tools"
        } else {
            page
        };
        egui::Modal::new(egui::Id::new(id)).show(ctx, |ui| self.scope(ui, page, draw))
    }

    pub fn capture(&self) -> qqq_domain::CaptureFont<'_> {
        let font = &self.named("capture").body;
        let face = || {
            let FontFamily::Name(name) = &font.family else {
                return None;
            };
            let data = self.files.get(name.as_ref())?.font.as_ref();
            let names = FontRef::new(data).ok()?.name().ok()?;
            let family = names
                .name_record()
                .iter()
                .filter(|r| r.is_unicode() && r.name_id() == NameId::FAMILY_NAME)
                .min_by_key(|r| r.language_id() != 0x0409)?
                .string(names.string_data())
                .ok()?
                .chars()
                .collect::<String>();
            (!family.is_empty() && !family.contains('\0')).then_some((family, data))
        };
        qqq_domain::CaptureFont {
            size: font.size,
            face: face(),
        }
    }

    pub fn named(&self, page: &str) -> &Typography {
        self.pages.get(page).unwrap_or(&self.base)
    }

    pub(super) fn load(
        root: Option<&Path>,
        title: &Title,
        defaults: FontConfig,
        pages: BTreeMap<String, FontConfig>,
    ) -> Result<Self, String> {
        title.validate()?;
        let mut files = FontFiles {
            root,
            data: BTreeMap::new(),
            total: 0,
        };
        let base = Arc::new(
            FontConfig::resolve(&[&defaults], &mut files).map_err(|e| format!("fonts.{e}"))?,
        );
        let title = match title.font.as_str() {
            "pixel" | "ui" => base.body.family.clone(),
            "mono" => base.mono.family.clone(),
            file => files.load(file).map_err(|e| format!("title.font: {e}"))?,
        };
        let mut styles = BTreeMap::new();
        for (key, config) in &pages {
            if !Page::ALL.iter().any(|p| p.key() == key.as_str())
                && !TOOLS.contains(&key.as_str())
                && !matches!(key.as_str(), "note" | "dock" | "capture")
            {
                return Err(format!("page_fonts.{key}: unknown page"));
            }
            if config.nav_size.is_some() || config.bubble_size.is_some() {
                return Err(format!(
                    "page_fonts.{key}: nav_size and bubble_size belong in [fonts]"
                ));
            }
            let mut layers = vec![config];
            if TOOLS.contains(&key.as_str())
                && let Some(tools) = pages.get("tools")
            {
                layers.push(tools);
            }
            layers.push(&defaults);
            let style = FontConfig::resolve(&layers, &mut files)
                .map_err(|e| format!("page_fonts.{key}.{e}"))?;
            styles.insert(key.clone(), Arc::new(style));
        }
        Ok(Self {
            base,
            pages: styles,
            title,
            nav_size: checked("fonts.nav_size", defaults.nav_size.unwrap_or(14), 11, 18)?,
            bubble_size: checked(
                "fonts.bubble_size",
                defaults.bubble_size.unwrap_or(12),
                10,
                16,
            )?,
            files: files.data,
        })
    }

    pub(super) fn install(&self, fonts: &mut FontDefinitions) {
        let fallback = fonts.families[&FontFamily::Proportional].clone();
        for (name, data) in &self.files {
            fonts.font_data.insert(name.clone(), Arc::clone(data));
            let mut family = fallback.clone();
            family.insert(0, name.clone());
            fonts
                .families
                .insert(FontFamily::Name(name.as_str().into()), family);
        }
        // Widgets which explicitly request a built-in family also use the pack's global faces.
        for (family, face) in [
            (FontFamily::Proportional, &self.base.body),
            (FontFamily::Monospace, &self.base.mono),
        ] {
            if let FontFamily::Name(name) = &face.family {
                fonts
                    .families
                    .entry(family)
                    .or_default()
                    .insert(0, name.to_string());
            }
        }
    }
}

struct FontFiles<'a> {
    root: Option<&'a Path>,
    data: BTreeMap<String, Arc<FontData>>,
    total: usize,
}

/// The renderer looks up characters before drawing their outlines. A truncated
/// font with an intact character map can thus hide the fallback font entirely.
fn validate_font(bytes: &[u8]) -> Result<(), ReadError> {
    let face = FontRef::new(bytes)?;
    for table in face.table_directory().table_records() {
        if u64::from(table.offset()) + u64::from(table.length()) > bytes.len() as u64 {
            return Err(ReadError::OutOfBounds);
        }
    }
    let glyphs = usize::from(face.maxp()?.num_glyphs());
    let metrics = face.hmtx()?;
    let widths = metrics.h_metrics().len();
    if widths == 0 || widths > glyphs || widths + metrics.left_side_bearings().len() < glyphs {
        return Err(ReadError::MalformedData("incomplete horizontal metrics"));
    }
    if face.head()?.units_per_em() == 0 || !face.charmap().has_map() {
        return Err(ReadError::MalformedData(
            "invalid font scale or character map",
        ));
    }
    // Use the same TrueType/CFF/CFF2 outline reader as egui.
    let format = face
        .outline_glyphs()
        .format()
        .ok_or(ReadError::MalformedData("missing glyph outlines"))?;
    if format == OutlineGlyphFormat::Glyf {
        let offsets = face.loca(None)?;
        let end = offsets.get_raw(glyphs).ok_or(ReadError::OutOfBounds)?;
        if end == 0
            || end as usize > face.glyf()?.offset_data().len()
            || !offsets.all_offsets_are_ascending()
        {
            return Err(ReadError::MalformedData("invalid glyph offsets"));
        }
    }
    Ok(())
}

impl FontFiles<'_> {
    fn load(&mut self, file: &str) -> Result<FontFamily, String> {
        let name = format!("pack/{file}");
        if !self.data.contains_key(&name) {
            let lower = file.to_ascii_lowercase();
            if !lower.ends_with(".ttf") && !lower.ends_with(".otf") {
                return Err(format!("{file}: expected a TTF or OTF file"));
            }
            let bytes = packs::asset(self.root, "fonts", file, 32 * 1024 * 1024)?;
            self.total += bytes.len();
            if self.total > 64 * 1024 * 1024 {
                return Err("maximum 64 MiB of fonts per theme".into());
            }
            validate_font(&bytes).map_err(|err| format!("fonts/{file}: {err}"))?;
            self.data
                .insert(name.clone(), Arc::new(FontData::from_owned(bytes)));
        }
        Ok(FontFamily::Name(name.into()))
    }
}

fn checked(key: &str, value: u8, min: u8, max: u8) -> Result<u8, String> {
    if (min..=max).contains(&value) {
        Ok(value)
    } else {
        Err(format!("{key}: {min}..{max}"))
    }
}

impl FontConfig {
    /// Layers are ordered from the most specific tool or page to the global theme.
    fn resolve(layers: &[&Self], files: &mut FontFiles<'_>) -> Result<Typography, String> {
        let source = |field: fn(&Self) -> &Option<String>| {
            layers.iter().find_map(|config| field(config).as_deref())
        };
        let ui_file = source(|c| &c.ui_file);
        let mono_file = source(|c| &c.mono_file);
        let ui = ui_file
            .map(|f| files.load(f))
            .transpose()
            .map_err(|e| format!("ui_file: {e}"))?
            .unwrap_or(FontFamily::Proportional);
        let mono = mono_file
            .map(|f| files.load(f))
            .transpose()
            .map_err(|e| format!("mono_file: {e}"))?
            .unwrap_or(FontFamily::Monospace);
        let mut family = |key: &str, file: &str| match file {
            "ui" => Ok(ui.clone()),
            "mono" => Ok(mono.clone()),
            _ => files.load(file).map_err(|e| format!("{key}: {e}")),
        };
        let size = |key, field: fn(&Self) -> Option<u8>, fallback, min, max| {
            let value = layers.iter().find_map(|c| field(c)).unwrap_or(fallback);
            checked(key, value, min, max).map(f32::from)
        };
        let body = size("body_size", |c| c.body_size, 14, 11, 18)? as u8;
        let heading = source(|c| &c.heading_font).unwrap_or("ui");
        let section = source(|c| &c.section_font).unwrap_or("ui");
        let axis = source(|c| &c.axis_font).unwrap_or("ui");
        let display_default = if ui_file.is_some() { "ui" } else { "pixel" };
        let value = source(|c| &c.value_font).unwrap_or(display_default);
        let kicker = source(|c| &c.kicker_font).unwrap_or(display_default);
        let heading = FontId::new(
            size("heading_size", |c| c.heading_size, 22, 16, 30)?,
            family("heading_font", heading)?,
        );
        let section = FontId::new(
            size("section_size", |c| c.section_size, body, 11, 20)?,
            family("section_font", section)?,
        );
        let axis = FontId::new(
            size("axis_size", |c| c.axis_size, body, 9, 18)?,
            family("axis_font", axis)?,
        );
        let mut display = |key, name, size| -> Result<DisplayFont, String> {
            let pixel = name == "pixel";
            let face = if pixel {
                ui.clone()
            } else {
                family(key, name)?
            };
            Ok(DisplayFont {
                pixel,
                font: FontId::new(size, face),
            })
        };
        Ok(Typography {
            body: FontId::new(body as f32, ui.clone()),
            heading,
            section,
            axis,
            label: FontId::new(
                size("label_size", |c| c.label_size, body - 1, 10, 17)?,
                ui.clone(),
            ),
            detail: FontId::new(
                size("detail_size", |c| c.detail_size, (body - 2).max(10), 10, 16)?,
                ui.clone(),
            ),
            small: FontId::new(
                size("small_size", |c| c.small_size, (body - 3).max(9), 9, 15)?,
                ui.clone(),
            ),
            mono: FontId::new(
                size("mono_size", |c| c.mono_size, body - 1, 10, 18)?,
                mono.clone(),
            ),
            value: display(
                "value_font",
                value,
                size("value_size", |c| c.value_size, 21, 12, 36)?,
            )?,
            kicker: display(
                "kicker_font",
                kicker,
                size("kicker_size", |c| c.kicker_size, 11, 9, 18)?,
            )?,
            value_shadow: layers.iter().find_map(|c| c.value_shadow).unwrap_or(true),
        })
    }
}

#[derive(Clone)]
pub struct DisplayFont {
    pub font: FontId,
    pub pixel: bool,
}

/// Size and paint are bound to one layout so labels, tiles and gauges agree at any DPI.
pub enum DisplayText<'a> {
    Pixel(&'a str, f32),
    Outline(Arc<egui::Galley>),
}

impl DisplayFont {
    pub fn layout<'a>(
        &self,
        ui: &Ui,
        text: &'a str,
        template: &str,
        size: f32,
        bounds: egui::Vec2,
        ink: Color32,
    ) -> DisplayText<'a> {
        if self.pixel && pixel::supports(text) && pixel::supports(template) {
            let width = pixel::text_size(text, 1.0)
                .x
                .max(pixel::text_size(template, 1.0).x);
            let ppp = ui.ctx().pixels_per_point();
            let fit = (bounds.x / width.max(1.0)).min(bounds.y / 7.0);
            let unit = pixel::unit(ui.ctx(), size / 7.0).min((fit * ppp).floor() / ppp);
            if unit > 0.0 {
                return DisplayText::Pixel(text, unit);
            }
        }
        let layout = |s: &str, size| {
            ui.painter().layout_no_wrap(
                s.to_owned(),
                FontId::new(size, self.font.family.clone()),
                ink,
            )
        };
        let mut galley = layout(text, size);
        let mut measured = galley.size();
        if !template.is_empty() && text != template {
            measured = measured.max(layout(template, size).size());
        }
        let scale = (bounds.x / measured.x.max(1.0)).min(bounds.y / measured.y.max(1.0));
        if scale < 1.0 {
            galley = layout(text, (size * scale).max(1.0));
        }
        DisplayText::Outline(galley)
    }

    pub fn label(
        &self,
        ui: &mut Ui,
        text: &str,
        template: &str,
        ink: Color32,
        shadow: Option<Color32>,
    ) -> egui::Response {
        let line = self.layout(
            ui,
            text,
            template,
            self.font.size,
            vec2(ui.available_width(), f32::INFINITY),
            ink,
        );
        let offset = if shadow.is_some() { line.shadow() } else { 0.0 };
        let (rect, response) =
            ui.allocate_exact_size(line.size() + vec2(0.0, offset), egui::Sense::hover());
        let mut shapes = Vec::new();
        line.paint(&mut shapes, pixel::snap(ui.ctx(), rect.min), ink, shadow);
        ui.painter().extend(shapes);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, text));
        response
    }
}

impl DisplayText<'_> {
    pub fn size(&self) -> egui::Vec2 {
        match self {
            Self::Pixel(text, unit) => pixel::text_size(text, *unit),
            Self::Outline(galley) => galley.size(),
        }
    }

    pub fn shadow(&self) -> f32 {
        match self {
            Self::Pixel(_, unit) => *unit,
            Self::Outline(_) => 1.5,
        }
    }

    pub fn paint(
        &self,
        shapes: &mut Vec<egui::Shape>,
        pos: egui::Pos2,
        ink: Color32,
        shadow: Option<Color32>,
    ) {
        let mut draw = |at, color| match self {
            Self::Pixel(text, unit) => pixel::text_shapes(shapes, at, text, *unit, color),
            Self::Outline(galley) => shapes.push(egui::Shape::galley_with_override_text_color(
                at,
                Arc::clone(galley),
                color,
            )),
        };
        if let Some(color) = shadow {
            draw(pos + vec2(0.0, self.shadow()), color);
        }
        draw(pos, ink);
    }
}

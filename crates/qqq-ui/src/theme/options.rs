//! Optional presentation settings, validated before a theme is published.
use super::{Texture, packs};
use crate::pixel;
use eframe::egui::{self, Color32};
use qqq_engine::Language;
use serde::Deserialize;
use std::{collections::BTreeMap, path::Path};

#[derive(Clone, Copy, Deserialize)]
#[serde(try_from = "String")]
pub struct Rgb(pub Color32);

impl TryFrom<String> for Rgb {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let rgb = value
            .strip_prefix('#')
            .filter(|digits| digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()))
            .and_then(|digits| u32::from_str_radix(digits, 16).ok())
            .ok_or("expected #RRGGBB")?;
        let [_, r, g, b] = rgb.to_be_bytes();
        Ok(Self(Color32::from_rgb(r, g, b)))
    }
}

#[derive(Default, Deserialize)]
pub struct Speech(BTreeMap<String, BTreeMap<String, String>>);

impl Speech {
    pub(super) fn validate(&self) -> Result<(), String> {
        for (lang, lines) in &self.0 {
            if !matches!(lang.as_str(), "zh" | "en" | "ja" | "default") {
                return Err(format!("speech.{lang}: expected zh, en, ja or default"));
            }
            for (key, line) in lines {
                let field = format!("speech.{lang}.{key}");
                if !matches!(
                    key.as_str(),
                    "waiting"
                        | "trouble"
                        | "cpu_hot"
                        | "memory_full"
                        | "busy"
                        | "relaxed"
                        | "calm"
                        | "caption"
                        | "hover"
                ) {
                    return Err(format!("{field}: unknown message"));
                }
                if line.trim().is_empty()
                    || line.chars().count() > 256
                    || line
                        .chars()
                        .any(|c| c.is_control() && (c != '\n' || key == "caption"))
                {
                    return Err(format!(
                        "{field}: expected 1..256 characters, single line for caption"
                    ));
                }
                let rest = line
                    .replace("{cpu}", "")
                    .replace("{memory}", "")
                    .replace("{name}", "");
                if rest.contains(['{', '}']) {
                    return Err(format!("{field}: expected {{cpu}}, {{memory}} or {{name}}"));
                }
            }
        }
        Ok(())
    }

    pub fn render(
        &self,
        lang: Language,
        key: &str,
        name: &str,
        cpu: Option<f64>,
        memory: Option<f64>,
    ) -> Option<String> {
        let locale = match lang {
            Language::Chinese => "zh",
            Language::English => "en",
            Language::Japanese => "ja",
        };
        let find = |locale: &str| self.0.get(locale)?.get(key);
        let line = find(locale).or_else(|| find("default"))?;
        let mut text = line.clone();
        for (key, value) in [("{cpu}", cpu), ("{memory}", memory)] {
            if text.contains(key) {
                let number = value.map_or_else(|| "—".into(), |n| format!("{n:.0}"));
                text = text.replace(key, &number);
            }
        }
        if text.contains("{name}") {
            text = text.replace("{name}", name);
        }
        Some(text)
    }
}

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Title {
    pub text: String,
    pub subtitle: String,
    pub tagline: Option<String>,
    pub window: Option<String>,
    pub font: String,
    pub size: u8,
    pub subtitle_size: u8,
    pub show_motif: bool,
    pub motif_size: Option<u8>,
    pub shadow: bool,
    pub color: Option<Rgb>,
    pub subtitle_color: Option<Rgb>,
    pub shadow_color: Option<Rgb>,
}

impl Default for Title {
    fn default() -> Self {
        Self {
            text: "QQQ".into(),
            subtitle: "MONITOR".into(),
            tagline: None,
            window: None,
            font: "pixel".into(),
            size: 28,
            subtitle_size: 14,
            show_motif: true,
            motif_size: None,
            shadow: true,
            color: None,
            subtitle_color: None,
            shadow_color: None,
        }
    }
}

impl Title {
    pub(super) fn validate(&self) -> Result<(), String> {
        for (key, text) in [
            ("text", Some(&self.text)),
            ("subtitle", Some(&self.subtitle)),
            ("tagline", self.tagline.as_ref()),
            ("window", self.window.as_ref()),
        ] {
            if text.is_some_and(|text| {
                text.chars().count() > 64
                    || text.chars().any(char::is_control)
                    || (matches!(key, "text" | "window") && text.trim().is_empty())
            }) {
                return Err(format!(
                    "title.{key}: expected one line up to 64 characters"
                ));
            }
        }
        for (key, size, min, max) in [
            ("title.size", Some(self.size), 12, 36),
            ("title.subtitle_size", Some(self.subtitle_size), 10, 20),
            ("title.motif_size", self.motif_size, 9, 36),
        ] {
            if size.is_some_and(|size| !(min..=max).contains(&size)) {
                return Err(format!("{key}: {min}..{max}"));
            }
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
pub(super) enum IconSource {
    Name(String),
    Grid(Box<[String; 9]>),
}

pub enum PackIcon<'a> {
    Grid(Box<[String; 9]>),
    Pixel(&'a pixel::Icon),
    Png(Texture),
}

impl PackIcon<'_> {
    pub fn paint(
        &self,
        painter: &egui::Painter,
        origin: egui::Pos2,
        unit: f32,
        ink: Color32,
        accent: Color32,
    ) {
        let mut shapes = Vec::new();
        match self {
            Self::Pixel(icon) => pixel::icon_shapes(&mut shapes, origin, unit, icon, ink, accent),
            Self::Grid(rows) => pixel::icon_shapes(&mut shapes, origin, unit, rows, ink, accent),
            Self::Png(image) => {
                let texture =
                    image.load(painter.ctx(), "theme-icon", egui::TextureOptions::NEAREST);
                painter.image(
                    texture.id(),
                    egui::Rect::from_min_size(origin, egui::Vec2::splat(9.0 * unit)),
                    egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
                return;
            }
        }
        painter.extend(shapes);
    }
}

pub(super) fn icons(
    root: Option<&Path>,
    mut entries: BTreeMap<String, IconSource>,
    motif: &'static pixel::Icon,
) -> Result<BTreeMap<&'static str, PackIcon<'static>>, String> {
    use pixel::*;
    let mut icons = BTreeMap::new();
    for (key, default) in [
        ("overview", &ICON_STAR),
        ("cpu", &ICON_CPU),
        ("memory", &ICON_MEMORY),
        ("gpu", &ICON_GPU),
        ("frames", &ICON_FRAMES),
        ("disk", &ICON_DISK),
        ("network", &ICON_NETWORK),
        ("processes", &ICON_PROCESS),
        ("remote", &ICON_REMOTE),
        ("alerts", &ICON_BELL),
        ("tools", &ICON_TOOLS),
        ("settings", &ICON_GEAR),
        ("logo", motif),
        ("tagline", &ICON_HEART),
        ("expand", &ICON_EXPAND),
        ("vram", &ICON_MEMORY),
    ] {
        let icon = match entries.remove(key) {
            None => PackIcon::Pixel(default),
            Some(IconSource::Grid(rows)) => {
                if rows.iter().any(|row| {
                    row.len() != 9 || !row.bytes().all(|b| matches!(b, b'.' | b'#' | b'o'))
                }) {
                    return Err(format!(
                        "icons.{key}: expected 9 rows of 9 pixels (., #, o)"
                    ));
                }
                PackIcon::Grid(rows)
            }
            Some(IconSource::Name(file)) if file.to_ascii_lowercase().ends_with(".png") => {
                let bytes = packs::asset(root, "icons", &file, 1024 * 1024)?;
                let image = packs::png(&bytes, &file, 512)?;
                if image.width() != image.height() {
                    return Err(format!("icons/{file}: expected a square PNG"));
                }
                PackIcon::Png(Texture::new(&image.into_rgba8()))
            }
            Some(IconSource::Name(name)) => PackIcon::Pixel(match name.as_str() {
                "star" => &ICON_STAR,
                "heart" => &ICON_HEART,
                "flower" => &ICON_FLOWER,
                "sparkle" => &ICON_SPARKLE,
                "cpu" => &ICON_CPU,
                "memory" => &ICON_MEMORY,
                "gpu" => &ICON_GPU,
                "frames" => &ICON_FRAMES,
                "disk" => &ICON_DISK,
                "network" => &ICON_NETWORK,
                "process" => &ICON_PROCESS,
                "remote" => &ICON_REMOTE,
                "bell" => &ICON_BELL,
                "tools" => &ICON_TOOLS,
                "gear" => &ICON_GEAR,
                "clock" => &ICON_CLOCK,
                "expand" => &ICON_EXPAND,
                "camera" => &ICON_CAMERA,
                "clipboard" => &ICON_CLIPBOARD,
                "note" => &ICON_NOTE,
                "terminal" => &ICON_TERMINAL,
                "pen" => &ICON_PEN,
                "eye" => &ICON_EYE,
                "list" => &ICON_LIST,
                "check" => &ICON_CHECK,
                _ => return Err(format!("icons.{key}: unknown icon {name}")),
            }),
        };
        icons.insert(key, icon);
    }
    if let Some(key) = entries.keys().next() {
        return Err(format!("icons.{key}: unknown slot"));
    }
    Ok(icons)
}

#[derive(Clone, Copy, Default, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum BarStyle {
    #[default]
    Segments,
    Solid,
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SideStyle {
    Dial,
    Arc,
    Bar,
}

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DockStyle {
    pub top: BarStyle,
    pub side: SideStyle,
    pub segments: Option<u8>,
    pub thickness: Option<u8>,
    pub show_icons: bool,
    pub shadow: bool,
    pub background: Option<Rgb>,
    pub border: Option<Rgb>,
    pub background_transparency: u8,
    pub border_transparency: u8,
    pub text: Option<Rgb>,
    pub label: Option<Rgb>,
    pub track: Option<Rgb>,
    pub separator: Option<Rgb>,
    pub cpu: Option<Rgb>,
    pub memory: Option<Rgb>,
    pub gpu: Option<Rgb>,
    pub vram: Option<Rgb>,
    pub fps: Option<Rgb>,
}

impl Default for DockStyle {
    fn default() -> Self {
        Self {
            top: BarStyle::Segments,
            side: SideStyle::Dial,
            segments: None,
            thickness: None,
            show_icons: true,
            shadow: true,
            background: None,
            border: None,
            background_transparency: 0,
            border_transparency: 0,
            text: None,
            label: None,
            track: None,
            separator: None,
            cpu: None,
            memory: None,
            gpu: None,
            vram: None,
            fps: None,
        }
    }
}

impl DockStyle {
    pub(super) fn validate(&self) -> Result<(), String> {
        if self.segments.is_some_and(|n| !(5..=24).contains(&n)) {
            return Err("dock.segments: 5..24".into());
        }
        if self.thickness.is_some_and(|n| !(2..=6).contains(&n)) {
            return Err("dock.thickness: 2..6".into());
        }
        if self.background_transparency > 100 {
            return Err("dock.background_transparency: 0..100".into());
        }
        if self.border_transparency > 100 {
            return Err("dock.border_transparency: 0..100".into());
        }
        Ok(())
    }
}

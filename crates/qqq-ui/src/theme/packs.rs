//! A theme's directory name is its persistent key. Load a complete snapshot before
//! publishing it, including decoded images, so a bad edit cannot mix two palettes.

use super::{
    BUST_SIZE, Texture, Theme, Tone,
    fonts::{FontConfig, Fonts},
    options::{self, DockStyle, Rgb, Speech, Title},
};
use crate::pixel;
use eframe::egui::{self, Color32};
use image::{DynamicImage, ImageFormat, ImageReader, RgbaImage, imageops};
use qqq_engine::DEFAULT_THEME;
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Cursor, Read},
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
};

const MAX_MANIFEST: u64 = 64 * 1024;
const MAX_PNG: u64 = 16 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    name: String,
    name_zh: Option<String>,
    name_ja: Option<String>,
    mascot: String,
    #[serde(default)]
    title: Title,
    #[serde(default)]
    fonts: FontConfig,
    #[serde(default)]
    page_fonts: BTreeMap<String, FontConfig>,
    #[serde(default)]
    speech: Speech,
    #[serde(default)]
    icons: BTreeMap<String, options::IconSource>,
    #[serde(default)]
    dock: DockStyle,
    style: Style,
    colors: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Style {
    dark: bool,
    radius: u8,
    lift: f32,
    motif: String,
    card_padding: u8,
}

fn color(colors: &mut BTreeMap<String, String>, key: &str) -> Result<Color32, String> {
    let value = colors
        .remove(key)
        .ok_or_else(|| format!("colors.{key}: missing"))?;
    Rgb::try_from(value)
        .map(|rgb| rgb.0)
        .map_err(|e| format!("colors.{key}: {e}"))
}

fn tone(colors: &mut BTreeMap<String, String>, key: &str) -> Result<Tone, String> {
    Ok(Tone::new(
        color(colors, key)?,
        color(colors, &format!("{key}_soft"))?,
    ))
}

pub(super) fn png(bytes: &[u8], file: &str, max_side: u32) -> Result<DynamicImage, String> {
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(max_side);
    limits.max_image_height = Some(max_side);
    limits.max_alloc = Some(128 * 1024 * 1024);
    let mut reader = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png);
    reader.limits(limits);
    reader.decode().map_err(|error| format!("{file}: {error}"))
}

fn portrait(image: &DynamicImage) -> Texture {
    let [width, height] = BUST_SIZE.map(|v| v as u32);
    let resized = image
        .resize(width, height, imageops::FilterType::Triangle)
        .into_rgba8();
    let mut sprite = RgbaImage::new(width, height);
    let x = (width - resized.width()) / 2;
    imageops::replace(
        &mut sprite,
        &resized,
        x.into(),
        (height - resized.height()).into(),
    );
    Texture::new(&sprite)
}

fn read_file(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(io::Error::other("expected a regular file"));
    }
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(limit + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(io::Error::other(format!("maximum {limit} bytes")));
    }
    Ok(bytes)
}

// Only direct, regular files inside an asset directory belonging to this pack.
pub(super) fn asset(
    root: Option<&Path>,
    folder: &str,
    file: &str,
    limit: u64,
) -> Result<Vec<u8>, String> {
    if file.contains(['/', '\\', ':'])
        || file.chars().any(char::is_control)
        || Path::new(file).file_name().and_then(|s| s.to_str()) != Some(file)
    {
        return Err(format!("{folder}/{file}: expected a file name"));
    }
    let dir = root
        .ok_or("external assets need a pack directory")?
        .join(folder);
    if !fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) {
        return Err(format!(
            "{folder}/{file}: expected a local {folder} directory"
        ));
    }
    read_file(&dir.join(file), limit).map_err(|e| format!("{folder}/{file}: {e}"))
}

impl Theme {
    fn parse(
        root: Option<&Path>,
        id: &str,
        text: &str,
        sheet: &[u8],
        about: Option<&[u8]>,
    ) -> Result<Self, String> {
        let Manifest {
            name,
            name_zh,
            name_ja,
            mascot,
            title,
            fonts,
            page_fonts,
            speech,
            icons,
            dock,
            style,
            mut colors,
        } = toml::from_str(text.trim_start_matches('\u{feff}'))
            .map_err(|e| format!("theme.toml: {e}"))?;
        for (key, value) in [
            ("name", Some(&name)),
            ("name_zh", name_zh.as_ref()),
            ("name_ja", name_ja.as_ref()),
            ("mascot", Some(&mascot)),
        ] {
            if value.is_some_and(|v| {
                v.trim().is_empty() || v.chars().count() > 64 || v.chars().any(char::is_control)
            }) {
                return Err(format!("{key}: expected 1..64 characters on one line"));
            }
        }
        if style.radius > 32 {
            return Err("style.radius: 0..32".into());
        }
        if !(0.0..=8.0).contains(&style.lift) {
            return Err("style.lift: 0..8".into());
        }
        if !(4..=24).contains(&style.card_padding) {
            return Err("style.card_padding: 4..24".into());
        }
        let motif = match style.motif.as_str() {
            "sparkle" => &pixel::ICON_SPARKLE,
            "star" => &pixel::ICON_STAR,
            "flower" => &pixel::ICON_FLOWER,
            "heart" => &pixel::ICON_HEART,
            _ => return Err("style.motif: sparkle / star / flower / heart".into()),
        };

        speech.validate()?;
        dock.validate()?;
        let fonts = Fonts::load(root, &title, fonts, page_fonts)?;
        let icons = options::icons(root, icons, motif)?;
        let sheet = png(sheet, "mascot.png", 4096)?;
        if !sheet.width().is_multiple_of(3) || !sheet.height().is_multiple_of(2) {
            return Err("mascot.png: expected 3 columns × 2 rows".into());
        }
        let (w, h) = (sheet.width() / 3, sheet.height() / 2);
        let cell = |n: u32| sheet.crop_imm(n % 3 * w, n / 3 * h, w, h);
        let sprites = std::array::from_fn(|i| portrait(&cell(i as u32)));
        let artwork = match about {
            Some(bytes) => png(bytes, "about.png", 4096)?,
            None => cell(3),
        };
        let artwork = if artwork.width().max(artwork.height()) > 512 {
            artwork.thumbnail(512, 512)
        } else {
            artwork
        };
        let artwork = Texture::new(&artwork.into_rgba8());
        let theme = Self {
            id: id.to_owned(),
            name,
            name_zh,
            name_ja,
            mascot,
            title,
            fonts,
            speech,
            icons,
            dock,
            sprites,
            artwork,
            backdrop_texture: Default::default(),
            band_texture: Default::default(),
            dark: style.dark,
            radius: style.radius,
            lift: style.lift,
            card_padding: style.card_padding,
            motif,
            page: color(&mut colors, "page")?,
            pattern: color(&mut colors, "pattern")?,
            paper: color(&mut colors, "paper")?,
            well: color(&mut colors, "well")?,
            ink: color(&mut colors, "ink")?,
            muted: color(&mut colors, "muted")?,
            outline: color(&mut colors, "outline")?,
            line: color(&mut colors, "line")?,
            shadow: color(&mut colors, "shadow")?,
            on_primary: color(&mut colors, "on_primary")?,
            primary: tone(&mut colors, "primary")?,
            accent: tone(&mut colors, "accent")?,
            highlight: tone(&mut colors, "highlight")?,
            secondary: tone(&mut colors, "secondary")?,
            warm: color(&mut colors, "warm")?,
            good: color(&mut colors, "good")?,
            warning: color(&mut colors, "warning")?,
            error: color(&mut colors, "error")?,
            rail: color(&mut colors, "rail")?,
            rail_panel: color(&mut colors, "rail_panel")?,
            rail_hover: color(&mut colors, "rail_hover")?,
            rail_edge: color(&mut colors, "rail_edge")?,
            rail_shadow: color(&mut colors, "rail_shadow")?,
            rail_text: color(&mut colors, "rail_text")?,
            rail_muted: color(&mut colors, "rail_muted")?,
            band: color(&mut colors, "band")?,
            band_dot: color(&mut colors, "band_dot")?,
            mark: color(&mut colors, "mark")?,
            code: color(&mut colors, "code")?,
            link: color(&mut colors, "link")?,
        };
        if let Some(key) = colors.keys().next() {
            return Err(format!("colors.{key}: unknown color"));
        }
        Ok(theme)
    }

    /// A self-contained emergency copy, used when the external Mint pack is absent.
    pub(crate) fn fallback() -> Self {
        Self::parse(
            None,
            DEFAULT_THEME,
            include_str!("../../assets/fallback/theme.toml"),
            include_bytes!("../../assets/fallback/mascot.png"),
            None,
        )
        .expect("bundled Mint pack is valid")
    }

    fn read(path: &Path, id: &str) -> Result<Self, String> {
        let read = |name: &str, limit| read_file(&path.join(name), limit);
        let config = read("theme.toml", MAX_MANIFEST).map_err(|e| format!("theme.toml: {e}"))?;
        let text = std::str::from_utf8(&config).map_err(|e| format!("theme.toml: {e}"))?;
        let sheet = read("mascot.png", MAX_PNG).map_err(|e| format!("mascot.png: {e}"))?;
        let about = match read("about.png", MAX_PNG) {
            Ok(bytes) => Some(bytes),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("about.png: {e}")),
        };
        Self::parse(Some(path), id, text, &sheet, about.as_deref())
    }
}

#[derive(Default)]
struct Catalog {
    items: Vec<Arc<Theme>>,
    errors: Vec<String>,
}

impl Catalog {
    fn read(root: &Path, active: Option<&Arc<Theme>>) -> Self {
        let mut catalog = Self::default();
        let entries = match fs::read_dir(root) {
            Ok(entries) => Some(entries),
            Err(e) => {
                catalog.errors.push(format!("{}: {e}", root.display()));
                None
            }
        };
        for entry in entries.into_iter().flatten() {
            let entry = match entry {
                Ok(entry) => entry,
                Err(e) => {
                    catalog.errors.push(e.to_string());
                    continue;
                }
            };
            if !entry.file_type().is_ok_and(|ty| ty.is_dir()) {
                continue;
            }
            let id = entry.file_name().to_string_lossy().into_owned();
            match Theme::read(&entry.path(), &id) {
                Ok(theme) => catalog.items.push(Arc::new(theme)),
                Err(reason) => {
                    catalog.errors.push(format!("{id} / {reason}"));
                    if let Some(previous) = active.filter(|theme| theme.id == id) {
                        catalog.items.push(Arc::clone(previous));
                    }
                }
            }
        }
        if !catalog.items.iter().any(|p| p.id == DEFAULT_THEME) {
            catalog.items.push(Arc::new(Theme::fallback()));
        }
        catalog
            .items
            .sort_by(|a, b| (a.id != DEFAULT_THEME, &a.id).cmp(&(b.id != DEFAULT_THEME, &b.id)));
        catalog
    }
}

/// A catalog belongs to a single desktop and its egui context.
pub struct ThemePacks {
    pub(crate) root: PathBuf,
    catalog: Catalog,
    pending: Option<mpsc::Receiver<Catalog>>,
}

impl ThemePacks {
    pub fn default_directory() -> PathBuf {
        let exe = std::env::current_exe().unwrap_or_default();
        let dir = exe.parent().unwrap_or(Path::new("."));
        let local = dir.join("themes");
        // Cargo places the executable under <workspace>/target/[triple]/<profile>.
        if !local.exists()
            && let Some(target) = dir.ancestors().find(|p| p.ends_with("target"))
            && let Some(workspace) = target.parent()
            && workspace.join("Cargo.toml").is_file()
        {
            return workspace.join("themes");
        }
        local
    }

    pub fn load(root: PathBuf) -> Self {
        Self {
            catalog: Catalog::read(&root, None),
            root,
            pending: None,
        }
    }

    pub fn contains(&self, id: &str) -> bool {
        self.catalog.items.iter().any(|theme| theme.id == id)
    }

    pub(crate) fn items(&self) -> &[Arc<Theme>] {
        &self.catalog.items
    }
    pub fn errors(&self) -> &[String] {
        &self.catalog.errors
    }
    pub(crate) fn loading(&self) -> bool {
        self.pending.is_some()
    }

    pub(crate) fn resolve(&self, id: &str) -> &Arc<Theme> {
        self.items()
            .iter()
            .find(|p| p.id == id)
            .unwrap_or(&self.items()[0])
    }

    pub(crate) fn reload(&mut self, ctx: &egui::Context) {
        if self.loading() {
            return;
        }
        let root = self.root.clone();
        let active = super::current(ctx);
        let ctx = ctx.clone();
        let (tx, rx) = mpsc::channel();
        match std::thread::Builder::new()
            .name("themes".into())
            .spawn(move || {
                let _ = tx.send(Catalog::read(&root, Some(&active)));
                ctx.request_repaint_of(egui::ViewportId::ROOT);
            }) {
            Ok(_) => self.pending = Some(rx),
            Err(e) => self.catalog.errors.push(e.to_string()),
        }
    }

    pub(crate) fn poll(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.pending else { return };
        match rx.try_recv() {
            Ok(catalog) => self.catalog = catalog,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(e) => self.catalog.errors.push(e.to_string()),
        }
        self.pending = None;
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn refresh(packs: &mut ThemePacks, ctx: &egui::Context) {
        packs.reload(ctx);
        let start = Instant::now();
        while packs.loading() {
            assert!(start.elapsed() < Duration::from_secs(10));
            packs.poll(ctx);
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn page_fonts_inherit_without_leaking_between_scopes() {
        let template = include_str!("../../assets/fallback/theme.toml");
        let text = format!(
            r#"{template}
[fonts]
value_font = "ui"
body_size = 15
heading_size = 24
[page_fonts.overview]
body_size = 16
value_font = "mono"
value_size = 32
axis_size = 12
[page_fonts.cpu]
value_font = "pixel"
[page_fonts.note]
body_size = 17
mono_size = 14
[page_fonts.tools]
detail_size = 11
mono_size = 12
[page_fonts.commands]
mono_size = 16
"#
        );
        let custom = Arc::new(
            Theme::parse(
                None,
                "test",
                &text,
                include_bytes!("../../assets/fallback/mascot.png"),
                None,
            )
            .unwrap(),
        );
        let ctx = egui::Context::default();
        super::super::install_fonts(&ctx, &custom, None);
        super::super::apply(&ctx, &custom, false);
        ctx.run_ui(egui::RawInput::default(), |ui| {
            let global = super::super::typefaces(ui);
            assert!(!global.value.pixel);
            custom.fonts.scope(ui, "overview", |ui| {
                ui.vertical(|ui| {
                    let fonts = super::super::typefaces(ui);
                    assert_eq!(egui::TextStyle::Button.resolve(ui.style()).size, 16.0);
                    assert_eq!(fonts.heading, global.heading);
                    assert_eq!(fonts.detail.size, 14.0);
                    assert_eq!(fonts.axis.size, 12.0);
                    assert_eq!(fonts.value.font, egui::FontId::monospace(32.0));
                    let line = fonts.value.layout(
                        ui,
                        "103.5 MiB/s",
                        "999.9 MiB/s",
                        32.0,
                        egui::vec2(95.0, 22.0),
                        custom.ink,
                    );
                    assert!(
                        line.size().x <= 96.0 && line.size().y <= 23.0,
                        "{:?}",
                        line.size()
                    );
                });
            });
            custom.fonts.scope(ui, "cpu", |ui| {
                assert!(super::super::typefaces(ui).value.pixel);
                assert_eq!(egui::TextStyle::Body.resolve(ui.style()), global.body);
            });
            custom.fonts.scope(ui, "tools", |ui| {
                custom.fonts.scope(ui, "commands", |ui| {
                    let fonts = super::super::typefaces(ui);
                    assert_eq!(fonts.mono.size, 16.0);
                    assert_eq!(fonts.detail.size, 11.0);
                    assert_eq!(fonts.heading, global.heading);
                });
            });
            assert!(Arc::ptr_eq(&global, &super::super::typefaces(ui)));
            let (job, _) = crate::markdown::highlight("Hello `font`", &custom);
            assert!(job.sections.iter().any(|s| s.format.font_id.size == 17.0));
            assert!(
                job.sections
                    .iter()
                    .any(|s| s.format.font_id == egui::FontId::monospace(14.0))
            );
        })
        .textures_delta
        .clear();
    }

    #[test]
    fn custom_assets_and_translations_reload_as_one_pack() {
        use qqq_engine::Language::{Chinese, English, Japanese};
        let root = std::env::temp_dir().join(format!("qqq-pack-assets-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let folder = root.join("ocean");
        fs::create_dir_all(folder.join("icons")).unwrap();
        fs::create_dir(folder.join("fonts")).unwrap();
        let config = folder.join("theme.toml");
        let icon = folder.join("icons/star.png");
        let font = folder.join("fonts/标题.otf");
        let template = include_str!("../../assets/fallback/theme.toml");
        let options = r#"
[title]
font = "标题.otf"
text = "夏日"
[fonts]
nav_size = 16
ui_file = "标题.otf"
[icons]
overview = "star.png"
[speech.default]
waiting = "{name} {cpu}/{memory}"
[speech.zh]
waiting = "等待 {name} {memory}"
[dock]
side = "bar"
"#;
        fs::write(&config, format!("{template}\n{options}")).unwrap();
        fs::write(
            folder.join("mascot.png"),
            include_bytes!("../../assets/fallback/mascot.png"),
        )
        .unwrap();
        fs::write(
            &font,
            include_bytes!("../../assets/fonts/NotoSansCJKsc-Regular.otf"),
        )
        .unwrap();
        RgbaImage::from_pixel(9, 9, image::Rgba([12, 34, 56, 255]))
            .save(&icon)
            .unwrap();
        let mut packs = ThemePacks::load(root.clone());
        assert!(packs.errors().is_empty(), "{:?}", packs.errors());
        let custom = Arc::clone(packs.resolve("ocean"));
        let (family, data) = custom.fonts.capture().face.unwrap();
        assert!(!family.is_empty() && !data.is_empty());
        let line = |language, key| custom.speech.render(language, key, "Sky", None, Some(75.6));
        assert_eq!(line(Chinese, "waiting").as_deref(), Some("等待 Sky 76"));
        assert_eq!(line(Japanese, "waiting").as_deref(), Some("Sky —/76"));
        assert_eq!(line(English, "calm"), None);
        assert!(custom.dock.side == options::SideStyle::Bar);
        let options::PackIcon::Png(texture) = &custom.icons["overview"] else {
            panic!("expected PNG")
        };
        assert_eq!(texture.pixels[(4, 4)].to_array(), [12, 34, 56, 255]);
        let ctx = egui::Context::default();
        super::super::install_fonts(&ctx, &custom, None);
        super::super::apply(&ctx, &custom, false);
        ctx.run_ui(egui::RawInput::default(), |ui| {
            custom.brand(ui);
            assert_eq!(custom.fonts.base.body.family, custom.fonts.title);
            assert!(!custom.fonts.base.value.pixel);
        })
        .textures_delta
        .clear();

        fs::write(&font, b"partial").unwrap();
        refresh(&mut packs, &ctx);
        assert!(Arc::ptr_eq(&custom, packs.resolve("ocean")));
        assert!(packs.errors()[0].contains("标题.otf"));
        for (entry, field) in [
            ("[icons]\ncpu = '../star.png'", "file name"),
            ("[icons]\ncpu = 'C:\\\\other.png'", "file name"),
            ("[speech.zh]\ncalm = '{cp}'", "speech.zh.calm"),
            ("[dock]\nsegments = 0", "dock.segments"),
            (
                "[page_fonts.overview]\nvalue_size = 255",
                "page_fonts.overview.value_size",
            ),
            ("[page_fonts.unknown]\nbody_size = 14", "page_fonts.unknown"),
            ("[page_fonts.cpu]\naxis_font = '../escape.ttf'", "file name"),
        ] {
            fs::write(&config, format!("{template}\n{entry}")).unwrap();
            refresh(&mut packs, &ctx);
            assert!(Arc::ptr_eq(&custom, packs.resolve("ocean")));
            assert!(packs.errors()[0].contains(field), "{:?}", packs.errors());
        }
        fs::write(&config, template).unwrap();
        refresh(&mut packs, &ctx);
        let plain = packs.resolve("ocean");
        assert!(packs.errors().is_empty());
        assert!(!plain.fonts.custom());
        assert!(matches!(
            plain.icons["overview"],
            options::PackIcon::Pixel(_)
        ));
        super::super::install_fonts(&ctx, plain, None);
        super::super::apply(&ctx, plain, false);
        ctx.run_ui(egui::RawInput::default(), |ui| plain.brand(ui))
            .textures_delta
            .clear();
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn live_pack_edits_replace_the_style_and_images_together() {
        let root = std::env::temp_dir().join(format!("qqq-theme-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let ctx = egui::Context::default();
        let mut packs = ThemePacks::load(root.clone());
        super::super::apply(&ctx, packs.resolve(DEFAULT_THEME), false);
        let id = "星空";
        let folder = root.join(id);
        fs::create_dir(&folder).unwrap();
        let file = folder.join("theme.toml");
        let sprite = folder.join("mascot.png");
        let template = include_str!("../../assets/fallback/theme.toml");
        fs::write(&file, template).unwrap();
        fs::write(&sprite, include_bytes!("../../assets/fallback/mascot.png")).unwrap();
        refresh(&mut packs, &ctx);
        assert!(packs.errors().is_empty());
        let original = Arc::clone(packs.resolve(id));
        assert_eq!(original.id, id);
        super::super::apply(&ctx, &original, false);
        let before = crate::mascot::preview(&ctx, &original).id();

        // A partially saved sheet must keep the active bundle intact.
        let edited = template
            .replace("#22B8CF", "#123456")
            .replace("radius = 0", "radius = 14");
        fs::write(&file, &edited).unwrap();
        fs::write(&sprite, b"invalid").unwrap();
        refresh(&mut packs, &ctx);
        assert!(Arc::ptr_eq(&original, packs.resolve(id)));
        assert!(packs.errors()[0].contains("mascot.png"));

        let solid = image::Rgba([11, 22, 33, 255]);
        RgbaImage::from_pixel(30, 20, solid).save(&sprite).unwrap();
        refresh(&mut packs, &ctx);
        let updated = packs.resolve(id);
        assert!(packs.errors().is_empty());
        assert_eq!(updated.primary.main, Color32::from_rgb(0x12, 0x34, 0x56));
        assert_eq!(updated.radius, 14);
        assert_eq!(updated.sprites[3].pixels[(46, 39)].to_array(), solid.0);
        assert_ne!(before, crate::mascot::preview(&ctx, updated).id());
        super::super::apply(&ctx, updated, true);
        let updated = Arc::clone(updated);
        fs::write(&file, edited.replace("#123456", "bad")).unwrap();
        refresh(&mut packs, &ctx);
        assert!(Arc::ptr_eq(&updated, packs.resolve(id)));
        assert!(packs.errors()[0].contains("colors.primary"));

        fs::remove_file(sprite).unwrap();
        fs::remove_file(file).unwrap();
        fs::remove_dir(folder).unwrap();
        refresh(&mut packs, &ctx);
        assert!(!packs.contains(id));
        assert_eq!(packs.resolve(id).id, DEFAULT_THEME);
        fs::remove_dir(root).unwrap();
    }
}

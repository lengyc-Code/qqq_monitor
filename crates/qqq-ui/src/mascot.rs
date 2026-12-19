//! A theme-specific portrait and a speech bubble summarize the current readings.

use crate::{i18n, pixel, theme};
use eframe::egui::{self, Color32, FontId, Rect, Vec2, pos2, vec2};
use qqq_domain::SampleState;
use qqq_engine::MonitorView;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mood {
    Waiting,
    Relaxed,
    Calm,
    Busy,
    Overloaded,
    Trouble,
}

impl Mood {
    /// Shared order of the six expressions in each preset.
    fn illustration(self) -> usize {
        match self {
            Self::Relaxed => 1,
            Self::Trouble => 2,
            Self::Busy => 3,
            Self::Calm => 4,
            Self::Overloaded => 5,
            Self::Waiting => 6,
        }
    }
}

/// Bust sprite texture of a mood, uploaded on first use and kept in the context.
/// Filter downscaled portraits and preserve square pixels when enlarging small sprites.
fn texture(ctx: &egui::Context, skin: &theme::Theme, mood: Mood) -> egui::TextureHandle {
    let n = mood.illustration();
    let options = egui::TextureOptions {
        minification: egui::TextureFilter::Linear,
        ..egui::TextureOptions::NEAREST
    };
    skin.sprites[n - 1].load(ctx, &skin.mascot, options).clone()
}

/// Preview for the theme picker, independent of the live readings.
pub fn preview(ctx: &egui::Context, skin: &theme::Theme) -> egui::TextureHandle {
    texture(ctx, skin, Mood::Calm)
}

struct Dialogue {
    mood: Mood,
    speech: String,
    caption: String,
    hover: String,
}

/// Use the same snapshot for the portrait, live placeholders and translated defaults.
fn assess(view: &MonitorView, skin: &theme::Theme) -> Dialogue {
    let language = i18n::language();
    let t = i18n::strings(language);
    let ready = |device: &str| {
        view.reading(device, "usage")
            .filter(|r| r.effective_state(view.now) == SampleState::Ready)
            .and_then(|r| r.value)
    };
    let (cpu, memory) = (ready("cpu"), ready("memory"));
    let line = |key| skin.speech.render(language, key, &skin.mascot, cpu, memory);
    let (mood, speech) = match (cpu, memory) {
        (None, _) | (_, None) => (
            Mood::Waiting,
            line("waiting").unwrap_or_else(|| t.mascot_waiting.into()),
        ),
        _ if !view.diagnostics.collector_errors.is_empty() => (
            Mood::Trouble,
            line("trouble").unwrap_or_else(|| t.mascot_trouble.into()),
        ),
        (Some(c), _) if c >= 85.0 => (
            Mood::Overloaded,
            line("cpu_hot").unwrap_or_else(|| (t.mascot_cpu_hot)(c)),
        ),
        (_, Some(m)) if m >= 90.0 => (
            Mood::Overloaded,
            line("memory_full").unwrap_or_else(|| (t.mascot_memory_full)(m)),
        ),
        (Some(c), Some(m)) if c >= 50.0 || m >= 75.0 => (
            Mood::Busy,
            line("busy").unwrap_or_else(|| (t.mascot_busy)(c, m)),
        ),
        (Some(c), _) if c < 15.0 => (
            Mood::Relaxed,
            line("relaxed").unwrap_or_else(|| (t.mascot_relaxed)(c)),
        ),
        (Some(c), Some(m)) => (
            Mood::Calm,
            line("calm").unwrap_or_else(|| (t.mascot_calm)(c, m)),
        ),
    };
    Dialogue {
        mood,
        speech,
        caption: line("caption").unwrap_or_else(|| (t.mascot_name)(&skin.mascot)),
        hover: line("hover").unwrap_or_else(|| t.mascot_hover.into()),
    }
}

/// Character card with a halftone band and the sprite standing on the bottom edge.
/// `bob` moves the sprite down by that much; the frame hides the overflow.
fn paint_card(painter: &egui::Painter, frame: Rect, unit: f32, mood: Mood, bob: f32) {
    let ctx = painter.ctx();
    let skin = theme::current(ctx);
    let frame = pixel::snap_rect(ctx, frame);
    let border = pixel::unit(ctx, 2.0);
    painter.add(skin.panel(
        ctx,
        frame,
        skin.rail_panel,
        skin.rail_edge,
        Some((skin.rail_shadow, skin.lift.min(3.0))),
    ));
    let inner = frame.shrink(border);
    let band = pixel::snap_rect(
        ctx,
        Rect::from_x_y_ranges(
            inner.x_range(),
            inner.top() + inner.height() * 0.36..=inner.top() + inner.height() * 0.64,
        ),
    );
    skin.paint_band(painter, band);
    let [width, height] = theme::BUST_SIZE;
    let size = vec2(width as f32, height as f32) * unit;
    let origin = pixel::snap(
        ctx,
        pos2(
            inner.center().x - size.x / 2.0,
            inner.bottom() - size.y + bob,
        ),
    );
    painter
        .with_clip_rect(inner.intersect(painter.clip_rect()))
        .image(
            texture(ctx, &skin, mood).id(),
            Rect::from_min_size(origin, size),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
}

/// Outer size of the character card around a sprite drawn at `unit` per sprite pixel.
fn card_size(ctx: &egui::Context, unit: f32) -> Vec2 {
    let border = pixel::unit(ctx, 2.0);
    let [width, height] = theme::BUST_SIZE;
    vec2(width as f32, height as f32) * unit + vec2(border * 2.0 + 8.0, border * 2.0 + 6.0)
}

/// Height of the sidebar card around a bubble of `text_height`.
fn card_height(ctx: &egui::Context, text_height: f32, caption: &FontId) -> f32 {
    let unit = pixel::unit(ctx, 2.0);
    let bubble = text_height + (BUBBLE_PADDING + unit) * 2.0;
    let card = card_size(ctx, pixel::unit(ctx, 1.0));
    let name_height = ctx.fonts_mut(|fonts| fonts.row_height(caption)).max(16.0);
    bubble + 3.0 * unit + 4.0 + card.y + 6.0 + name_height
}

/// Room the sidebar keeps below the navigation for the card with a two-line bubble.
pub fn room(ui: &egui::Ui) -> f32 {
    let skin = theme::current(ui.ctx());
    let lines = ui.painter().layout_no_wrap(
        "M\nM".into(),
        FontId::proportional(skin.fonts.bubble_size as f32),
        skin.ink,
    );
    card_height(ui.ctx(), lines.size().y, &skin.fonts.base.small) + CARD_GAP
}

const BUBBLE_PADDING: f32 = 8.0;
/// Least space left between the navigation and the card.
const CARD_GAP: f32 = 12.0;

/// Speech bubble, character card and name tag pinned to the bottom of the
/// sidebar. Skipped when the window is too short to fit them below the navigation.
pub fn show(ui: &mut egui::Ui, view: &MonitorView, animate: bool) {
    let ctx = ui.ctx().clone();
    let skin = theme::current(&ctx);
    let Dialogue {
        mood,
        speech,
        caption,
        hover,
    } = assess(view, &skin);
    let unit = pixel::unit(&ctx, 2.0);
    let sprite_unit = pixel::unit(&ctx, 1.0);
    let width = ui.available_width();
    let padding = BUBBLE_PADDING;
    let mut job = egui::text::LayoutJob::simple(
        speech.clone(),
        FontId::proportional(skin.fonts.bubble_size as f32),
        skin.ink,
        width - (padding + unit) * 2.0,
    );
    job.wrap.max_rows = 2;
    let galley = ui.painter().layout_job(job);
    let bubble_height = galley.size().y + (padding + unit) * 2.0;
    let card = card_size(&ctx, sprite_unit);
    let height = card_height(&ctx, galley.size().y, &skin.fonts.base.small);
    let available = ui.available_rect_before_wrap();
    if available.height() < height + CARD_GAP {
        return;
    }
    let rect = Rect::from_min_size(
        pos2(available.left(), available.bottom() - height),
        vec2(width, height),
    );
    let response = ui.allocate_rect(rect, egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &speech));
    response.on_hover_text(if galley.elided {
        format!("{speech}\n{hover}")
    } else {
        hover
    });

    // Bob once per second, driven by a scheduled repaint instead of a continuous
    // frame loop.
    let time = ctx.input(|i| i.time);
    let bob = if animate && (time as u64).is_multiple_of(2) {
        sprite_unit
    } else {
        0.0
    };
    if animate {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(
            (1.0 - time.fract()).max(0.02),
        ));
    }

    let mut shapes = Vec::new();
    let bubble = pixel::snap_rect(
        &ctx,
        Rect::from_min_size(rect.min, vec2(width, bubble_height)),
    );
    shapes.push(skin.panel(
        &ctx,
        bubble,
        skin.paper,
        skin.outline,
        Some((skin.primary.main, skin.lift.min(3.0))),
    ));
    // Tail pointing at the mascot, overwriting the bubble's bottom border.
    let tail = ["KWWWWK", ".KWWK.", "..KK.."];
    pixel::sprite(
        &mut shapes,
        pixel::snap(
            &ctx,
            pos2(bubble.center().x - 3.0 * unit, bubble.bottom() - unit),
        ),
        unit,
        [6, 3],
        |x, y| match tail[y].as_bytes()[x] {
            b'K' => Some(skin.outline),
            b'W' => Some(skin.paper),
            _ => None,
        },
    );
    let painter = ui.painter();
    painter.extend(shapes);
    painter.galley(
        bubble.min + vec2(padding + unit, padding + unit),
        galley,
        skin.ink,
    );
    let frame = Rect::from_min_size(
        pos2(
            rect.center().x - card.x / 2.0,
            bubble.bottom() + 3.0 * unit + 4.0,
        ),
        card,
    );
    paint_card(painter, frame, sprite_unit, mood, bob);
    painter.text(
        pos2(rect.center().x, rect.bottom()),
        egui::Align2::CENTER_BOTTOM,
        crate::components::fit_end(ui, &caption, skin.fonts.base.small.clone(), width),
        skin.fonts.base.small.clone(),
        skin.rail_muted,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use qqq_engine::Language;

    const BUNDLED_THEMES: [&str; 4] = ["mint", "elyms", "luna", "momo"];

    /// Width of the speech text: the 172-point sidebar less its 30 points of margins, less
    /// the bubble's 2-point border and 8-point padding on both sides.
    const TEXT_WIDTH: f32 = 172.0 - 30.0 - 2.0 * (2.0 + 8.0);

    #[test]
    fn switching_themes_reuses_only_the_matching_portraits() {
        let ctx = egui::Context::default();
        let mut uploaded = std::collections::HashSet::new();
        let packs = theme::ThemePacks::load(
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../themes"),
        );
        for id in BUNDLED_THEMES {
            assert!(packs.contains(id), "{:?}", packs.errors());
        }
        for pack in packs.items() {
            theme::apply(&ctx, pack, false);
            let skin = theme::current(&ctx);
            assert_eq!(skin.id, pack.id);
            assert_eq!(ctx.global_style().visuals.dark_mode, skin.dark);
            assert_eq!(ctx.global_style().visuals.window_fill, skin.paper);
            assert_eq!(ctx.global_style().animation_time, 0.0);
            for mood in [
                Mood::Waiting,
                Mood::Relaxed,
                Mood::Calm,
                Mood::Busy,
                Mood::Overloaded,
                Mood::Trouble,
            ] {
                assert!(uploaded.insert(texture(&ctx, &skin, mood).id()));
            }
        }
        theme::apply(&ctx, packs.resolve("mint"), true);
        assert!(ctx.global_style().animation_time > 0.0);
        assert!(uploaded.contains(&preview(&ctx, &theme::current(&ctx)).id()));
    }

    /// The Japanese interface font the platform layer prefers, where the system has it.
    fn system_font(language: Language) -> Option<(Vec<u8>, u32)> {
        let root = std::env::var_os("SystemRoot")?;
        let path = std::path::Path::new(&root)
            .join("Fonts")
            .join("YuGothM.ttc");
        (language == Language::Japanese)
            .then(|| std::fs::read(path).ok())
            .flatten()
            .map(|bytes| (bytes, 1))
    }

    #[test]
    fn every_speech_line_fits_the_bubble() {
        let mut overflowing = Vec::new();
        let packs = theme::ThemePacks::load(
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../themes"),
        );
        for language in Language::ALL {
            let ctx = egui::Context::default();
            let t = i18n::strings(language);
            for id in BUNDLED_THEMES {
                let skin = packs.resolve(id);
                theme::install_fonts(&ctx, skin, system_font(language));
                // Fonts load on the first pass; its texture upload has no renderer to go to.
                ctx.run_ui(egui::RawInput::default(), |_| {})
                    .textures_delta
                    .clear();
                let samples = [
                    ("waiting", None, None, t.mascot_waiting.to_owned()),
                    (
                        "trouble",
                        Some(100.),
                        Some(100.),
                        t.mascot_trouble.to_owned(),
                    ),
                    ("cpu_hot", Some(100.), Some(100.), (t.mascot_cpu_hot)(100.)),
                    (
                        "memory_full",
                        Some(84.),
                        Some(100.),
                        (t.mascot_memory_full)(100.),
                    ),
                    ("busy", Some(84.), Some(89.), (t.mascot_busy)(84., 89.)),
                    ("relaxed", Some(14.), Some(74.), (t.mascot_relaxed)(14.)),
                    ("calm", Some(49.), Some(74.), (t.mascot_calm)(49., 74.)),
                ];
                for (key, cpu, memory, default) in samples {
                    let speech = skin
                        .speech
                        .render(language, key, &skin.mascot, cpu, memory)
                        .unwrap_or(default);
                    let galley = ctx.fonts_mut(|fonts| {
                        fonts.layout(
                            speech.clone(),
                            FontId::proportional(skin.fonts.bubble_size as f32),
                            skin.ink,
                            TEXT_WIDTH,
                        )
                    });
                    if galley.rows.len() > 2 {
                        overflowing.push(format!("{id} {language:?} {speech:?}"));
                    }
                }
            }
        }
        assert!(overflowing.is_empty(), "{overflowing:#?}");
    }
}

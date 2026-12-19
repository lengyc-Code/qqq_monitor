use super::{super::DesktopApp, tools::hotkey_option};
use crate::{components::*, i18n, mascot, pixel, theme};
use eframe::egui::{self, RichText, vec2};
use qqq_domain::Shortcut;
use qqq_engine::{AppConfig, Language, MonitorCommand, MonitorView, Notice};

/// History budget shown in diagnostics; matches the engine's allocation limit.
const HISTORY_BUDGET: f64 = 16.0 * 1024.0 * 1024.0;
/// Widest history usage bar, in points.
const BAR_WIDTH: f32 = 520.0;
/// Width of the theme artwork on the page, in points.
const ARTWORK_WIDTH: f32 = 200.0;
/// The project's home on GitHub.
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
/// Language, toolkit, platform and license, as under the README title.
const STACK: &str = "Rust 2024 · egui / wgpu (DX12) · Windows x64 · MIT";

/// The settings that take effect with "Apply & save"; every other setting applies at once.
/// Leaving the page drops the changes not applied.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::app) struct SettingsDraft {
    pub sampling_ms: u64,
    pub history_secs: u64,
    pub animations: bool,
    pub edge_docking: bool,
    pub minimize_to_tray: bool,
}

impl SettingsDraft {
    /// The settings as `config` has them.
    pub fn of(config: &AppConfig) -> Self {
        Self {
            sampling_ms: config.sampling_ms,
            history_secs: config.history_secs,
            animations: config.animations,
            edge_docking: config.edge_docking,
            minimize_to_tray: config.minimize_to_tray,
        }
    }

    /// Writes the drafted settings into `config`.
    pub fn apply(self, config: &mut AppConfig) {
        config.sampling_ms = self.sampling_ms;
        config.history_secs = self.history_secs;
        config.animations = self.animations;
        config.edge_docking = self.edge_docking;
        config.minimize_to_tray = self.minimize_to_tray;
    }
}

impl DesktopApp {
    pub(in crate::app) fn settings(&mut self, ui: &mut egui::Ui, view: &MonitorView) {
        // Preferences beside the mascot and version, runtime status underneath.
        if ui.available_width() >= 900.0 {
            ui.columns(2, |uis| {
                let height = self.preferences(&mut uis[0]);
                self.about(&mut uis[1], height);
            });
        } else {
            self.preferences(ui);
            self.about(ui, 0.0);
        }
        self.diagnostics(ui, view);
    }

    /// Returns the card's outer height so a neighbouring card can match it.
    fn preferences(&mut self, ui: &mut egui::Ui) -> f32 {
        let skin = theme::current(ui.ctx());
        let t = i18n::t();
        theme::card()
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 10.0;
                ui.horizontal_wrapped(|ui| {
                    tag(ui, Some(&pixel::ICON_GEAR), t.preferences, skin.accent);
                    ui.label(RichText::new(t.theme).color(skin.muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let loading = self.themes.loading();
                        let reload = if loading {
                            t.theme_loading
                        } else {
                            t.theme_reload
                        };
                        if ui
                            .add_enabled(!loading, egui::Button::new(reload))
                            .clicked()
                        {
                            self.themes.reload(ui.ctx());
                        }
                        let dir = &self.themes.root;
                        if ui
                            .button(t.theme_folder)
                            .on_hover_text(dir.display().to_string())
                            .clicked()
                        {
                            match std::fs::create_dir_all(dir) {
                                Ok(()) => (self.desktop.system.open_path)(dir),
                                Err(e) => self.message = Some(Notice::System(e.to_string())),
                            }
                        }
                    });
                });
                let mut choice = None;
                let count = (ui.available_width() / 140.0).floor().clamp(2.0, 4.0) as usize;
                for row in self.themes.items().chunks(count) {
                    ui.columns(count, |columns| {
                        for (column, pack) in columns.iter_mut().zip(row) {
                            let selected = skin.id == pack.id;
                            if theme_option(column, pack, selected).clicked()
                                && self.active_config.theme != pack.id
                            {
                                choice = Some(pack.id.clone());
                            }
                        }
                    });
                }
                if let Some(id) = choice {
                    self.apply_now(|config| config.theme = id);
                }
                if !self.themes.contains(&self.active_config.theme) {
                    ui.colored_label(skin.warning, (t.theme_missing)(&self.active_config.theme));
                }
                if !self.themes.errors().is_empty() {
                    ui.collapsing(
                        RichText::new(format!(
                            "{} ({})",
                            t.theme_errors,
                            self.themes.errors().len()
                        ))
                        .color(skin.warning),
                        |ui| {
                            for error in self.themes.errors() {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(error)
                                            .font(theme::typefaces(ui).detail.clone()),
                                    )
                                    .wrap(),
                                );
                            }
                        },
                    );
                }
                let width = body_width(
                    ui,
                    &[
                        t.language,
                        t.sampling_interval,
                        t.default_range,
                        t.animations,
                        t.edge_docking,
                        t.minimize_to_tray,
                        t.frame_monitoring,
                        t.tool_screenshots,
                        t.tool_clipboard,
                        t.tool_notes,
                        t.tool_commands,
                        t.autostart,
                    ],
                ) + 8.0;
                // Each row is a label column followed by controls; chips and long texts
                // wrap beside the label rather than under it.
                let row_label = |ui: &mut egui::Ui, text: &str| {
                    ui.add_sized([width, 30.0], egui::Label::new(text));
                };
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    row_label(ui, t.language);
                    ui.horizontal_wrapped(|ui| {
                        let choices = [(None, t.follow_system)]
                            .into_iter()
                            .chain(Language::ALL.map(|l| (Some(l), i18n::native_name(l))));
                        for (language, label) in choices {
                            if theme::chip(ui, label, self.active_config.language == language)
                                .clicked()
                                && self.active_config.language != language
                            {
                                // Applied and saved at once, like the network adapter choice.
                                self.apply_now(|config| config.language = language);
                            }
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    row_label(ui, t.sampling_interval);
                    ui.horizontal_wrapped(|ui| {
                        for ms in [500, 1000, 2000] {
                            let label = (t.seconds)(ms as f64 / 1000.0);
                            if theme::chip(ui, &label, self.draft.sampling_ms == ms).clicked() {
                                self.draft.sampling_ms = ms;
                            }
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    row_label(ui, t.default_range);
                    ui.horizontal_wrapped(|ui| {
                        for (secs, label) in [
                            (60, (t.seconds)(60.0)),
                            (300, (t.minutes)(5)),
                            (900, (t.minutes)(15)),
                        ] {
                            if theme::chip(ui, &label, self.draft.history_secs == secs).clicked() {
                                self.draft.history_secs = secs;
                            }
                        }
                    });
                });
                ui.horizontal(|ui| {
                    row_label(ui, t.animations);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    if ui
                        .checkbox(&mut self.draft.animations, t.animations_option)
                        .changed()
                    {
                        // A preview until the draft is applied or dropped.
                        theme::animations(ui.ctx(), self.draft.animations);
                    }
                });
                ui.horizontal(|ui| {
                    row_label(ui, t.edge_docking);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    ui.checkbox(&mut self.draft.edge_docking, t.edge_docking_option);
                });
                ui.horizontal(|ui| {
                    row_label(ui, t.minimize_to_tray);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    ui.checkbox(&mut self.draft.minimize_to_tray, t.minimize_to_tray_option);
                });
                ui.horizontal(|ui| {
                    row_label(ui, t.frame_monitoring);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    // Applied and saved at once, like the switch on the frames page.
                    let mut on = self.active_config.frame_monitoring;
                    if ui.checkbox(&mut on, t.frame_monitoring_option).changed() {
                        self.set_frame_monitoring(on);
                    }
                });
                // Applied and saved at once, like the switches on the tools page.
                for (shortcut, label) in [
                    (Shortcut::Screenshot, t.tool_screenshots),
                    (Shortcut::Note, t.tool_notes),
                ] {
                    ui.horizontal(|ui| {
                        row_label(ui, label);
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                        let (keys, mut on) = self.active_config.shortcut(shortcut);
                        let option = hotkey_option(shortcut, keys);
                        if ui.checkbox(&mut on, option).changed() {
                            self.apply_now(|config| {
                                if let Some((_, enabled)) = config.shortcut_mut(shortcut) {
                                    *enabled = on;
                                }
                            });
                        }
                    });
                }
                ui.horizontal(|ui| {
                    row_label(ui, t.tool_clipboard);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    let mut on = self.active_config.clipboard_manager;
                    if ui.checkbox(&mut on, t.clip_option).changed() {
                        self.apply_now(|config| config.clipboard_manager = on);
                    }
                });
                ui.horizontal(|ui| {
                    row_label(ui, t.tool_commands);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    let mut on = self.active_config.command_sound;
                    if ui.checkbox(&mut on, t.command_sound_option).changed() {
                        self.apply_now(|config| config.command_sound = on);
                    }
                });
                ui.horizontal(|ui| {
                    row_label(ui, t.autostart);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    ui.vertical(|ui| {
                        // A system setting rather than a preference: it changes at once, and
                        // so does the choice beneath it.
                        let mut enabled = *self
                            .autostart
                            .get_or_insert_with(self.desktop.system.autostart);
                        if ui.checkbox(&mut enabled, t.autostart_option).changed() {
                            match (self.desktop.system.set_autostart)(enabled) {
                                Ok(())
                                    if matches!(
                                        self.message,
                                        Some(Notice::AutostartUnchanged(_))
                                    ) =>
                                {
                                    self.message = None
                                }
                                Ok(()) => {}
                                Err(reason) => {
                                    self.message = Some(Notice::AutostartUnchanged(reason))
                                }
                            }
                            self.autostart = None;
                        }
                        let mut to_tray = self.active_config.autostart_to_tray;
                        if ui
                            .add_enabled(
                                enabled,
                                egui::Checkbox::new(&mut to_tray, t.autostart_to_tray_option),
                            )
                            .changed()
                        {
                            self.apply_now(|config| config.autostart_to_tray = to_tray);
                        }
                    });
                });
                ui.horizontal(|ui| {
                    let width = (body_width(ui, &[t.apply_save]) + 76.0).max(150.0);
                    if theme::pixel_button(
                        ui,
                        t.apply_save,
                        Some(&pixel::ICON_HEART),
                        true,
                        vec2(width, 38.0),
                    )
                    .clicked()
                    {
                        let mut config = self.active_config.clone();
                        self.draft.apply(&mut config);
                        self.range = config.history_secs;
                        self.save_config(config, true);
                    }
                    ui.label(
                        RichText::new(i18n::save_status(&self.view.save_status))
                            .font(theme::typefaces(ui).detail.clone())
                            .color(skin.muted),
                    );
                });
            })
            .response
            .rect
            .height()
    }

    /// The theme artwork above the name, the version, an introduction and a button to the
    /// GitHub page, at least `min_height` tall to match the card beside it.
    fn about(&mut self, ui: &mut egui::Ui, min_height: f32) {
        let skin = theme::current(ui.ctx());
        let t = i18n::t();
        theme::card().min_height(min_height).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            let bottom = ui.min_rect().bottom();
            tag(ui, Some(&pixel::ICON_HEART), t.about, skin.highlight);
            // The content sits in the middle of the room the neighbouring card leaves, by
            // the height it took in the previous pass.
            let id = ui.id().with(("about-content", &skin.id));
            let previous = ui.data(|d| d.get_temp::<f32>(id));
            if let Some(height) = previous {
                ui.add_space(((bottom - ui.cursor().top() - height) / 2.0).max(0.0));
            }
            let top = ui.cursor().top();
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                {
                    let logo =
                        skin.artwork
                            .load(ui.ctx(), &skin.mascot, egui::TextureOptions::LINEAR);
                    let size = logo.size_vec2();
                    let width = ARTWORK_WIDTH.min(ui.available_width());
                    ui.add(egui::Image::from_texture((
                        logo.id(),
                        size * (width / size.x),
                    )));
                }
                let fonts = theme::typefaces(ui);
                fonts.value.label(
                    ui,
                    "QQQ MONITOR",
                    "",
                    skin.accent.main,
                    fonts.value_shadow.then_some(skin.outline),
                );
                fonts.kicker.label(
                    ui,
                    concat!("v", env!("CARGO_PKG_VERSION")),
                    "",
                    skin.muted,
                    None,
                );
                ui.add_space(4.0);
                ui.label(t.about_intro);
                ui.label(
                    RichText::new(STACK)
                        .font(theme::typefaces(ui).detail.clone())
                        .color(skin.muted),
                );
                ui.add_space(4.0);
                let size = vec2(body_width(ui, &[t.about_github]) + 64.0, 34.0);
                if theme::pixel_button(ui, t.about_github, Some(&pixel::ICON_STAR), false, size)
                    .on_hover_text(REPOSITORY)
                    .clicked()
                {
                    // A failure arrives later, as an event.
                    if matches!(self.message, Some(Notice::OpenFailed(_))) {
                        self.message = None;
                    }
                    (self.desktop.system.open_url)(REPOSITORY);
                }
            });
            let height = ui.min_rect().bottom().min(ui.cursor().top()) - top;
            if previous.is_none_or(|p| (p - height).abs() > 0.5) {
                ui.data_mut(|d| d.insert_temp(id, height));
                ui.ctx().request_discard("settings: about card height");
            }
        });
    }

    /// Runtime status across the page's width, with the refresh button on the right.
    fn diagnostics(&mut self, ui: &mut egui::Ui, view: &MonitorView) {
        let skin = theme::current(ui.ctx());
        let t = i18n::t();
        theme::card().show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.horizontal(|ui| {
                tag(
                    ui,
                    Some(&pixel::ICON_CLOCK),
                    t.runtime_status,
                    skin.secondary,
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let size = vec2(
                        (body_width(ui, &[t.refresh_devices]) + 76.0).max(160.0),
                        38.0,
                    );
                    if theme::pixel_button(
                        ui,
                        t.refresh_devices,
                        Some(&pixel::ICON_STAR),
                        false,
                        size,
                    )
                    .clicked()
                    {
                        self.command(MonitorCommand::RefreshInventory);
                    }
                });
            });
            ui.label((t.batches)(
                view.diagnostics.received_batches,
                view.diagnostics.dropped_batches,
            ));
            ui.label((t.history_usage)(&bytes(
                view.diagnostics.history_bytes as f64,
            )));
            let used = view.diagnostics.history_bytes as f64 / HISTORY_BUDGET * 100.0;
            ui.allocate_ui(vec2(ui.available_width().min(BAR_WIDTH), 16.0), |ui| {
                segment_bar(
                    ui,
                    Some(used),
                    skin.level_color(used, skin.secondary.main),
                    16.0,
                );
            });
            if view.diagnostics.collector_errors.is_empty() {
                ui.label(
                    RichText::new(t.collectors_ok)
                        .font(theme::typefaces(ui).detail.clone())
                        .color(skin.good),
                );
            }
            for (source, error) in &view.diagnostics.collector_errors {
                ui.label(
                    RichText::new((t.labeled)(source, &i18n::reason(error)))
                        .font(theme::typefaces(ui).detail.clone())
                        .color(skin.error),
                );
            }
        });
    }
}

/// Show each preset in its own colors even before it is selected.
fn theme_option(ui: &mut egui::Ui, preset: &theme::Theme, selected: bool) -> egui::Response {
    let t = i18n::t();
    let label = preset.name(i18n::language());
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), 76.0), egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, selected, label)
    });
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let outline = if selected {
            preset.primary.main
        } else {
            preset.rail_edge
        };
        let face = rect.shrink(2.0);
        painter.add(preset.panel(ui.ctx(), face, preset.rail_panel, outline, None));
        let portrait = mascot::preview(ui.ctx(), preset);
        let label = fit_end(
            ui,
            label,
            theme::typefaces(ui).detail.clone(),
            (face.width() - 54.0).max(50.0),
        );
        let label_space = label_width(ui, &[&label], theme::typefaces(ui).detail.clone()).max(50.0);
        let width = (face.width() - label_space - 18.0).clamp(32.0, 76.0);
        let center = face.center() - vec2((label_space + 5.0) * 0.5, 0.0);
        let size = portrait.size_vec2() * (width / portrait.size_vec2().x);
        painter.image(
            portrait.id(),
            egui::Rect::from_center_size(center, size),
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
        let text = face.center() + vec2((width + 5.0) * 0.5, -9.0);
        painter.text(
            text,
            egui::Align2::CENTER_CENTER,
            label,
            theme::typefaces(ui).detail.clone(),
            preset.rail_text,
        );
        for (index, tone) in [
            preset.primary,
            preset.accent,
            preset.highlight,
            preset.secondary,
        ]
        .into_iter()
        .enumerate()
        {
            let at = text + vec2((index as f32 - 1.5) * 13.0, 20.0);
            painter.rect_filled(
                egui::Rect::from_center_size(at, vec2(10.0, 10.0)),
                preset.radius.min(5),
                tone.main,
            );
        }
        if selected {
            let mut shapes = Vec::new();
            pixel::icon_shapes(
                &mut shapes,
                face.right_top() + vec2(-15.0, 5.0),
                1.0,
                &pixel::ICON_CHECK,
                preset.primary.main,
                preset.primary.main,
            );
            painter.extend(shapes);
        }
        if selected || response.hovered() || response.has_focus() {
            let active = theme::current(ui.ctx());
            let color = if response.hovered() || response.has_focus() {
                active.secondary.main
            } else {
                active.primary.main
            };
            painter.rect_stroke(
                rect,
                preset.radius,
                egui::Stroke::new(2.0, color),
                egui::StrokeKind::Inside,
            );
        }
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!(
            "{label} · {}\n{}",
            preset.id,
            (t.mascot_name)(&preset.mascot)
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draft_carries_only_its_own_settings() {
        let mut draft = SettingsDraft::of(&AppConfig::default());
        draft.sampling_ms = 2000;
        draft.animations = false;
        let mut config = AppConfig {
            language: Some(Language::Japanese),
            theme: "custom".into(),
            frame_monitoring: true,
            ..AppConfig::default()
        };
        draft.apply(&mut config);
        assert_eq!((config.sampling_ms, config.animations), (2000, false));
        assert_eq!(config.language, Some(Language::Japanese));
        assert_eq!(config.theme, "custom");
        assert!(config.frame_monitoring);
        assert!(SettingsDraft::of(&config) == draft);
    }
}

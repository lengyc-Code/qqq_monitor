use super::{super::DesktopApp, tools::hotkey_option};
use crate::{components::*, i18n, mascot, minibar, pixel, theme};
use eframe::egui::{self, RichText, vec2};
use qqq_domain::Shortcut;
use qqq_engine::{AppConfig, Language, MonitorCommand, MonitorView, Notice, SaveStatus};

/// History budget shown in diagnostics; matches the engine's allocation limit.
const HISTORY_BUDGET: f64 = 16.0 * 1024.0 * 1024.0;
/// Maximum side of the theme artwork in the about card, in points.
const ARTWORK_SIZE: f32 = 112.0;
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
    pub dock_background_transparency: Option<u8>,
    pub dock_border_transparency: Option<u8>,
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
            dock_background_transparency: config.dock_background_transparency,
            dock_border_transparency: config.dock_border_transparency,
            minimize_to_tray: config.minimize_to_tray,
        }
    }

    /// Writes the drafted settings into `config`.
    pub fn apply(self, config: &mut AppConfig) {
        config.sampling_ms = self.sampling_ms;
        config.history_secs = self.history_secs;
        config.animations = self.animations;
        config.edge_docking = self.edge_docking;
        config.dock_background_transparency = self.dock_background_transparency;
        config.dock_border_transparency = self.dock_border_transparency;
        config.minimize_to_tray = self.minimize_to_tray;
    }
}

impl DesktopApp {
    pub(in crate::app) fn settings(&mut self, ui: &mut egui::Ui, view: &MonitorView) {
        let t = i18n::t();
        let width = body_width(
            ui,
            &[
                t.language,
                t.animations,
                t.sampling_interval,
                t.default_range,
                t.frame_monitoring,
                t.edge_docking,
                t.minimize_to_tray,
                t.autostart,
                t.tool_screenshots,
                t.tool_notes,
                t.tool_clipboard,
                t.tool_commands,
            ],
        ) + 4.0;
        ui.spacing_mut().item_spacing.y = theme::SECTION_GAP;
        self.appearance(ui, width);
        // Allow room beside the localized label for three time choices and card padding.
        let columns = columns_for(ui, width + 270.0);
        // On narrow windows the second card follows the first in the same column.
        ui.columns(columns, |uis| {
            self.monitoring(&mut uis[0], width);
            let height = if columns == 2 {
                uis[0].min_size().y
            } else {
                0.0
            };
            self.diagnostics(&mut uis[columns - 1], view, height);
        });
        ui.columns(columns, |uis| {
            self.window_startup(&mut uis[0], width);
            self.tool_settings(&mut uis[columns - 1], width);
        });
        self.minibar_settings(ui, view);
        self.about(ui);
    }

    /// Keep the save status and action visible when the settings scroll.
    pub(in crate::app) fn settings_actions(&mut self, ui: &mut egui::Ui) {
        let skin = theme::current(ui.ctx());
        let t = i18n::t();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let width = (body_width(ui, &[t.apply_save]) + 76.0).max(150.0);
            if theme::pixel_button(
                ui,
                t.apply_save,
                Some(&pixel::ICON_CHECK),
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
            let status = &self.view.save_status;
            let (text, color) = if matches!(status, SaveStatus::Unsaved(_)) {
                (i18n::save_status(status), skin.error)
            } else if self.draft != SettingsDraft::of(&self.active_config) {
                (t.pending_changes.to_owned(), skin.warning)
            } else {
                (i18n::save_status(status), skin.muted)
            };
            ui.add(
                egui::Label::new(
                    RichText::new(text)
                        .font(theme::typefaces(ui).detail.clone())
                        .color(color),
                )
                .truncate(),
            );
        });
    }

    fn appearance(&mut self, ui: &mut egui::Ui, width: f32) {
        let skin = theme::current(ui.ctx());
        let t = i18n::t();
        theme::card().show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.horizontal(|ui| {
                tag(ui, Some(&pixel::ICON_SPARKLE), t.appearance, skin.accent);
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
            let packs = self.themes.items();
            let capacity = (ui.available_width() / 140.0).floor().clamp(2.0, 4.0) as usize;
            // Balance the rows so four packs at three-column width form two pairs.
            let rows = packs.len().div_ceil(capacity).max(1);
            let count = packs.len().div_ceil(rows).max(2);
            for row in packs.chunks(count) {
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
                                    RichText::new(error).font(theme::typefaces(ui).detail.clone()),
                                )
                                .wrap(),
                            );
                        }
                    },
                );
            }
            // The four language choices need more room than a monitoring row.
            let columns = columns_for(ui, width + 360.0);
            ui.columns(columns, |uis| {
                setting_row(&mut uis[0], width, t.language, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let choices = [(None, t.follow_system)]
                            .into_iter()
                            .chain(Language::ALL.map(|l| (Some(l), i18n::native_name(l))));
                        for (language, label) in choices {
                            if theme::chip(ui, label, self.active_config.language == language)
                                .clicked()
                                && self.active_config.language != language
                            {
                                self.apply_now(|config| config.language = language);
                            }
                        }
                    });
                });
                setting_row(&mut uis[columns - 1], width, t.animations, |ui| {
                    if ui
                        .add(theme::switch(
                            &mut self.draft.animations,
                            t.animations_option,
                        ))
                        .changed()
                    {
                        theme::animations(ui.ctx(), self.draft.animations);
                    }
                });
            });
        });
    }

    fn monitoring(&mut self, ui: &mut egui::Ui, width: f32) {
        let skin = theme::current(ui.ctx());
        let t = i18n::t();
        theme::card().show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            tag(ui, Some(&pixel::ICON_FRAMES), t.monitoring, skin.fps);
            setting_row(ui, width, t.sampling_interval, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for ms in [500, 1000, 2000] {
                        let label = (t.seconds)(ms as f64 / 1000.0);
                        if theme::chip(ui, &label, self.draft.sampling_ms == ms).clicked() {
                            self.draft.sampling_ms = ms;
                        }
                    }
                });
            });
            setting_row(ui, width, t.default_range, |ui| {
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
            setting_row(ui, width, t.frame_monitoring, |ui| {
                let mut on = self.active_config.frame_monitoring;
                if ui
                    .add(theme::switch(&mut on, t.frame_monitoring_option))
                    .changed()
                {
                    self.set_frame_monitoring(on);
                }
            });
        });
    }

    fn window_startup(&mut self, ui: &mut egui::Ui, width: f32) {
        let skin = theme::current(ui.ctx());
        let t = i18n::t();
        theme::card().show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            tag(
                ui,
                Some(&pixel::ICON_GEAR),
                t.window_startup,
                skin.highlight,
            );
            setting_row(ui, width, t.edge_docking, |ui| {
                ui.add(theme::switch(
                    &mut self.draft.edge_docking,
                    t.edge_docking_option,
                ));
            });
            setting_row(ui, width, t.minimize_to_tray, |ui| {
                ui.add(theme::switch(
                    &mut self.draft.minimize_to_tray,
                    t.minimize_to_tray_option,
                ));
            });
            setting_row(ui, width, t.autostart, |ui| {
                ui.vertical(|ui| {
                    let mut enabled = *self
                        .autostart
                        .get_or_insert_with(self.desktop.system.autostart);
                    if ui
                        .add(theme::switch(&mut enabled, t.autostart_option))
                        .changed()
                    {
                        match (self.desktop.system.set_autostart)(enabled) {
                            Ok(())
                                if matches!(self.message, Some(Notice::AutostartUnchanged(_))) =>
                            {
                                self.message = None
                            }
                            Ok(()) => {}
                            Err(reason) => self.message = Some(Notice::AutostartUnchanged(reason)),
                        }
                        self.autostart = None;
                    }
                    let mut to_tray = self.active_config.autostart_to_tray;
                    if ui
                        .add_enabled(
                            enabled,
                            theme::switch(&mut to_tray, t.autostart_to_tray_option),
                        )
                        .on_disabled_hover_text(t.autostart_required)
                        .changed()
                    {
                        self.apply_now(|config| config.autostart_to_tray = to_tray);
                    }
                });
            });
        });
    }

    fn minibar_settings(&mut self, ui: &mut egui::Ui, view: &MonitorView) {
        let skin = theme::current(ui.ctx());
        let t = i18n::t();
        let draft = &mut self.draft;
        theme::card().show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 5.0;
            let labels = body_width(ui, &[t.background_transparency])
                + body_width(ui, &[t.border_transparency]);
            let reset = body_width(ui, &[t.follow_theme]) + 24.0;
            // Reserve both numeric editors and the gaps between the six controls.
            let reserved = labels + 2.0 * PERCENT_WIDTH + 5.0 * ui.spacing().item_spacing.x;
            let controls = |ui: &mut egui::Ui, draft: &mut SettingsDraft| {
                ui.spacing_mut().interact_size.y = 26.0;
                ui.spacing_mut().slider_width = ((ui.available_width() - reserved) * 0.5).max(80.0);
                transparency_slider(
                    ui,
                    t.background_transparency,
                    &mut draft.dock_background_transparency,
                    skin.dock.background_transparency,
                );
                transparency_slider(
                    ui,
                    t.border_transparency,
                    &mut draft.dock_border_transparency,
                    skin.dock.border_transparency,
                );
            };
            let mut stacked = false;
            ui.spacing_mut().interact_size.y = 40.0;
            ui.horizontal(|ui| {
                tag(ui, Some(&pixel::ICON_DOCK_TOP), t.minibar, skin.disk_write);
                minibar::preview(
                    ui,
                    view,
                    draft.dock_background_transparency,
                    draft.dock_border_transparency,
                );
                let width = ui.available_width() - reset - ui.spacing().item_spacing.x;
                stacked = width < reserved + 2.0 * 80.0;
                if !stacked {
                    ui.allocate_ui(vec2(width, 30.0), |ui| controls(ui, draft));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().interact_size.y = 28.0;
                    let custom = draft.dock_background_transparency.is_some()
                        || draft.dock_border_transparency.is_some();
                    if ui
                        .add_enabled(custom, egui::Button::new(t.follow_theme))
                        .clicked()
                    {
                        draft.dock_background_transparency = None;
                        draft.dock_border_transparency = None;
                    }
                });
            });
            if stacked {
                ui.spacing_mut().interact_size.y = 28.0;
                ui.horizontal(|ui| controls(ui, draft));
            }
        });
    }

    fn tool_settings(&mut self, ui: &mut egui::Ui, width: f32) {
        let skin = theme::current(ui.ctx());
        let t = i18n::t();
        theme::card().show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            tag(
                ui,
                Some(&pixel::ICON_TOOLS),
                t.tools_page.title,
                skin.primary,
            );
            for (shortcut, label) in [
                (Shortcut::Screenshot, t.tool_screenshots),
                (Shortcut::Note, t.tool_notes),
            ] {
                setting_row(ui, width, label, |ui| {
                    let (keys, mut on) = self.active_config.shortcut(shortcut);
                    if ui
                        .add(theme::switch(&mut on, hotkey_option(shortcut, keys)))
                        .changed()
                    {
                        self.apply_now(|config| {
                            if let Some((_, enabled)) = config.shortcut_mut(shortcut) {
                                *enabled = on;
                            }
                        });
                    }
                });
            }
            setting_row(ui, width, t.tool_clipboard, |ui| {
                let mut on = self.active_config.clipboard_manager;
                if ui.add(theme::switch(&mut on, t.clip_option)).changed() {
                    self.apply_now(|config| config.clipboard_manager = on);
                }
            });
            setting_row(ui, width, t.tool_commands, |ui| {
                let mut on = self.active_config.command_sound;
                if ui
                    .add(theme::switch(&mut on, t.command_sound_option))
                    .changed()
                {
                    self.apply_now(|config| config.command_sound = on);
                }
            });
        });
    }

    fn about(&mut self, ui: &mut egui::Ui) {
        let skin = theme::current(ui.ctx());
        let t = i18n::t();
        theme::card().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                let logo = skin
                    .artwork
                    .load(ui.ctx(), &skin.mascot, egui::TextureOptions::LINEAR);
                let size = logo.size_vec2();
                let scale = ARTWORK_SIZE / size.max_elem();
                ui.add(egui::Image::from_texture((logo.id(), size * scale)));
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = vec2(10.0, 5.0);
                    ui.horizontal_wrapped(|ui| {
                        tag(ui, Some(&pixel::ICON_HEART), t.about, skin.accent);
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
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let size = vec2(body_width(ui, &[t.about_github]) + 62.0, 30.0);
                            if theme::pixel_button(
                                ui,
                                t.about_github,
                                Some(&pixel::ICON_STAR),
                                false,
                                size,
                            )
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
                    });
                    ui.label(t.about_intro);
                    ui.label(
                        RichText::new(STACK)
                            .font(theme::typefaces(ui).detail.clone())
                            .color(skin.muted),
                    );
                });
            });
        });
    }

    fn diagnostics(&mut self, ui: &mut egui::Ui, view: &MonitorView, min_height: f32) {
        let skin = theme::current(ui.ctx());
        let t = i18n::t();
        theme::card().min_height(min_height).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.horizontal(|ui| {
                tag(
                    ui,
                    Some(&pixel::ICON_CLOCK),
                    t.runtime_status,
                    skin.secondary,
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let size = vec2(
                        (body_width(ui, &[t.refresh_devices]) + 62.0).max(140.0),
                        30.0,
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
            progress_bar(ui, Some(used), skin.load_meter(used, skin.secondary.main));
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

fn columns_for(ui: &egui::Ui, min_width: f32) -> usize {
    if ui.available_width() >= 2.0 * min_width + ui.spacing().item_spacing.x {
        2
    } else {
        1
    }
}

const PERCENT_WIDTH: f32 = 58.0;

fn transparency_slider(ui: &mut egui::Ui, label: &str, setting: &mut Option<u8>, default: u8) {
    let skin = theme::current(ui.ctx());
    let mut value = setting.unwrap_or(default);
    let label = ui.colored_label(skin.muted, label);
    let slider = ui
        .scope(|ui| {
            ui.spacing_mut().slider_rail_height = 6.0;
            let visuals = ui.visuals_mut();
            visuals.selection.bg_fill = skin.primary.main;
            visuals.widgets.inactive.bg_fill = theme::lerp(skin.paper, skin.muted, 0.30);
            visuals.widgets.inactive.fg_stroke = egui::Stroke::new(2.0, skin.primary.main);
            visuals.widgets.hovered.fg_stroke = egui::Stroke::new(2.0, skin.primary.main);
            ui.add(
                egui::Slider::new(&mut value, 0..=100)
                    .show_value(false)
                    .handle_shape(egui::style::HandleShape::Circle)
                    .trailing_fill(true),
            )
            .labelled_by(label.id)
        })
        .inner;
    let number = ui
        .add_sized(
            vec2(PERCENT_WIDTH, 28.0),
            egui::DragValue::new(&mut value).range(0..=100).suffix("%"),
        )
        .labelled_by(label.id);
    if slider.changed() || number.changed() {
        *setting = Some(value);
    }
}

/// Keep the label column aligned across groups. Long controls wrap within the remaining width.
fn setting_row(ui: &mut egui::Ui, width: f32, label: &str, controls: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.spacing_mut().interact_size.y = 28.0;
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        ui.allocate_ui(vec2(width, 28.0), |ui| {
            ui.set_min_width(width);
            ui.colored_label(theme::current(ui.ctx()).muted, label);
        });
        controls(ui);
    });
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
        draft.dock_background_transparency = Some(100);
        draft.dock_border_transparency = Some(0);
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

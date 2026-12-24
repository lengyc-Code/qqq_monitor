#[path = "pages/mod.rs"]
mod pages;

use crate::{
    clips, components, desktop::Desktop, dock, i18n, mascot, minibar, note, notes, pixel, shots,
    theme, tray,
};
use eframe::egui::{self, RichText, vec2};
use qqq_domain::{DesktopEvent, DeviceKind, MetricKey};
use qqq_engine::{
    AlertState, AppConfig, CommandOutcome, CommandResult, DockEdge, Language, MonitorClient,
    MonitorCommand, MonitorView, Notice, data_directory,
};
use std::{
    collections::BTreeSet,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Overview,
    Cpu,
    Memory,
    Gpu,
    Frames,
    Disk,
    Network,
    Processes,
    Remote,
    Alerts,
    Tools,
    Settings,
}
impl Page {
    pub(crate) const ALL: [Self; 12] = [
        Self::Overview,
        Self::Cpu,
        Self::Memory,
        Self::Gpu,
        Self::Frames,
        Self::Disk,
        Self::Network,
        Self::Processes,
        Self::Remote,
        Self::Alerts,
        Self::Tools,
        Self::Settings,
    ];

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Cpu => "cpu",
            Self::Memory => "memory",
            Self::Gpu => "gpu",
            Self::Frames => "frames",
            Self::Disk => "disk",
            Self::Network => "network",
            Self::Processes => "processes",
            Self::Remote => "remote",
            Self::Alerts => "alerts",
            Self::Tools => "tools",
            Self::Settings => "settings",
        }
    }

    fn text(self) -> &'static i18n::PageText {
        let t = i18n::t();
        match self {
            Self::Overview => &t.overview_page,
            Self::Cpu => &t.cpu_page,
            Self::Memory => &t.memory_page,
            Self::Gpu => &t.gpu_page,
            Self::Frames => &t.frames_page,
            Self::Disk => &t.disk_page,
            Self::Network => &t.network_page,
            Self::Processes => &t.processes_page,
            Self::Remote => &t.remote_page,
            Self::Alerts => &t.alerts_page,
            Self::Tools => &t.tools_page,
            Self::Settings => &t.settings_page,
        }
    }
    /// Bitmap-font label above the title, the same in every language.
    fn kicker(self) -> &'static str {
        match self {
            Self::Overview => "OVERVIEW",
            Self::Cpu => "PROCESSOR",
            Self::Memory => "MEMORY",
            Self::Gpu => "GPU",
            Self::Frames => "FRAMES",
            Self::Disk => "STORAGE",
            Self::Network => "NETWORK",
            Self::Processes => "PROCESSES",
            Self::Remote => "REMOTE",
            Self::Alerts => "ALERTS",
            Self::Tools => "TOOLS",
            Self::Settings => "CONFIG",
        }
    }
}

/// A new view repaints the window after this delay, so that the views one sampling round
/// publishes share a pass.
const VIEW_BATCH: Duration = Duration::from_millis(50);

pub struct CaptureOptions {
    pub path: PathBuf,
    pub page: Page,
}

/// Answers of the commands the window sends, other than process actions, as they show in
/// the status bar. Of the saves only the latest answers: the engine supersedes the earlier
/// ones, or they are out of date. A successful save clears only what saving reported.
#[derive(Default)]
struct Answers {
    /// Saves still waiting for their answer.
    saves: BTreeSet<u64>,
    latest_save: Option<u64>,
    /// Notice the latest failed save put in the status bar.
    save_notice: Option<Notice>,
}

impl Answers {
    fn saving(&mut self, id: u64) {
        self.saves.insert(id);
        self.latest_save = Some(id);
    }
    fn save_failed(&mut self, notice: Notice, message: &mut Option<Notice>) {
        self.save_notice = Some(notice.clone());
        *message = Some(notice);
    }
    fn answer(&mut self, result: CommandResult, message: &mut Option<Notice>) {
        if !self.saves.remove(&result.id) {
            if let Err(notice) = result.result {
                *message = Some(notice);
            }
            return;
        }
        if self.latest_save != Some(result.id) {
            return;
        }
        match result.result {
            Err(notice) => self.save_failed(notice, message),
            Ok(CommandOutcome::Saved) => {
                if self
                    .save_notice
                    .take()
                    .is_some_and(|n| message.as_ref() == Some(&n))
                {
                    *message = None;
                }
            }
            Ok(_) => {}
        }
    }
}

pub struct DesktopApp {
    client: MonitorClient,
    view: Arc<MonitorView>,
    page: Page,
    /// Settings the settings page changes until they are applied.
    draft: pages::settings::SettingsDraft,
    /// The settings in effect, which the GUI reads and saves.
    active_config: AppConfig,
    themes: theme::ThemePacks,
    #[cfg(windows)]
    icon_scale: f64,
    network: String,
    disk: String,
    core: String,
    gpu: String,
    /// Metric name of the engine whose history the GPU page charts, e.g. `engine:3d`.
    gpu_engine: String,
    range: u64,
    last_query: Vec<MetricKey>,
    last_range: u64,
    message: Option<Notice>,
    answers: Answers,
    capture: Option<CaptureOptions>,
    capture_requested: bool,
    started: Instant,
    closing: bool,
    dock: dock::Dock,
    desktop: Desktop,
    tray: tray::Tray,
    process: pages::processes::ProcessPage,
    remote: pages::remote::RemotePage,
    alerts: pages::alerts::AlertPage,
    /// Language the "follow system" setting resolves to.
    system_language: Language,
    /// Whether the program starts at sign-in, read when the settings page opens.
    autostart: Option<bool>,
    shots: shots::Shots,
    /// Number of screenshots the library was last told to keep.
    shots_kept: usize,
    /// Tool the tools page shows.
    tool: pages::tools::Tool,
    snip: pages::screenshots::Snip,
    /// A new shortcut being recorded on the tools page.
    recorder: pages::tools::Recorder,
    /// Shortcuts registered with the system.
    hotkeys: pages::tools::Hotkeys,
    command_page: pages::commands::CommandPage,
    /// Running PowerShell sessions of the quick commands.
    shell_sessions: Vec<pages::commands::RunningSession>,
    /// The note window, which paints in its own passes.
    note: note::Shared,
    /// How the note window is created, settled on the first frame.
    note_builder: Option<egui::ViewportBuilder>,
    note_page: pages::notes::NotePage,
    clips: clips::Clips,
    /// Number of clipboard entries last kept.
    clips_kept: usize,
    /// Whether the clipboard is followed; `None` until first decided.
    watching: Option<bool>,
    /// The window shows nothing, so a new view leaves the GUI asleep. The tray icon, the
    /// shortcuts, clipboard changes and saved screenshots wake it on their own.
    asleep: Arc<AtomicBool>,
}

impl DesktopApp {
    /// Starts on `page`, or the overview; a capture starts on its own page.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        client: MonitorClient,
        config: AppConfig,
        themes: theme::ThemePacks,
        page: Option<Page>,
        capture: Option<CaptureOptions>,
        desktop: Desktop,
        system_language: Language,
        start_in_tray: bool,
    ) -> Self {
        let language = config.language.unwrap_or(system_language);
        i18n::set(language);
        let skin = themes.resolve(&config.theme);
        theme::install_fonts(&cc.egui_ctx, skin, (desktop.system.ui_font)(language.tag()));
        theme::apply(&cc.egui_ctx, skin, config.animations);
        #[cfg(windows)]
        let icon_scale = cc.winit_window().map_or(0.0, |window| {
            skin.window_icons.install(window);
            window.scale_factor()
        });
        let context = cc.egui_ctx.clone();
        let asleep = Arc::new(AtomicBool::new(false));
        let wake = Arc::clone(&asleep);
        client.set_ui_wake(Arc::new(move || {
            if !wake.load(Ordering::Relaxed) {
                context.request_repaint_after(VIEW_BATCH);
            }
        }));
        let view = client
            .try_latest_view()
            .unwrap_or_else(|| Arc::new(MonitorView::empty()));
        let page = capture
            .as_ref()
            .map(|v| v.page)
            .or(page)
            .unwrap_or(Page::Overview);
        // The worker repaints the note window, and the main window unless it is asleep.
        let context = cc.egui_ctx.clone();
        let awake = Arc::clone(&asleep);
        let notes = notes::Notes::new(
            data_directory().join("notes"),
            desktop.system.local_time,
            move || {
                context.request_repaint_of(note::id());
                if !awake.load(Ordering::Relaxed) {
                    context.request_repaint();
                }
            },
        );
        Self {
            dock: dock::Dock::new(&config),
            #[cfg(windows)]
            icon_scale,
            shots: shots::Shots::new(
                &cc.egui_ctx,
                data_directory().join("screenshots"),
                config.screenshot_history,
                desktop.system.local_time,
            ),
            shots_kept: config.screenshot_history,
            tool: Default::default(),
            snip: Default::default(),
            recorder: Default::default(),
            hotkeys: Default::default(),
            command_page: Default::default(),
            shell_sessions: Vec::new(),
            note: Arc::new(std::sync::Mutex::new(note::NoteWindow::new(
                notes, &desktop,
            ))),
            note_builder: None,
            note_page: Default::default(),
            clips: clips::Clips::new(&cc.egui_ctx),
            clips_kept: config.clipboard_history,
            watching: None,
            asleep,
            desktop,
            tray: if start_in_tray {
                tray::Tray::hidden(&desktop)
            } else {
                tray::Tray::default()
            },
            process: Default::default(),
            remote: Default::default(),
            alerts: Default::default(),
            system_language,
            autostart: None,
            range: config.history_secs,
            draft: pages::settings::SettingsDraft::of(&config),
            active_config: config,
            themes,
            client,
            view,
            page,
            network: String::new(),
            disk: String::new(),
            core: String::new(),
            gpu: String::new(),
            gpu_engine: String::new(),
            last_query: Vec::new(),
            last_range: 0,
            message: None,
            answers: Answers::default(),
            capture,
            capture_requested: false,
            started: Instant::now(),
            closing: false,
        }
    }
    fn command(&mut self, command: MonitorCommand) {
        if let Err(error) = self.client.try_command(command) {
            self.message = Some(error);
        }
    }
    fn save_config(&mut self, config: AppConfig, explicit: bool) {
        if let Err(error) = config.validate() {
            self.answers.save_failed(error, &mut self.message);
            return;
        }
        match self.client.try_command(MonitorCommand::SaveConfig {
            config: Box::new(config.clone()),
            explicit,
        }) {
            Ok(id) => {
                self.active_config = config;
                self.answers.saving(id);
            }
            Err(error) => self.answers.save_failed(error, &mut self.message),
        }
    }
    /// Applies a change to the settings in effect and saves it at once, like the language
    /// choice.
    fn apply_now(&mut self, change: impl FnOnce(&mut AppConfig)) {
        let mut config = self.active_config.clone();
        change(&mut config);
        self.save_config(config, true);
    }
    /// Drops the settings page's changes that were not applied, with the preview of the
    /// animations.
    fn discard_draft(&mut self, ctx: &egui::Context) {
        let accepted = pages::settings::SettingsDraft::of(&self.active_config);
        if self.draft != accepted {
            if self.draft.animations != accepted.animations {
                theme::animations(ctx, accepted.animations);
            }
            self.draft = accepted;
        }
    }
    /// Keeps the note window, which starts hidden. eframe creates it at the end of the first
    /// frame and keeps it while every frame asks for it.
    fn note_viewport(&mut self, ctx: &egui::Context) {
        let builder = self
            .note_builder
            .get_or_insert_with(|| note::builder(&self.active_config, ctx, &self.desktop))
            .clone()
            .with_title(i18n::t().note_title);
        let shared = Arc::clone(&self.note);
        ctx.show_viewport_deferred(note::id(), builder, move |ui, _| {
            note::lock(&shared).ui(ui);
        });
    }
    /// The window is hidden in the tray or minimized.
    fn asleep(&self, ctx: &egui::Context) -> bool {
        self.tray.is_hidden() || ctx.input(|i| i.viewport().minimized == Some(true))
    }
    fn select_initial_devices(&mut self) {
        // Devices of this computer; remote hosts have their own page.
        let local = || self.view.devices.values().filter(|d| d.host.is_none());
        if self.network.is_empty() {
            let preferred = self
                .active_config
                .selected_network
                .as_ref()
                .and_then(|guid| {
                    local().find(|d| {
                        d.kind == DeviceKind::Network && d.persistent_id.as_ref() == Some(guid)
                    })
                });
            let selected = preferred
                .or_else(|| {
                    local().find(|d| {
                        d.kind == DeviceKind::Network
                            && d.online
                            && d.details
                                .iter()
                                .any(|(key, value)| key == "interface_type" && value == "physical")
                    })
                })
                .or_else(|| local().find(|d| d.kind == DeviceKind::Network && d.online))
                .or_else(|| local().find(|d| d.kind == DeviceKind::Network));
            if let Some(device) = selected {
                self.network = device.id.clone();
            }
        }
        if self.disk.is_empty()
            && let Some(device) = local().find(|d| d.kind == DeviceKind::Disk && d.online)
        {
            self.disk = device.id.clone();
        }
        if self.gpu.is_empty()
            && let Some(device) = components::primary_gpu(&self.view)
        {
            self.gpu = device.id.clone();
        }
    }
    fn query(&mut self) {
        let keys = match self.page {
            Page::Overview => vec![
                MetricKey::new("cpu", "usage"),
                MetricKey::new("memory", "usage"),
                MetricKey::new(&self.disk, "read"),
                MetricKey::new(&self.disk, "write"),
                MetricKey::new(&self.network, "receive"),
                MetricKey::new(&self.network, "send"),
            ],
            Page::Cpu => {
                let mut keys = vec![MetricKey::new("cpu", "usage")];
                if !self.core.is_empty() {
                    keys.push(MetricKey::new(&self.core, "usage"));
                }
                keys
            }
            Page::Memory => vec![MetricKey::new("memory", "usage")],
            Page::Gpu => {
                let mut keys = vec![
                    MetricKey::new(&self.gpu, "usage"),
                    MetricKey::new(&self.gpu, "memory_usage"),
                ];
                if !self.gpu_engine.is_empty() {
                    keys.push(MetricKey::new(&self.gpu, &self.gpu_engine));
                }
                keys
            }
            Page::Disk => vec![
                MetricKey::new(&self.disk, "read"),
                MetricKey::new(&self.disk, "write"),
            ],
            Page::Network => vec![
                MetricKey::new(&self.network, "receive"),
                MetricKey::new(&self.network, "send"),
            ],
            Page::Frames => ["fps", "frame_time", "frame_time_max"]
                .map(|metric| MetricKey::new("frames", metric))
                .into(),
            Page::Remote => self.remote_query(),
            Page::Processes | Page::Alerts | Page::Tools | Page::Settings => Vec::new(),
        };
        if keys != self.last_query || self.range != self.last_range {
            match self.client.try_command(MonitorCommand::SetQuery {
                keys: keys.clone(),
                range_secs: self.range,
            }) {
                Ok(_) => {
                    self.last_query = keys;
                    self.last_range = self.range;
                }
                Err(error) => self.message = Some(error),
            }
        }
    }
    fn sidebar(&mut self, ui: &mut egui::Ui, view: &MonitorView) {
        let skin = theme::current(ui.ctx());
        let panel = egui::Panel::left("navigation")
            .exact_size(172.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(skin.rail)
                    .inner_margin(egui::Margin {
                        left: 14,
                        right: 16,
                        top: 16,
                        bottom: 10,
                    }),
            )
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                skin.brand(ui);
                let pages = Page::ALL;
                // Buttons shrink from 40 towards 26 points on shorter windows, leaving room
                // for the mascot card below them; one point absorbs pixel rounding.
                let room = ui.available_height() - mascot::room(ui) - 1.0;
                let pitch = (room / pages.len() as f32).clamp(32.0, 46.0);
                let height = pitch - ui.spacing().item_spacing.y;
                for page in pages {
                    if theme::nav_button(
                        ui,
                        page.text().nav,
                        &skin.icons[page.key()],
                        self.page == page,
                        vec2(ui.available_width(), height),
                    )
                    .clicked()
                    {
                        self.page = page;
                    }
                }
                mascot::show(ui, view, self.draft.animations);
            });
        let rect = panel.response.rect;
        let border = pixel::unit(ui.ctx(), 2.0);
        ui.painter().rect_filled(
            pixel::snap_rect(
                ui.ctx(),
                egui::Rect::from_x_y_ranges(rect.right() - border..=rect.right(), rect.y_range()),
            ),
            0.0,
            skin.primary.main,
        );
    }
    fn header(&mut self, ui: &mut egui::Ui) {
        let skin = theme::current(ui.ctx());
        let t = i18n::t();
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    pixel::icon(ui, skin.motif, 1.0, skin.ink, skin.highlight.main);
                    theme::typefaces(ui).kicker.label(
                        ui,
                        self.page.kicker(),
                        "",
                        skin.accent.main,
                        None,
                    );
                });
                ui.heading(self.page.text().title);
                ui.label(
                    RichText::new(self.page.text().hint)
                        .color(skin.muted)
                        .font(theme::typefaces(ui).detail.clone()),
                );
            });
            if self.page == Page::Settings {
                self.settings_actions(ui);
            } else if !matches!(self.page, Page::Processes | Page::Alerts | Page::Tools) {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (secs, label) in [
                        (900, (t.minutes)(15)),
                        (300, (t.minutes)(5)),
                        (60, (t.seconds)(60.0)),
                    ] {
                        if theme::chip(ui, &label, self.range == secs).clicked() {
                            self.range = secs;
                        }
                    }
                    ui.label(
                        RichText::new(t.history_range)
                            .font(theme::typefaces(ui).detail.clone())
                            .color(skin.muted),
                    );
                });
            }
        });
    }
}

impl DesktopApp {
    /// Acts on what the desktop reported since the last frame.
    fn desktop_events(&mut self, ctx: &egui::Context) {
        for event in (self.desktop.take_events)() {
            match event {
                DesktopEvent::Open => {
                    self.tray.reopen(ctx);
                    if self.dock.edge().is_some() {
                        self.dock.restore(ctx, &self.desktop, None);
                    }
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                DesktopEvent::Screenshot => self.start_screenshot(false),
                DesktopEvent::Note => note::lock(&self.note).toggle(ctx),
                DesktopEvent::Command(number) => {
                    if let Some(index) = self.hotkeys.command(number, &self.active_config) {
                        self.run_command(index);
                    }
                }
                DesktopEvent::Capture(end) => self.capture_ended(ctx, end),
                DesktopEvent::Clipboard(clip) => {
                    let keep = self.active_config.clipboard_history;
                    self.clips.record(ctx, clip, keep);
                }
                DesktopEvent::OpenFailed { target, reason } => {
                    if note::lock(&self.note).open_failed(&target, &reason) {
                        ctx.request_repaint_of(note::id());
                    } else {
                        self.message = Some(Notice::OpenFailed(reason));
                    }
                }
            }
        }
    }
}

impl eframe::App for DesktopApp {
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        if self.dock.edge().is_some() {
            [0.0; 4]
        } else {
            visuals.window_fill().to_normalized_gamma_f32()
        }
    }

    fn on_exit(&mut self) {
        // A screenshot taken or a note typed just before exiting is still written.
        note::lock(&self.note).notes.flush(true);
        self.shots.finish(Duration::from_secs(2));
        note::lock(&self.note).notes.finish(Duration::from_secs(2));
        self.clips.finish(Duration::from_secs(2));
    }
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if let Some(view) = self.client.try_latest_view() {
            self.view = view;
        }
        for result in self.client.take_results() {
            if self.process.finished(result.id) {
                self.process_result(result.result.map(|_| ()));
                continue;
            }
            self.answers.answer(result, &mut self.message);
        }
        let language = self.active_config.language.unwrap_or(self.system_language);
        if language != i18n::language() {
            i18n::set(language);
            let skin = theme::current(ctx);
            theme::install_fonts(ctx, &skin, (self.desktop.system.ui_font)(language.tag()));
            skin.set_window_title(ctx);
        }
        if self.page != Page::Settings {
            // Task Manager can switch starting at sign-in while the page is closed.
            self.autostart = None;
            self.discard_draft(ctx);
        }
        self.select_initial_devices();
        self.query();
        self.watch_processes(ctx);
        self.hotkey_logic(ctx);
        self.screenshot_logic(ctx);
        self.clips.update(ctx);
        self.clipboard_logic();
        if self.page != Page::Tools
            || self.tool != pages::tools::Tool::Screenshots
            || self.asleep(ctx)
        {
            self.shots.show_visible_thumbnails(&[]);
        }
        self.note_logic();
        self.command_logic();
        if self.page == Page::Alerts {
            // Windows notices a new notification identity with a delay, so it is set up
            // before the first alert.
            (self.desktop.system.prepare_notifications)();
        }
        if self.capture.is_none() {
            self.tray.update(
                ctx,
                &self.desktop,
                self.dock.edge().is_some(),
                self.active_config.minimize_to_tray,
            );
            // After the tray's update, so that a window shown again stays shown.
            self.desktop_events(ctx);
        }
        // The window comes back through its own events, which repaint it with the latest
        // view.
        self.asleep.store(self.asleep(ctx), Ordering::Relaxed);
        self.dock
            .set_frames(ctx, &self.desktop, self.active_config.frame_monitoring);
        self.dock
            .update(ctx, frame, &self.desktop, self.active_config.edge_docking);
        if !self.closing && ctx.input(|i| i.viewport().close_requested()) {
            self.closing = true;
            if self.capture.is_none() {
                let mut config = self.active_config.clone();
                self.dock.store(ctx, &mut config);
                note::store(ctx, &mut config);
                self.save_config(config, false);
            }
        }
        if self.capture.is_some()
            && self.started.elapsed() > Duration::from_secs(8)
            && !self.capture_requested
        {
            self.capture_requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        if self.capture.is_some() && self.started.elapsed() > Duration::from_secs(20) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        for event in &input.events {
            if let egui::Event::Screenshot { image, .. } = event
                && let Some(capture) = &self.capture
            {
                let pixels: Vec<u8> = image
                    .pixels
                    .iter()
                    .flat_map(|p| p.to_srgba_unmultiplied())
                    .collect();
                if let Err(error) = image::save_buffer(
                    &capture.path,
                    &pixels,
                    image.width() as u32,
                    image.height() as u32,
                    image::ColorType::Rgba8,
                ) {
                    eprintln!("截图保存失败：{error}");
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let skin = theme::current(ui.ctx());
        self.paint_desktop(ui, &skin);
        // Install the complete snapshot after painting, including when the window
        // was docked or hidden while a background reload was in progress.
        self.themes.poll(ui.ctx());
        let next = self.themes.resolve(&self.active_config.theme);
        let changed = !Arc::ptr_eq(&skin, next);
        #[cfg(windows)]
        if let Some(window) = frame.winit_window()
            && (changed || self.icon_scale != window.scale_factor())
        {
            next.window_icons.install(window);
            self.icon_scale = window.scale_factor();
            self.tray.refresh_icon(&self.desktop);
        }
        if changed {
            if skin.fonts.custom() || next.fonts.custom() {
                theme::install_fonts(
                    ui.ctx(),
                    next,
                    (self.desktop.system.ui_font)(i18n::language().tag()),
                );
            }
            theme::apply(ui.ctx(), next, self.draft.animations);
            ui.ctx().request_repaint_of(note::id());
        }
    }
}

impl DesktopApp {
    fn paint_desktop(&mut self, ui: &mut egui::Ui, skin: &theme::Theme) {
        if self.capture.is_none() {
            self.note_viewport(ui.ctx());
        }
        // eframe lays out and paints a window hidden in the tray as if it were shown, and a
        // minimized one while the note window is open. It stays empty instead, so that
        // animations schedule nothing until it comes back; that frame is laid out before
        // the window appears.
        if self.asleep(ui.ctx()) {
            return;
        }
        let t = i18n::t();
        let view = Arc::clone(&self.view);
        if let Some(edge) = self.dock.edge() {
            let (bar, restore) =
                minibar::show(ui, skin, &view, edge, &self.gpu, &self.active_config);
            if restore {
                self.dock.restore(ui.ctx(), &self.desktop, None);
            } else {
                self.dock.drag_bar(edge, &bar);
            }
            return;
        }
        let status = egui::Panel::bottom("status")
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(skin.rail)
                    .inner_margin(egui::Margin {
                        left: 14,
                        right: 14,
                        top: 7,
                        bottom: 5,
                    }),
            )
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let (text, color) = if view.diagnostics.collector_errors.is_empty() {
                        (t.running, skin.primary.main)
                    } else {
                        (t.degraded, skin.highlight.main)
                    };
                    ui.spacing_mut().item_spacing.x = 6.0;
                    components::pixel_dot(ui, color);
                    ui.label(
                        RichText::new(text)
                            .font(theme::typefaces(ui).detail.clone())
                            .color(color),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new((t.timing)(
                            self.active_config.sampling_ms as f64 / 1000.0,
                            view.elapsed,
                        ))
                        .font(theme::typefaces(ui).detail.clone())
                        .color(skin.rail_muted),
                    );
                    let firing = view
                        .alerts
                        .states
                        .values()
                        .filter(|state| matches!(state, AlertState::Firing { .. }))
                        .count();
                    if firing > 0 {
                        ui.add_space(8.0);
                        components::pixel_dot(ui, skin.accent.main);
                        let label = egui::Label::new(
                            RichText::new((t.alerts_firing)(firing))
                                .font(theme::typefaces(ui).detail.clone())
                                .color(skin.accent.main),
                        )
                        .sense(egui::Sense::click());
                        if ui
                            .add(label)
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            self.page = Page::Alerts;
                        }
                    }
                    if let Some(message) = &self.message {
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(i18n::notice(message))
                                .font(theme::typefaces(ui).detail.clone())
                                .color(skin.highlight.main),
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        for (edge, icon, label) in [
                            (DockEdge::Right, &pixel::ICON_DOCK_RIGHT, t.dock_right),
                            (DockEdge::Left, &pixel::ICON_DOCK_LEFT, t.dock_left),
                            (DockEdge::Top, &pixel::ICON_DOCK_TOP, t.dock_top),
                        ] {
                            if theme::icon_button(ui, icon, label, vec2(26.0, 22.0), true).clicked()
                            {
                                self.dock.dock_to(ui.ctx(), &self.desktop, edge);
                            }
                        }
                        ui.label(
                            RichText::new(t.minibar)
                                .font(theme::typefaces(ui).detail.clone())
                                .color(skin.rail_muted),
                        );
                    });
                });
            });
        let rect = status.response.rect;
        let border = pixel::unit(ui.ctx(), 2.0);
        ui.painter().rect_filled(
            pixel::snap_rect(
                ui.ctx(),
                egui::Rect::from_x_y_ranges(rect.x_range(), rect.top()..=rect.top() + border),
            ),
            0.0,
            skin.primary.main,
        );
        self.sidebar(ui, &view);
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(skin.page)
                    .inner_margin(egui::Margin {
                        left: 18,
                        right: 14,
                        top: 14,
                        bottom: 4,
                    }),
            )
            .show(ui, |ui| {
                skin.backdrop(ui);
                skin.fonts.scope(ui, self.page.key(), |ui| {
                    self.header(ui);
                    ui.add_space(6.0);
                    // The process table scrolls by itself and fills the page.
                    if self.page == Page::Processes {
                        self.processes(ui, &view);
                        return;
                    }
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            match self.page {
                                Page::Overview => self.overview(ui, &view),
                                Page::Cpu => self.cpu(ui, &view),
                                Page::Memory => self.memory(ui, &view),
                                Page::Gpu => self.gpu(ui, &view),
                                Page::Frames => self.frames(ui, &view),
                                Page::Disk => self.disk(ui, &view),
                                Page::Network => self.network(ui, &view),
                                Page::Processes => {}
                                Page::Remote => self.remote(ui, &view),
                                Page::Alerts => self.alerts(ui, &view),
                                Page::Tools => self.tools(ui),
                                Page::Settings => self.settings(ui, &view),
                            }
                            ui.add_space(8.0);
                        });
                });
            });
        self.query();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use qqq_domain::{Reason, Shortcut};

    fn answer(
        answers: &mut Answers,
        message: &mut Option<Notice>,
        id: u64,
        result: Result<CommandOutcome, Notice>,
    ) {
        answers.answer(CommandResult { id, result }, message);
    }

    #[test]
    fn a_later_save_neither_hides_nor_clears_another_commands_notice() {
        let mut answers = Answers::default();
        let mut message = None;
        // Saving a remote host sends its password first, then the host list.
        answers.saving(2);
        let unsaved = Notice::SecretUnsaved(Reason::AccessDenied);
        answer(&mut answers, &mut message, 1, Err(unsaved.clone()));
        answer(&mut answers, &mut message, 2, Ok(CommandOutcome::Saved));
        assert_eq!(message, Some(unsaved));
        // A notice of the window itself, such as a taken shortcut, outlasts a save too.
        let taken = Notice::HotkeyUnavailable(Shortcut::Screenshot, Reason::HotkeyTaken);
        message = Some(taken.clone());
        answers.saving(3);
        answer(&mut answers, &mut message, 3, Ok(CommandOutcome::Saved));
        assert_eq!(message, Some(taken));
    }

    #[test]
    fn only_the_latest_save_answers_and_its_success_clears_its_failure() {
        let mut answers = Answers::default();
        let mut message = None;
        answers.saving(1);
        answers.saving(2);
        answer(&mut answers, &mut message, 1, Err(Notice::CorruptKept));
        assert_eq!(message, None);
        answer(&mut answers, &mut message, 2, Err(Notice::CorruptKept));
        assert_eq!(message, Some(Notice::CorruptKept));
        answers.saving(3);
        answer(&mut answers, &mut message, 3, Ok(CommandOutcome::Saved));
        assert_eq!(message, None);
        assert!(answers.saves.is_empty());
    }
}

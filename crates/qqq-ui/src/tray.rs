//! Notification-area presence: the window leaves the taskbar for a tray icon while it is
//! docked as the mini bar, hidden after being minimized, or started in the tray. Clicking
//! the icon or choosing its "open" item brings the full window back.

use crate::{desktop::Desktop, i18n};
use eframe::egui::{self, ViewportCommand};
use qqq_engine::Language;

#[derive(Default)]
pub struct Tray {
    /// The window is hidden, after being minimized or from the start.
    hidden: bool,
    /// Language of the shown icon's text; `None` while no icon is shown.
    icon: Option<Language>,
    /// The taskbar button of the visible window is removed.
    no_button: bool,
    start: Start,
}

/// Progress of a window that starts in the tray. eframe shows a new window once it has
/// painted the first frame, so the window stays cloaked until the hide that follows has
/// taken effect.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Start {
    /// The window starts visible, or its start in the tray is complete.
    #[default]
    Done,
    /// Cloaked; the first frame hides it.
    Hide,
    /// Hidden and still cloaked; the next frame reveals it.
    Reveal,
}

impl Tray {
    /// A tray whose window starts hidden, leaving only the icon. Cloaks the window, which
    /// has not appeared yet.
    pub fn hidden(desktop: &Desktop) -> Self {
        (desktop.shell.cloak)(true);
        Self {
            hidden: true,
            start: Start::Hide,
            ..Default::default()
        }
    }

    /// Hides a window that starts in the tray, and the minimized full window when
    /// `minimize_to_tray` is set, then matches the icon and the taskbar button to the window.
    /// Called before this frame's geometry commands, so the button follows the window style
    /// that is already in effect.
    pub fn update(
        &mut self,
        ctx: &egui::Context,
        desktop: &Desktop,
        docked: bool,
        minimize_to_tray: bool,
    ) {
        match self.start {
            Start::Hide => {
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                ctx.request_repaint();
                self.start = Start::Reveal;
            }
            Start::Reveal => {
                (desktop.shell.cloak)(false);
                self.start = Start::Done;
            }
            Start::Done => {}
        }
        if !self.hidden
            && !docked
            && minimize_to_tray
            && ctx.input(|i| i.viewport().minimized == Some(true))
        {
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            self.hidden = true;
        }
        let icon = (docked || self.hidden).then(i18n::language);
        if icon != self.icon {
            self.icon = icon;
            if icon.is_some() {
                self.refresh_icon(desktop);
            } else {
                (desktop.shell.hide_icon)();
            }
        }
        if docked != self.no_button && (desktop.shell.taskbar_button)(!docked) {
            self.no_button = docked;
        }
    }

    /// Refresh a visible tray icon when the language, theme or display scale changes.
    pub fn refresh_icon(&self, desktop: &Desktop) {
        if self.icon.is_some() {
            let t = i18n::t();
            (desktop.shell.show_icon)(
                t.window_title,
                t.tray_open,
                t.tray_screenshot,
                t.tray_note,
                t.tray_exit,
            );
        }
    }

    /// Whether the window is hidden, leaving only the icon.
    pub fn is_hidden(&self) -> bool {
        self.hidden
    }

    /// Whether the icon is shown: the window is hidden or docked as the mini bar.
    pub fn has_icon(&self) -> bool {
        self.icon.is_some()
    }

    /// Shows a hidden or minimized window again, as the user asked from the icon.
    pub fn reopen(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        self.hidden = false;
    }
}

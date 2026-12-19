//! Native window icons are loaded with the rest of a theme, including on reload.

use std::{fs, io, path::Path};
use winit::{
    dpi::PhysicalSize,
    platform::windows::{IconExtWindows, WindowExtWindows},
    window::{Icon, Window},
};

/// Resource ID from assets/qqq_monitor.rc for packs without a window icon.
const APP_ICON: u16 = 1;
/// Title bars and taskbars at common Windows scale factors, in physical pixels.
const SIZES: [u32; 11] = [16, 20, 24, 28, 32, 40, 48, 56, 64, 80, 96];

#[derive(Default)]
pub(crate) struct WindowIcons(Vec<(u32, Icon)>);

impl WindowIcons {
    pub(super) fn load(root: Option<&Path>) -> Result<Self, String> {
        let Some(root) = root else {
            return Ok(Self::default());
        };
        let path = root.join("window.ico");
        match fs::symlink_metadata(&path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("window.ico: {e}")),
            Ok(info) if !info.is_file() || info.len() > 1024 * 1024 => {
                return Err("window.ico: expected a regular ICO file up to 1 MiB".into());
            }
            Ok(_) => {}
        }
        let mut icons = Vec::with_capacity(SIZES.len());
        for size in SIZES {
            let icon = Icon::from_path(&path, Some(PhysicalSize::new(size, size)))
                .map_err(|e| format!("window.ico: {e}"))?;
            icons.push((size, icon));
        }
        Ok(Self(icons))
    }

    fn at(&self, size: u32) -> Option<Icon> {
        if let Some((_, icon)) = self.0.iter().min_by_key(|(px, _)| px.abs_diff(size)) {
            Some(icon.clone())
        } else {
            Icon::from_resource(APP_ICON, Some(PhysicalSize::new(size, size))).ok()
        }
    }

    /// Winit keeps both handles alive until their replacements have been installed.
    pub(crate) fn install(&self, window: &Window) {
        let small = (16.0 * window.scale_factor()).round() as u32;
        window.set_window_icon(self.at(small));
        window.set_taskbar_icon(self.at(2 * small));
    }
}

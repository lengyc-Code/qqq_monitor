use super::super::DesktopApp;
use crate::{components::*, i18n, pixel, theme};
use eframe::egui::{self, RichText};
use qqq_domain::{DeviceKind, MetricKey, Unit};
use qqq_engine::MonitorView;

impl DesktopApp {
    pub(in crate::app) fn network(&mut self, ui: &mut egui::Ui, view: &MonitorView) {
        let skin = theme::current(ui.ctx());
        let t = i18n::t();
        if device_picker(
            ui,
            view,
            "network-selector",
            &mut self.network,
            DeviceKind::Network,
            (&pixel::ICON_NETWORK, t.adapter, skin.secondary),
        ) {
            let selected = view
                .devices
                .get(&self.network)
                .and_then(|d| d.persistent_id.clone());
            self.apply_now(|config| config.selected_network = selected);
        }
        let receive = MetricKey::new(&self.network, "receive");
        let send = MetricKey::new(&self.network, "send");
        let session = |key: &MetricKey| {
            bytes(view.metrics.get(key).map(|r| r.session_bytes).unwrap_or(0) as f64)
        };
        ui.columns(2, |uis| {
            MetricCard {
                title: t.receive,
                icon: &pixel::ICON_NETWORK,
                tone: skin.secondary,
                series: &[(&receive, skin.secondary.main)],
                detail: (t.session_received)(&session(&receive)),
                template: RATE_TEMPLATE,
            }
            .show(&mut uis[0], view, false);
            MetricCard {
                title: t.send,
                icon: &pixel::ICON_NETWORK,
                tone: skin.network_send,
                series: &[(&send, skin.network_send.main)],
                detail: (t.session_sent)(&session(&send)),
                template: RATE_TEMPLATE,
            }
            .show(&mut uis[1], view, false);
        });
        history_chart(
            ui,
            view,
            "network-history",
            t.network_chart,
            Unit::BytesPerSecond,
            self.range,
            &[
                (&receive, t.receive, skin.secondary.main),
                (&send, t.send, skin.network_send.main),
            ],
            200.0,
        );
        ui.label(
            RichText::new(t.network_note)
                .font(theme::typefaces(ui).detail.clone())
                .color(skin.muted),
        );
    }
}

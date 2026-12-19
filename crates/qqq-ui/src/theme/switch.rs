//! A single focusable switch with a clickable, wrapping description.

use super::{Theme, current, lerp};
use crate::pixel;
use eframe::egui::{self, PointerButton, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2};

const TRACK: Vec2 = vec2(38.0, 20.0);
const GAP: f32 = 8.0;

pub fn switch(on: &mut bool, label: impl Into<String>) -> impl egui::Widget + '_ {
    let label = label.into();
    move |ui: &mut egui::Ui| {
        let skin = current(ui.ctx());
        let offset = TRACK.x + GAP;
        let text = ui.painter().layout(
            label.clone(),
            egui::TextStyle::Body.resolve(ui.style()),
            skin.ink,
            (ui.available_width() - offset).max(1.0),
        );
        let height = ui.spacing().interact_size.y.max(text.size().y).max(TRACK.y);
        let (id, rect) = ui.allocate_space(vec2(offset + text.size().x, height));
        let track = Rect::from_center_size(rect.left_center() + vec2(TRACK.x / 2.0, 0.0), TRACK);
        // Dragging starts on the track. Text accepts clicks without capturing scroll gestures.
        let (hit, caption) = rect.split_left_right_at_x(rect.left() + TRACK.x + GAP / 2.0);
        let mut response = ui.interact(hit, id, Sense::click_and_drag())
            | ui.interact(caption, id.with("caption"), Sense::CLICK);

        let primary = PointerButton::Primary;
        let dragging = response.dragged_by(primary);
        let target = if response.clicked() {
            !*on
        } else if response.drag_stopped_by(primary)
            && let Some(pos) = response.interact_pointer_pos()
        {
            pos.x >= track.center().x
        } else {
            *on
        };
        if response.enabled() && target != *on {
            *on = target;
            response.mark_changed();
        }
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::Checkbox, response.enabled(), *on, &label)
        });
        ui.ctx()
            .accesskit_node_builder(id, |node| node.set_role(egui::accesskit::Role::Switch));

        if ui.is_rect_visible(rect) {
            // Only the release commits a drag, even for settings with immediate side effects.
            let (position, duration) =
                if dragging && let Some(pos) = response.interact_pointer_pos() {
                    let ends = track.shrink(TRACK.y / 2.0).x_range();
                    (egui::remap_clamp(pos.x, ends, 0.0..=1.0), 0.0)
                } else {
                    (f32::from(*on), ui.style().animation_time)
                };
            let slide = ui
                .ctx()
                .animate_value_with_time(id.with("slide"), position, duration);
            paint_track(ui, &skin, &response, track, slide);
            let origin = rect.left_center() + vec2(offset, -text.size().y / 2.0);
            ui.painter().galley(origin, text, skin.ink);
        }
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

fn paint_track(ui: &egui::Ui, skin: &Theme, response: &egui::Response, track: Rect, slide: f32) {
    let painter = ui.painter();
    let enabled = response.enabled();
    let active = enabled && slide >= 0.5;
    let hot = enabled && (response.hovered() || response.is_pointer_button_down_on());
    let fill = lerp(
        skin.line,
        skin.primary.main,
        if enabled { slide } else { 0.0 },
    );
    let edge = if hot {
        skin.ink
    } else if active {
        lerp(skin.primary.main, skin.ink, 0.25)
    } else {
        skin.muted
    };
    let foreground = if active { skin.on_primary } else { skin.muted };
    let radius = skin.radius.min(10);
    if enabled && response.has_focus() {
        painter.rect_stroke(
            track.expand(2.5),
            radius.saturating_add(2),
            Stroke::new(1.5, skin.accent.main),
            StrokeKind::Outside,
        );
    }
    if skin.radius == 0 {
        painter.add(skin.panel(ui.ctx(), track, fill, edge, None));
    } else {
        painter.rect(
            track,
            radius,
            fill,
            Stroke::new(1.2, edge),
            StrokeKind::Inside,
        );
    }

    let ends = track.shrink(TRACK.y / 2.0).x_range();
    let center = |t| pos2(egui::lerp(ends, t), track.center().y);
    let mark = center(if slide >= 0.5 { 0.05 } else { 0.95 });
    if !enabled {
        // The lock replaces the state glyph. Thumb position still shows the saved preference.
        let shackle = Rect::from_center_size(mark - vec2(0.0, 2.0), vec2(5.0, 6.0));
        painter.rect_stroke(shackle, 2, Stroke::new(1.5, skin.ink), StrokeKind::Middle);
        painter.rect_filled(
            Rect::from_center_size(mark + vec2(0.0, 2.0), vec2(9.0, 6.5)),
            1,
            skin.ink,
        );
    } else if active {
        painter.add(egui::Shape::line(
            vec![
                mark + vec2(-4.0, -0.3),
                mark + vec2(-1.2, 2.5),
                mark + vec2(4.0, -3.0),
            ],
            Stroke::new(1.9, foreground),
        ));
    } else {
        painter.line_segment(
            [mark - vec2(3.5, 0.0), mark + vec2(3.5, 0.0)],
            Stroke::new(1.9, foreground),
        );
    }
    let thumb = Rect::from_center_size(center(slide), Vec2::splat(if hot { 15.0 } else { 14.0 }));
    if skin.radius == 0 {
        let mut shapes = Vec::new();
        pixel::notched(
            &mut shapes,
            pixel::snap_rect(ui.ctx(), thumb),
            pixel::unit(ui.ctx(), 1.5),
            foreground,
        );
        painter.extend(shapes);
    } else {
        painter.rect_filled(thumb, radius, foreground);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers};

    #[test]
    fn switch_commits_on_release_and_preserves_the_value_while_disabled() {
        let ctx = egui::Context::default();
        super::super::apply(&ctx, &Theme::fallback().into(), false);
        let mut on = false;
        let mut frame = |enabled, events| {
            let mut result = None;
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            ctx.run_ui(input, |ui| {
                result = Some(ui.add_enabled(enabled, switch(&mut on, "Example")));
            })
            .textures_delta
            .clear();
            (on, result.unwrap())
        };
        let button = |pos, pressed| Event::PointerButton {
            pos,
            pressed,
            button: PointerButton::Primary,
            modifiers: Modifiers::NONE,
        };
        let rect = frame(true, vec![]).1.rect;
        let left = rect.left_center() + vec2(10.0, 0.0);
        let right = left + vec2(18.0, 0.0);
        frame(true, vec![Event::PointerMoved(left), button(left, true)]);
        let (on, preview) = frame(true, vec![Event::PointerMoved(right)]);
        assert!(preview.dragged() && !preview.changed() && !on);
        let (on, release) = frame(true, vec![button(right, false)]);
        assert!(on && release.changed());
        assert!(!frame(true, vec![]).1.changed());

        let caption = rect.right_center() - vec2(5.0, 0.0);
        let click = |pos| {
            vec![
                Event::PointerMoved(pos),
                button(pos, true),
                button(pos, false),
            ]
        };
        // Hit testing uses the previous frame's enabled regions.
        frame(false, vec![]);
        let (on, locked) = frame(false, click(caption));
        assert!(on && !locked.enabled() && !locked.changed());
        frame(true, vec![]);
        let (on, label) = frame(true, click(caption));
        assert!(!on && label.changed());
        label.request_focus();
        let (on, key) = frame(
            true,
            vec![Event::Key {
                key: egui::Key::Space,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        assert!(on && key.changed());
    }
}

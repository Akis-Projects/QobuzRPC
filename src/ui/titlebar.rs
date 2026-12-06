use eframe::egui::{Align2, Color32, PointerButton, Pos2, Rect, Sense, Ui, ViewportCommand, vec2};

use super::icons::{self, Icon};
use super::theme;
use super::widgets;

pub enum Action {
    None,
    Minimize,
    Close,
}

pub fn show(ui: &mut Ui, title: &str) -> Action {
    let rect = ui.max_rect();
    let drag = ui.interact(rect, ui.scope_id().with("drag"), Sense::click_and_drag());
    if drag.drag_started_by(PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }

    let logo = Rect::from_center_size(
        Pos2::new(rect.left() + 24.0, rect.center().y),
        vec2(16.0, 16.0),
    );
    icons::paint(ui, logo, Icon::AudioLines, theme::ACCENT);
    ui.painter().text(
        Pos2::new(rect.left() + 40.0, rect.center().y),
        Align2::LEFT_CENTER,
        title,
        theme::font_medium(12.5),
        theme::MUTED,
    );

    let button = vec2(32.0, 26.0);
    let close = Rect::from_min_size(
        Pos2::new(
            rect.right() - 12.0 - button.x,
            rect.center().y - button.y / 2.0,
        ),
        button,
    );
    let minimize = close.translate(vec2(-button.x - 4.0, 0.0));

    let mut action = Action::None;
    let min_response = widgets::icon_button(
        ui,
        minimize,
        ui.scope_id().with("min"),
        Icon::Minus,
        theme::MUTED,
        theme::TEXT,
        theme::SURFACE_HOVER,
    );
    if min_response.clicked() {
        action = Action::Minimize;
    }
    let close_response = widgets::icon_button(
        ui,
        close,
        ui.scope_id().with("close"),
        Icon::X,
        theme::MUTED,
        Color32::WHITE,
        theme::ERR,
    );
    if close_response.clicked() {
        action = Action::Close;
    }
    action
}

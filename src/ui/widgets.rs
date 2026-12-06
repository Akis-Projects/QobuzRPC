use eframe::egui::{Color32, CornerRadius, CursorIcon, Id, Pos2, Rect, Response, Sense, Ui, vec2};

use super::icons::{self, Icon};
use super::theme;

pub fn icon_button(
    ui: &Ui,
    rect: Rect,
    id: Id,
    icon: Icon,
    color: Color32,
    hover_color: Color32,
    hover_fill: Color32,
) -> Response {
    let response = ui
        .interact(rect, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let hovered = response.hovered();
    if hovered {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(8), hover_fill);
    }
    let tint = if hovered { hover_color } else { color };
    icons::paint(
        ui,
        Rect::from_center_size(rect.center(), vec2(15.0, 15.0)),
        icon,
        tint,
    );
    response
}

pub fn toggle_at(ui: &Ui, rect: Rect, id: Id, on: bool) -> Response {
    let response = ui
        .interact(rect, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let t = ui.ctx().animate_bool_with_time(id, on, 0.12);
    let track = if on { theme::ACCENT } else { theme::TRACK_OFF };
    let radius = rect.height() / 2.0;
    ui.painter()
        .rect_filled(rect, CornerRadius::same(radius as u8), track);
    let x = rect.left() + radius + t * (rect.width() - rect.height());
    ui.painter().circle_filled(
        Pos2::new(x, rect.center().y),
        radius - 3.0,
        if on { Color32::WHITE } else { theme::MUTED },
    );
    response
}

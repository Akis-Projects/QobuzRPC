use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle,
    Visuals, vec2,
};

pub const BG: Color32 = Color32::from_rgb(0x15, 0x16, 0x19);
pub const TITLEBAR: Color32 = Color32::from_rgb(0x0c, 0x0d, 0x0f);
pub const BORDER: Color32 = Color32::from_rgb(0x2a, 0x2c, 0x32);
pub const SURFACE: Color32 = Color32::from_rgb(0x1b, 0x1c, 0x21);
pub const SURFACE_HOVER: Color32 = Color32::from_rgb(0x25, 0x27, 0x2d);
pub const INPUT: Color32 = Color32::from_rgb(0x0f, 0x10, 0x12);
pub const TEXT: Color32 = Color32::from_rgb(0xe8, 0xe9, 0xec);
pub const MUTED: Color32 = Color32::from_rgb(0x7c, 0x80, 0x88);
pub const DIM: Color32 = Color32::from_rgb(0x4e, 0x51, 0x58);
pub const ACCENT: Color32 = Color32::from_rgb(0x4a, 0x8c, 0xff);
pub const ACCENT_SOFT: Color32 = Color32::from_rgba_premultiplied(10, 19, 34, 34);
pub const OK: Color32 = Color32::from_rgb(0x3f, 0xb9, 0x6b);
pub const WARN: Color32 = Color32::from_rgb(0xe5, 0x9f, 0x3a);
pub const ERR: Color32 = Color32::from_rgb(0xe5, 0x5b, 0x5b);
pub const TRACK_OFF: Color32 = Color32::from_rgb(0x2b, 0x2d, 0x33);

pub const WINDOW_RADIUS: u8 = 14;

pub fn medium() -> FontFamily {
    FontFamily::Name("medium".into())
}

pub fn font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn font_medium(size: f32) -> FontId {
    FontId::new(size, medium())
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "inter".into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../assets/fonts/Inter-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "inter-medium".into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../assets/fonts/Inter-Medium.ttf"
        ))),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "inter".into());
    fonts
        .families
        .insert(medium(), vec!["inter-medium".into(), "inter".into()]);
    ctx.set_fonts(fonts);

    let mut visuals = Visuals::dark();
    visuals.panel_fill = BG;
    visuals.window_fill = BG;
    visuals.extreme_bg_color = INPUT;
    visuals.faint_bg_color = SURFACE;
    visuals.override_text_color = Some(TEXT);
    visuals.selection.bg_fill = ACCENT_SOFT;
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, DIM);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    let radius = CornerRadius::same(8);
    visuals.widgets.noninteractive.corner_radius = radius;
    visuals.widgets.inactive.corner_radius = radius;
    visuals.widgets.hovered.corner_radius = radius;
    visuals.widgets.active.corner_radius = radius;
    visuals.widgets.open.corner_radius = radius;
    ctx.set_visuals(visuals);

    ctx.global_style_mut(|style| {
        style.spacing.item_spacing = vec2(8.0, 8.0);
        style.spacing.scroll.bar_width = 6.0;
        style.spacing.scroll.floating = true;
        style.text_styles.insert(TextStyle::Body, font(13.5));
        style
            .text_styles
            .insert(TextStyle::Button, font_medium(13.0));
        style.text_styles.insert(TextStyle::Small, font(11.5));
    });
}

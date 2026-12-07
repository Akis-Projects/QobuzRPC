mod icons;
mod theme;
mod titlebar;
mod widgets;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use eframe::egui::{
    self, Align2, CentralPanel, Color32, CornerRadius, Frame, Margin, Panel, RichText, Sense,
    Stroke, StrokeKind, TextEdit, Ui, ViewportCommand, pos2, vec2,
};

use crate::autostart;
use crate::config::Config;
use crate::media::PlayState;
use crate::presence::{Handle, Link};

use self::icons::Icon;

const ROW_HEIGHT: f32 = 40.0;

pub struct App {
    config: Arc<Mutex<Config>>,
    presence: Arc<Handle>,
    has_tray: bool,
    autostart: bool,
    hide_pending: bool,
}

impl App {
    pub fn new(
        ctx: &egui::Context,
        config: Arc<Mutex<Config>>,
        presence: Arc<Handle>,
        has_tray: bool,
        start_hidden: bool,
    ) -> Self {
        egui_extras::install_image_loaders(ctx);
        theme::install(ctx);
        Self {
            config,
            presence,
            has_tray,
            autostart: autostart::enabled(),
            hide_pending: start_hidden && has_tray,
        }
    }
}

fn label(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme::font_medium(11.0))
            .color(theme::MUTED),
    );
}

fn toggle_row(ui: &mut Ui, icon: Icon, text: &str, on: &mut bool) {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(10), theme::SURFACE);
    }
    let color = if *on { theme::TEXT } else { theme::MUTED };
    icons::paint(
        ui,
        egui::Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), vec2(16.0, 16.0)),
        icon,
        if *on { theme::ACCENT } else { theme::DIM },
    );
    ui.painter().text(
        pos2(rect.left() + 42.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        theme::font_medium(14.0),
        color,
    );
    let toggle_rect = egui::Rect::from_center_size(
        pos2(rect.right() - 12.0 - 18.0, rect.center().y),
        vec2(36.0, 20.0),
    );
    let toggle = widgets::toggle_at(ui, toggle_rect, ui.scope_id().with(text), *on);
    if toggle.clicked() || response.clicked() {
        *on = !*on;
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.hide_pending {
            if ctx.cumulative_pass_nr() > 0 {
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                self.hide_pending = false;
            }
            ctx.request_repaint();
        }
        if ctx.input(|i| i.viewport().close_requested()) && self.has_tray {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        ctx.request_repaint_after(Duration::from_millis(500));

        let snapshot = self.presence.snapshot();
        let original = match self.config.lock() {
            Ok(guard) => guard.clone(),
            Err(_) => return,
        };
        let mut cfg = original.clone();
        let radius = theme::WINDOW_RADIUS;
        let window_rect = ctx.content_rect();

        Panel::top("titlebar")
            .exact_size(38.0)
            .show_separator_line(false)
            .frame(
                Frame::NONE
                    .fill(theme::TITLEBAR)
                    .corner_radius(CornerRadius {
                        nw: radius,
                        ne: radius,
                        sw: 0,
                        se: 0,
                    }),
            )
            .show(ui, |ui| match titlebar::show(ui, "qobuz-rpc") {
                titlebar::Action::Minimize => {
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(true))
                }
                titlebar::Action::Close => ctx.send_viewport_cmd(ViewportCommand::Close),
                titlebar::Action::None => {}
            });

        Panel::bottom("status")
            .exact_size(32.0)
            .show_separator_line(true)
            .frame(
                Frame::NONE
                    .fill(theme::TITLEBAR)
                    .corner_radius(CornerRadius {
                        nw: 0,
                        ne: 0,
                        sw: radius,
                        se: radius,
                    }),
            )
            .show(ui, |ui| {
                let rect = ui.max_rect();
                let left = match &snapshot.now {
                    Some(now) => {
                        let track = if now.artist.is_empty() {
                            now.title.clone()
                        } else {
                            format!("{} by {}", now.title, now.artist)
                        };
                        if now.state == PlayState::Paused {
                            format!("Paused · {track}")
                        } else {
                            track
                        }
                    }
                    None => "Qobuz not playing".to_owned(),
                };
                let (right, color) = match (&snapshot.link, snapshot.showing) {
                    (Link::Connected, true) => ("Showing".to_owned(), theme::OK),
                    (Link::Connected, false) => ("Connected".to_owned(), theme::MUTED),
                    (Link::NoAppId, _) => ("App ID missing".to_owned(), theme::WARN),
                    (Link::Failed(message), _) => (message.clone(), theme::ERR),
                    (Link::Waiting, _) => ("Waiting".to_owned(), theme::MUTED),
                };
                let right_galley = ui.painter().layout_no_wrap(right, theme::font(12.0), color);
                let max_left = rect.width() - right_galley.size().x - 52.0;
                widgets_truncated(
                    ui,
                    pos2(rect.left() + 18.0, rect.center().y),
                    &left,
                    max_left,
                );
                ui.painter().galley(
                    pos2(
                        rect.right() - 18.0 - right_galley.size().x,
                        rect.center().y - right_galley.size().y / 2.0,
                    ),
                    right_galley,
                    color,
                );
            });

        CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(theme::BG)
                    .inner_margin(Margin::symmetric(14, 14)),
            )
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 4.0);
                toggle_row(ui, Icon::AudioLines, "Rich Presence", &mut cfg.enabled);
                let mut start_with_windows = self.autostart;
                toggle_row(
                    ui,
                    Icon::Power,
                    "Start with Windows",
                    &mut start_with_windows,
                );
                if start_with_windows != self.autostart {
                    autostart::set(start_with_windows);
                    self.autostart = autostart::enabled();
                }
                ui.add_space(10.0);
                label(ui, "SHOW");
                toggle_row(ui, Icon::Image, "Thumbnail", &mut cfg.thumbnail);
                toggle_row(ui, Icon::Type, "Title", &mut cfg.title);
                toggle_row(ui, Icon::User, "Artist", &mut cfg.artist);
                toggle_row(ui, Icon::Disc, "Album", &mut cfg.album);
                toggle_row(ui, Icon::Timer, "Progress", &mut cfg.progress);
                ui.add_space(10.0);
                label(ui, "DISCORD APPLICATION ID");
                ui.add(
                    TextEdit::singleline(&mut cfg.client_id)
                        .hint_text("e.g. 123456789012345678")
                        .font(theme::font(13.0))
                        .margin(Margin::symmetric(10, 8))
                        .desired_width(f32::INFINITY),
                );
            });

        ui.painter().rect_stroke(
            window_rect,
            CornerRadius::same(radius),
            Stroke::new(1.0, theme::BORDER),
            StrokeKind::Inside,
        );

        if cfg != original {
            cfg.save();
            if let Ok(mut guard) = self.config.lock() {
                *guard = cfg;
            }
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        Color32::TRANSPARENT.to_normalized_gamma_f32()
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.presence.shutdown();
    }
}

fn widgets_truncated(ui: &Ui, at: egui::Pos2, text: &str, max_width: f32) {
    let mut job = egui::text::LayoutJob::simple(
        text.to_owned(),
        theme::font(12.0),
        theme::MUTED,
        max_width.max(20.0),
    );
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(
        pos2(at.x, at.y - galley.size().y / 2.0),
        galley,
        theme::MUTED,
    );
}

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod art;
mod autostart;
mod config;
mod media;
mod presence;
mod tray;
mod ui;

use std::env;
use std::sync::{Arc, Mutex};

use eframe::egui::{IconData, ViewportBuilder, ViewportCommand};

const WINDOW_SIZE: [f32; 2] = [360.0, 506.0];

fn window_icon() -> Option<IconData> {
    let rgba = image::load_from_memory(include_bytes!("../assets/icon.png"))
        .ok()?
        .to_rgba8();
    let (width, height) = rgba.dimensions();
    Some(IconData {
        rgba: rgba.into_raw(),
        width,
        height,
    })
}

struct Shell {
    app: ui::App,
    _tray: Option<tray::Handle>,
}

impl eframe::App for Shell {
    fn logic(&mut self, ctx: &eframe::egui::Context, frame: &mut eframe::Frame) {
        self.app.logic(ctx, frame);
    }

    fn ui(&mut self, ui: &mut eframe::egui::Ui, frame: &mut eframe::Frame) {
        self.app.ui(ui, frame);
    }

    fn clear_color(&self, visuals: &eframe::egui::Visuals) -> [f32; 4] {
        self.app.clear_color(visuals)
    }

    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        self.app.on_exit(gl);
    }
}

fn main() -> eframe::Result {
    let config = Arc::new(Mutex::new(config::Config::load()));
    autostart::refresh();
    let hidden = env::args().any(|arg| arg == autostart::HIDDEN_FLAG);
    let presence = Arc::new(presence::spawn(config.clone()));

    let mut viewport = ViewportBuilder::default()
        .with_title("qobuz-rpc")
        .with_inner_size(WINDOW_SIZE)
        .with_resizable(false)
        .with_decorations(false)
        .with_transparent(true);
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "qobuz-rpc",
        options,
        Box::new(move |cc| {
            let ctx = cc.egui_ctx.clone();
            let show_ctx = ctx.clone();
            let quit_presence = presence.clone();
            let tray = tray::spawn(
                move || {
                    show_ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    show_ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                    show_ctx.send_viewport_cmd(ViewportCommand::Focus);
                    show_ctx.request_repaint();
                },
                move || {
                    quit_presence.shutdown();
                    std::process::exit(0);
                },
            );
            let app = ui::App::new(&ctx, config, presence, tray.is_some(), hidden);
            Ok(Box::new(Shell { app, _tray: tray }))
        }),
    )
}

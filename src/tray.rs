use std::sync::Arc;

use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

const TRAY_PNG: &[u8] = include_bytes!("../assets/tray.png");

pub struct Handle {
    _inner: TrayIcon,
}

pub fn spawn(
    on_show: impl Fn() + Send + Sync + 'static,
    on_quit: impl Fn() + Send + Sync + 'static,
) -> Option<Handle> {
    let decoded = image::load_from_memory(TRAY_PNG).ok()?.to_rgba8();
    let (width, height) = decoded.dimensions();
    let icon = Icon::from_rgba(decoded.into_raw(), width, height).ok()?;

    let menu = Menu::new();
    let show = MenuItem::new("Show", true, None);
    let quit = MenuItem::new("Quit", true, None);
    menu.append_items(&[&show, &quit]).ok()?;
    let show_id = show.id().clone();
    let quit_id = quit.id().clone();

    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        if event.id == show_id {
            on_show();
        } else if event.id == quit_id {
            on_quit();
        }
    })));

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(true)
        .with_icon(icon)
        .with_tooltip("qobuz-rpc")
        .build()
        .ok()?;
    Some(Handle { _inner: tray })
}

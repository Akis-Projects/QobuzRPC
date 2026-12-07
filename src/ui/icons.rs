use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use eframe::egui::load::Bytes;
use eframe::egui::{Color32, Image, Rect, Ui, Vec2};

macro_rules! icons {
    ($($variant:ident => $file:literal),* $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum Icon {
            $($variant),*
        }

        impl Icon {
            const ALL: &'static [Icon] = &[$(Icon::$variant),*];

            fn source(self) -> &'static str {
                match self {
                    $(Icon::$variant => include_str!(concat!("../../assets/icons/", $file, ".svg"))),*
                }
            }
        }
    };
}

icons! {
    X => "x",
    Minus => "minus",
    AudioLines => "audio-lines",
    Image => "image",
    Type => "type",
    User => "user",
    Disc => "disc",
    Timer => "timer",
    Power => "power",
}

fn prepared(icon: Icon) -> Arc<[u8]> {
    static CACHE: OnceLock<HashMap<Icon, Arc<[u8]>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| {
        Icon::ALL
            .iter()
            .map(|&icon| {
                let svg = icon.source().replace("currentColor", "#ffffff");
                (icon, Arc::from(svg.into_bytes()))
            })
            .collect()
    });
    cache[&icon].clone()
}

pub fn paint(ui: &Ui, rect: Rect, icon: Icon, tint: Color32) {
    Image::from_bytes(
        format!("bytes://{icon:?}.svg"),
        Bytes::Shared(prepared(icon)),
    )
    .fit_to_exact_size(Vec2::splat(rect.width()))
    .tint(tint)
    .paint_at(ui, rect);
}

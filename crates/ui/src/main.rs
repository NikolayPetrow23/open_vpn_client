mod theme;
mod app;
mod components;
mod pages;

use std::borrow::Cow;
use std::fs;
use gpui_kit::prelude::*;
use gpui_kit::{point, px, size, App, AssetSource, Bounds, TitlebarOptions, WindowBounds, WindowOptions, SharedString};
use crate::app::VpnApp;

// TODO инициализация в отдельном потоке работу core
// TODO давать команды через канал на core (start, stop и т.д.)

struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui_kit::Result<Option<Cow<'static, [u8]>>> {
        println!("GPUI load asset: {path} -> {:?}", fs::read(path).is_ok());
        let bytes = fs::read(path).or_else(|_| fs::read(format!("crates/ui/{path}")))?;
        Ok(Some(Cow::Owned(bytes)))
    }

    fn list(&self, _path: &str) -> gpui_kit::Result<Vec<SharedString>> {
        Ok(vec![])
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(Assets)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(350.0), px(650.0)), cx);

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: None,
                        appears_transparent: true,
                        traffic_light_position: Some(point(px(12.0), px(12.0))),
                    }),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| VpnApp::new()),
            )
                .expect("Не удалось открыть окно");

            cx.activate(true);
        });
}
//! From examples/: `cargo run --locked -p demo-gpui-fast`.
extern crate gpui_fast as gpui;
extern crate gpui_fast_platform as gpui_platform;

use gpui::{prelude::*, *};
use hugeicons_gpui::{Icon, IconName, Size as IconSize, embedded, icon_assets};

icon_assets!(BasicAssets, [Home, Heart, Search]);

struct Basic;

fn labeled(icon: impl IntoElement, label: &'static str) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .w(px(68.))
        .gap_2()
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(40.))
                .child(icon),
        )
        .child(
            div()
                .text_size(px(14.))
                .text_color(rgb(0x192c29))
                .child(label),
        )
}

impl Render for Basic {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .gap_6()
            .bg(rgb(0xf5f8f7))
            .text_color(rgb(0x087965))
            .text_2xl()
            .child(labeled(IconName::Home, "Home"))
            .child(labeled(
                Icon::new(IconName::Heart)
                    .with_size(IconSize::Large)
                    .text_color(rgb(0xc64562)),
                "Heart",
            ))
            .child(labeled(
                Icon::new(IconName::Search).with_size(px(36.)),
                "Search",
            ))
            .child(labeled(
                Icon::from_data(embedded::Star.1).rotate(radians(0.25)),
                "Star",
            ))
    }
}

fn main() {
    gpui_platform::application()
        .with_assets(BasicAssets)
        .run(|cx| {
            let bounds = Bounds::centered(None, size(px(420.), px(180.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| Basic),
            )
            .detach_and_log_err(cx);
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit()
                }
            })
            .detach();
            cx.activate(true);
        });
}

#[::core::prelude::v1::test]
fn subset_only() {
    assert_eq!(BasicAssets.list("hugeicons/").unwrap().len(), 3);
    assert!(BasicAssets.load(IconName::Star.path()).unwrap().is_none());
    assert_eq!(
        BasicAssets
            .load(IconName::Search.path())
            .unwrap()
            .unwrap()
            .as_ref(),
        embedded::Search.1
    );
}

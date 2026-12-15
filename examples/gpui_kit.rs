//! A GPUI Fast toolbar with the app's own assets behind Hugeicons.
extern crate gpui_fast as gpui;
extern crate gpui_fast_platform as gpui_platform;

use gpui::{prelude::*, *};
use hugeicons_gpui::{HugeiconsAssets, Icon, IconName};
use std::borrow::Cow;

struct AppAssets;
const LOGO: &str = "app/mark.svg";
const MARK:&[u8]=br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24"><path d="M2 3h5v7h10V3h5v18h-5v-7H7v7H2z"/></svg>"#;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok((path == LOGO).then_some(Cow::Borrowed(MARK)))
    }
    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(if LOGO.starts_with(path) {
            vec![LOGO.into()]
        } else {
            vec![]
        })
    }
}

struct Toolbar {
    active: IconName,
}
impl Render for Toolbar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use IconName::*;
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_5()
            .bg(rgb(0xf5f8f7))
            .text_color(rgb(0x192c29))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(svg().path(LOGO).size(px(24.)).text_color(rgb(0x087968)))
                    .child("Hugeicons · GPUI Fast"),
            )
            .child(
                div().flex().gap_2().children(
                    [Home, Search, Folder, Heart, Settings]
                        .into_iter()
                        .enumerate()
                        .map(|(index, name)| {
                            let active = name == self.active;
                            div()
                                .id(("tool", index))
                                .size(px(50.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_lg()
                                .cursor_pointer()
                                .border_1()
                                .border_color(rgb(0xdce4e1))
                                .bg(rgb(if active { 0x087968 } else { 0xffffff }))
                                .text_color(rgb(if active { 0xffffff } else { 0x192c29 }))
                                .hover(|d| d.border_color(rgb(0x087968)))
                                .child(Icon::new(name).with_size(px(23.)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.active = name;
                                    cx.notify()
                                }))
                        }),
                ),
            )
            .child(
                div()
                    .text_sm()
                    .child(format!("IconName::{:?}", self.active)),
            )
    }
}
fn main() {
    gpui_platform::application()
        .with_assets(HugeiconsAssets.with_fallback(AppAssets))
        .run(|cx| {
            let bounds = Bounds::centered(None, size(px(460.), px(236.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| {
                    cx.new(|_| Toolbar {
                        active: IconName::Home,
                    })
                },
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
fn combined_assets() {
    let assets = HugeiconsAssets.with_fallback(AppAssets);
    assert_eq!(assets.load(LOGO).unwrap().unwrap().as_ref(), MARK);
    assert_eq!(assets.list("app/").unwrap().len(), 1);
    assert!(assets.load(IconName::Home.path()).unwrap().is_some());
    assert!(assets.load("missing").unwrap().is_none());
}

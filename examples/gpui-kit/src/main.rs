//! From examples/: `cargo run --locked -p demo-gpui-kit`.

use gpui_kit::{
    assets::Assets,
    component::{ActiveTheme, Icon, IconName, IconNamed, Sizable, button::*},
    prelude::*,
    *,
};
use hugeicons_gpui::HugeiconsAssets;

hugeicons_gpui::gpui_kit!(pub HugeIcon);

struct Toolbar {
    active: SharedString,
    name: SharedString,
    copied: bool,
}

impl Toolbar {
    fn icon_button(
        &self,
        id: &'static str,
        label: &'static str,
        name: &'static str,
        icon: impl IconNamed + Clone,
        cx: &mut Context<Self>,
    ) -> Button {
        let path = icon.clone().path();

        Button::new(id)
            .icon(Icon::new(icon))
            .label(label)
            .when(self.active == path, |button| button.primary())
            .on_click(cx.listener(move |view, _, _, cx| {
                view.active = path.clone();
                view.name = name.into();
                view.copied = false;
                cx.notify();
            }))
    }
}

impl Render for Toolbar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            // Header
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_xl()
                    .child(HugeIcon::Heart)
                    .child("Hugeicons × GPUI Kit")
                    .child(IconName::Heart),
            )
            // GPUI Kit icons
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child("GPUI Kit"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(self.icon_button(
                                "kit-search",
                                "Search",
                                "IconName::Search",
                                IconName::Search,
                                cx,
                            ))
                            .child(self.icon_button(
                                "kit-folder",
                                "Folder",
                                "IconName::Folder",
                                IconName::Folder,
                                cx,
                            ))
                            .child(self.icon_button(
                                "kit-calendar",
                                "Calendar",
                                "IconName::Calendar",
                                IconName::Calendar,
                                cx,
                            ))
                            .child(self.icon_button(
                                "kit-heart",
                                "Heart",
                                "IconName::Heart",
                                IconName::Heart,
                                cx,
                            ))
                            .child(self.icon_button(
                                "kit-settings",
                                "Settings",
                                "IconName::Settings",
                                IconName::Settings,
                                cx,
                            )),
                    ),
            )
            // Hugeicons
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child("Hugeicons"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(self.icon_button(
                                "huge-search",
                                "Search",
                                "HugeIcon::Search",
                                HugeIcon::Search,
                                cx,
                            ))
                            .child(self.icon_button(
                                "huge-folder",
                                "Folder",
                                "HugeIcon::Folder",
                                HugeIcon::Folder,
                                cx,
                            ))
                            .child(self.icon_button(
                                "huge-calendar",
                                "Calendar",
                                "HugeIcon::Calendar",
                                HugeIcon::Calendar,
                                cx,
                            ))
                            .child(self.icon_button(
                                "huge-heart",
                                "Heart",
                                "HugeIcon::Heart",
                                HugeIcon::Heart,
                                cx,
                            ))
                            .child(self.icon_button(
                                "huge-settings",
                                "Settings",
                                "HugeIcon::Settings",
                                HugeIcon::Settings,
                                cx,
                            )),
                    ),
            )
            // Selected icon preview
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .px_4()
                    .py_3()
                    .rounded_lg()
                    .bg(cx.theme().muted)
                    .child(Icon::default().path(self.active.clone()).with_size(px(48.)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .w(px(240.))
                            .child(self.name.clone())
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(self.active.clone()),
                            ),
                    )
                    .child(
                        Button::new("copy")
                            .when(self.copied, |button| {
                                button.icon(IconName::Check).label("Copied")
                            })
                            .when(!self.copied, |button| {
                                button.icon(HugeIcon::Copy).label("Copy")
                            })
                            .on_click(cx.listener(|view, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(
                                    view.name.to_string(),
                                ));
                                view.copied = true;
                                cx.notify();
                            })),
                    ),
            )
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(HugeiconsAssets.with_fallback(Assets))
        .run(|cx| {
            gpui_kit::init(cx);

            let bounds = Bounds::centered(None, size(px(720.), px(420.)), cx);

            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                cx,
                |_, cx| {
                    cx.new(|_| Toolbar {
                        active: HugeIcon::Search.path().into(),
                        name: "HugeIcon::Search".into(),
                        copied: false,
                    })
                },
            )
            .detach_and_log_err(cx);

            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            cx.activate(true);
        });
}

#[::core::prelude::v1::test]
fn mixed_icon_assets() {
    let assets = HugeiconsAssets.with_fallback(Assets);

    for icon in [
        IconName::Search,
        IconName::Folder,
        IconName::Calendar,
        IconName::Heart,
        IconName::Settings,
        IconName::Check,
    ] {
        let path = icon.path();

        assert!(path.starts_with("icons/"));

        let svg = assets.load(&path).unwrap().unwrap();

        assert!(!svg.is_empty());
        assert_eq!(svg, Assets.load(&path).unwrap().unwrap());
    }

    for icon in [
        HugeIcon::Search,
        HugeIcon::Folder,
        HugeIcon::Calendar,
        HugeIcon::Heart,
        HugeIcon::Settings,
        HugeIcon::Copy,
    ] {
        let path = icon.path();

        assert!(path.starts_with("hugeicons/"));

        let svg = assets.load(&path).unwrap().unwrap();

        assert!(!svg.is_empty());
        assert_eq!(svg, HugeiconsAssets.load(&path).unwrap().unwrap());
    }
}

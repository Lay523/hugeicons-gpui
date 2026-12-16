//! From examples/: `cargo run --locked --bin preview`.
use gpui::{prelude::*, *};
use hugeicons_gpui::{HugeiconsAssets, Icon, IconName};
use std::ops::Range;

const ACCENT: u32 = 0x087968;
const INK: u32 = 0x192c29;
const MUTED: u32 = 0x62716e;
const MINT: u32 = 0xe1f5ef;
const LINE: u32 = 0xdce4e1;

// Show common icons first, using their actual Rust names.
const FAVORITES: &[IconName] = &{
    use IconName::*;
    [
        Search, Home, Calendar, Clock, Folder, Mail, Camera, Heart, Star, Bookmark, Bell, Globe,
        User, Lock, Download, Upload, Link, Settings,
    ]
};

struct Entry {
    icon: IconName,
    name: String,
    label: SharedString,
    search: String,
    bytes: std::cell::OnceCell<String>,
}

fn catalog() -> Vec<Entry> {
    FAVORITES
        .iter()
        .chain(IconName::ALL.iter().filter(|i| !FAVORITES.contains(i)))
        .map(|&icon| {
            let name = format!("{icon:?}");
            Entry {
                icon,
                label: name.clone().into(),
                search: format!("{} {}", name, icon.path()).to_ascii_lowercase(),
                bytes: Default::default(),
                name,
            }
        })
        .collect()
}

fn matches(items: &[Entry], query: &str) -> Vec<usize> {
    let q = query.trim().to_ascii_lowercase();
    let q = q.strip_prefix("iconname::").unwrap_or(&q);
    items
        .iter()
        .enumerate()
        .filter_map(|(i, item)| item.search.contains(q).then_some(i))
        .collect()
}

struct Preview {
    items: Vec<Entry>,
    results: Vec<usize>,
    selected: usize,
    query: String,
    copied: bool,
    pixels: u32,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
}

fn columns(window: &Window) -> usize {
    ((f32::from(window.viewport_size().width) - 46.) / 132.)
        .floor()
        .max(1.) as usize
}

impl Preview {
    fn new(focus: FocusHandle) -> Self {
        let items = catalog();
        Self {
            results: (0..items.len()).collect(),
            items,
            selected: 0,
            query: String::new(),
            copied: false,
            pixels: 48,
            focus,
            scroll: UniformListScrollHandle::new(),
        }
    }

    fn filter(&mut self, cx: &mut Context<Self>) {
        self.results = matches(&self.items, &self.query);
        self.selected = 0;
        self.copied = false;
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        if let Some(&i) = self.results.get(self.selected) {
            cx.write_to_clipboard(ClipboardItem::new_string(format!(
                "IconName::{}",
                self.items[i].name
            )));
            self.copied = true;
            cx.notify();
        }
    }

    fn key(&mut self, event: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let k = &event.keystroke;
        let command = k.modifiers.platform || k.modifiers.control;
        let cols = columns(w);
        match k.key.as_str() {
            "c" if command => return self.copy(cx),
            "v" if command => {
                if let Some(text) = cx.read_from_clipboard().and_then(|clip| clip.text()) {
                    self.query.push_str(text.trim());
                }
            }
            "escape" => self.query.clear(),
            "backspace" if command => self.query.clear(),
            "backspace" => {
                self.query.pop();
            }
            "enter" => return self.copy(cx),
            key @ ("up" | "down" | "left" | "right" | "home" | "end") => {
                if self.results.is_empty() {
                    return;
                }
                let last = self.results.len() - 1;
                self.selected = match key {
                    "up" => self.selected.saturating_sub(cols),
                    "down" => (self.selected + cols).min(last),
                    "left" => self.selected.saturating_sub(1),
                    "right" => (self.selected + 1).min(last),
                    "home" => 0,
                    _ => last,
                };
                self.scroll
                    .scroll_to_item(self.selected / cols, ScrollStrategy::Nearest);
                self.copied = false;
                cx.notify();
                return;
            }
            _ if command || k.modifiers.alt => return,
            "space" => self.query.push(' '),
            _ => {
                let Some(text) = k
                    .key_char
                    .as_deref()
                    .or_else(|| (k.key.len() == 1).then_some(k.key.as_str()))
                else {
                    return;
                };
                if text.chars().any(char::is_control) {
                    return;
                }
                self.query.push_str(text);
            }
        }
        self.filter(cx);
    }

    fn rows(&self, range: Range<usize>, cols: usize, cx: &Context<Self>) -> Vec<Div> {
        range
            .map(|row| {
                let start = row * cols;
                let mut line = div().w_full().h(px(105.)).flex().gap(px(10.)).pb(px(10.));
                for pos in start..start + cols {
                    let Some(&index) = self.results.get(pos) else {
                        line = line.child(div().flex_1().min_w_0());
                        continue;
                    };
                    let item = &self.items[index];
                    let active = pos == self.selected;
                    line = line.child(
                        div()
                            .id(("item", index))
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .flex_col()
                            .justify_center()
                            .items_center()
                            .gap(px(10.))
                            .rounded(px(11.))
                            .border_1()
                            .border_color(rgb(if active { ACCENT } else { LINE }))
                            .bg(rgb(if active { MINT } else { 0xffffff }))
                            .text_color(rgb(if active { ACCENT } else { INK }))
                            .cursor_pointer()
                            .hover(|d| d.border_color(rgb(ACCENT)))
                            .child(Icon::new(item.icon).with_size(px(26.)))
                            .child(
                                div()
                                    .max_w_full()
                                    .px_1()
                                    .truncate()
                                    .text_size(px(11.))
                                    .child(item.label.clone()),
                            )
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.selected = pos;
                                this.copied = false;
                                window.focus(&this.focus, cx);
                                cx.notify()
                            })),
                    );
                }
                line
            })
            .collect()
    }

    fn footer(&self, cx: &Context<Self>) -> Div {
        let footer = div()
            .flex()
            .items_center()
            .gap(px(14.))
            .border_t_1()
            .border_color(rgb(LINE))
            .pt(px(13.))
            .flex_shrink_0();
        let Some(&index) = self.results.get(self.selected) else {
            return footer.child("Press Esc to clear the search");
        };
        let item = &self.items[index];
        let sizes = div()
            .flex()
            .gap(px(5.))
            .children([16, 24, 32, 48].into_iter().map(|n| {
                let active = n == self.pixels;
                div()
                    .id(("size", n as usize))
                    .size(px(37.))
                    .rounded_md()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgb(if active { INK } else { 0xeaf0ee }))
                    .text_color(rgb(if active { 0xffffff } else { MUTED }))
                    .cursor_pointer()
                    .hover(|d| d.bg(rgb(ACCENT)).text_color(white()))
                    .child(n.to_string())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.pixels = n;
                        cx.notify()
                    }))
            }));
        footer
            .child(
                div()
                    .size(px(72.))
                    .rounded_xl()
                    .bg(rgb(0xd9f3eb))
                    .text_color(rgb(ACCENT))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Icon::new(item.icon).with_size(px(self.pixels as f32))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(16.))
                            .child(format!("IconName::{}", item.name)),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(12.))
                            .text_color(rgb(MUTED))
                            .child(format!(
                                "{} px   /   {}   /   {}",
                                self.pixels,
                                item.bytes.get_or_init(|| {
                                    match HugeiconsAssets.load(item.icon.path()) {
                                        Ok(Some(data)) => format!("{} bytes", data.len()),
                                        _ => "SVG unavailable".to_string(),
                                    }
                                }),
                                item.icon.path().trim_start_matches("hugeicons/")
                            )),
                    ),
            )
            .child(sizes)
            .child(
                div()
                    .id("copy")
                    .w(px(118.))
                    .h(px(45.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_lg()
                    .bg(rgb(ACCENT))
                    .text_color(white())
                    .cursor_pointer()
                    .hover(|d| d.bg(rgb(0x056256)))
                    .child(if self.copied { "Copied!" } else { "Copy name" })
                    .on_click(cx.listener(|this, _, _, cx| this.copy(cx))),
            )
    }
}

impl Render for Preview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let cols = columns(window);
        let count = self.results.len();
        let empty = self.query.is_empty();
        let search = div()
            .id("search")
            .flex()
            .items_center()
            .gap_3()
            .px_4()
            .h(px(44.))
            .flex_shrink_0()
            .rounded_lg()
            .border_1()
            .border_color(rgb(if empty { LINE } else { ACCENT }))
            .bg(white())
            .cursor_text()
            .on_click(cx.listener(|this, _, w, cx| w.focus(&this.focus, cx)))
            .child(
                Icon::new(IconName::Search)
                    .with_size(px(19.))
                    .text_color(rgb(ACCENT)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(rgb(if empty { MUTED } else { INK }))
                    .child(if empty {
                        "Type to search by name or SVG path".to_owned()
                    } else {
                        format!("{}│", self.query)
                    }),
            )
            .when(!empty, |d| {
                d.child(
                    div()
                        .id("clear")
                        .cursor_pointer()
                        .text_color(rgb(ACCENT))
                        .child("Clear")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.query.clear();
                            this.filter(cx)
                        })),
                )
            });
        div()
            .size_full()
            .flex()
            .flex_col()
            .px(px(28.))
            .pt(px(26.))
            .pb(px(22.))
            .gap(px(15.))
            .bg(rgb(0xf5f8f7))
            .text_color(rgb(INK))
            .text_size(px(14.))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(40.))
                    .flex_shrink_0()
                    .child(div().text_size(px(26.)).child("Hugeicons"))
                    .child(
                        div()
                            .text_color(rgb(MUTED))
                            .child(format!("GPUI   /   {count} icons")),
                    ),
            )
            .child(search)
            .child(div().flex_1().min_h_0().overflow_hidden().when_else(
                count == 0,
                |d| {
                    d.flex()
                        .items_center()
                        .justify_center()
                        .text_color(rgb(MUTED))
                        .child("No matching icons")
                },
                |d| {
                    d.child(
                        uniform_list(
                            "catalog",
                            count.div_ceil(cols),
                            cx.processor(move |this, range, _, cx| this.rows(range, cols, cx)),
                        )
                        .track_scroll(&self.scroll)
                        .size_full(),
                    )
                },
            ))
            .child(self.footer(cx))
    }
}

fn main() {
    gpui_platform::application()
        .with_assets(HugeiconsAssets)
        .run(|cx| {
            let bounds = Bounds::centered(None, size(px(846.), px(676.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(660.), px(460.))),
                    ..Default::default()
                },
                |window, cx| {
                    cx.new(|cx| {
                        let focus = cx.focus_handle();
                        window.focus(&focus, cx);
                        Preview::new(focus)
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

#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn full_catalog_and_search() {
        let items = catalog();
        assert_eq!(items.len(), IconName::ALL.len());
        assert_eq!(
            items
                .iter()
                .map(|x| x.icon)
                .collect::<std::collections::HashSet<_>>()
                .len(),
            items.len()
        );
        assert_eq!(items[0].icon, IconName::Search);
        assert_eq!(matches(&items, "hugeicons/search-01.svg"), vec![0]);
        assert_eq!(matches(&items, "IconName::SEARCH")[0], 0);
        assert!(matches(&items, "no-such-icon-00000").is_empty());
    }
}

#[::core::prelude::v1::test]
fn all_paths_are_available() {
    let paths = HugeiconsAssets.list("hugeicons/").unwrap();
    assert_eq!(paths.len(), IconName::ALL.len());
    for icon in IconName::ALL {
        assert!(
            !HugeiconsAssets
                .load(icon.path())
                .unwrap()
                .unwrap()
                .is_empty()
        );
    }
}

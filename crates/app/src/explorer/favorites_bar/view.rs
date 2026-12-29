use super::super::DraggedFiles;
use super::*;
use crate::assets::{Icon, tinted};
use crate::theme;
use gpui::{
    AnyElement, ClickEvent, Div, ExternalPaths, MouseButton, MouseDownEvent, Stateful, anchored,
    deferred, div, point, prelude::*, px,
};

#[derive(Clone)]
struct Moving(Key, u64);
struct Ghost(String);
impl Render for Ghost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .rounded_md()
            .shadow_md()
            .bg(theme::overlay())
            .px_2()
            .py_1()
            .text_color(theme::text())
            .child(self.0.clone())
    }
}
fn button(id: impl Into<gpui::ElementId>, text: impl Into<gpui::SharedString>) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .cursor_pointer()
        .px_2()
        .py_1()
        .rounded_md()
        .text_size(theme::fs_14())
        .text_color(theme::text())
        .hover(|s| s.bg(theme::wash()))
        .child(text.into())
}
impl Explorer {
    fn drop_here(el: Stateful<Div>, parent: Key, at: usize, cx: &Context<Self>) -> Stateful<Div> {
        let target = parent.clone();
        let dest = parent.clone();
        let weak = cx.weak_entity();
        el.drag_over::<Moving>(|s, _, _, _| s.bg(theme::selection()))
            .on_drag_move(|ev: &gpui::DragMoveEvent<ExternalPaths>, _, _| {
                if ev.bounds.contains(&ev.event.position) {
                    use crate::platform::{DropEffect, sys};
                    sys::show_drop_effect(
                        [DropEffect::Link, DropEffect::Copy]
                            .into_iter()
                            .find(|e| sys::drop_allows(*e)),
                    );
                }
            })
            .drag_over::<DraggedFiles>(|s, _, _, _| s.bg(theme::selection()))
            .drag_over::<ExternalPaths>(|s, _, _, _| s.bg(theme::selection()))
            .on_drop(cx.listener(move |this, m: &Moving, _, cx| {
                cx.stop_propagation();
                if cx.global::<Book>().revision == m.1 {
                    this.change_book(cx, |tree| relocate(tree, &m.0, target.clone(), at))
                }
            }))
            .on_drop(move |drag: &DraggedFiles, _, cx| {
                cx.stop_propagation();
                if drag.recycled.is_some() {
                    return;
                }
                let paths = drag.paths(cx);
                let _ = weak.update(cx, |this, cx| this.add_links(dest.clone(), at, paths, cx));
            })
            .on_drop(cx.listener(move |this, drag: &ExternalPaths, _, cx| {
                cx.stop_propagation();
                this.add_links(parent.clone(), at, drag.paths().to_vec(), cx);
            }))
    }
    fn bookmark_rows(
        items: &Tree,
        parent: Key,
        horizontal: bool,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let mut rows = vec![];
        let rev = cx.global::<Book>().revision;
        let font = if horizontal {
            SettingsStore::try_global(cx).map_or(theme::fs_14(), |store| {
                theme::scaled_px(store.read(cx).settings.bookmark_font.clamp(12, 16) as f32)
            })
        } else {
            theme::fs_14()
        };
        for (i, item) in items.iter().enumerate() {
            let mut key = parent.clone();
            key.push(i);
            let group = matches!(item.target, Target::Group(_));
            let right = key.clone();
            let open = key.clone();
            let name = item.name.clone();
            let row = div()
                .id(("bookmark", i))
                .flex_none()
                .flex()
                .items_center()
                .gap_1()
                .px_1()
                .py_1()
                .rounded_md()
                .cursor_pointer()
                .hover(|s| s.bg(theme::wash()))
                .text_color(theme::text())
                .text_size(font)
                .child(icons::visual(item, cx))
                .child(div().min_w_0().truncate().child(item.name.clone()))
                .when(group, |d| {
                    d.child(
                        gpui::svg()
                            .path(Icon::ChevronRight.path())
                            .size(theme::icon_sm())
                            .text_color(theme::text_muted())
                            .when(horizontal, |s| {
                                s.with_transformation(gpui::Transformation::rotate(
                                    gpui::percentage(0.25),
                                ))
                            }),
                    )
                })
                .debug_selector(move || {
                    format!("bookmark-{}-{i}", if horizontal { "bar" } else { "drop" })
                })
                .max_w(px(if horizontal { 185. } else { 240. }))
                .truncate()
                .on_click(cx.listener(move |this, e: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    let p = e.position();
                    let pos = if !horizontal && let Some(menu) = &this.bookmarks.popup {
                        menu.pos
                    } else {
                        point(p.x - px(12.), p.y + px(14.))
                    };
                    this.open_bookmark(open.clone(), pos, cx)
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.popup(Menu::Actions(right.clone()), e.position, cx)
                    }),
                )
                .on_drag(Moving(key.clone(), rev), move |_, _, _, cx| {
                    cx.new(|_| Ghost(name.clone()))
                });
            let gap = div()
                .id(("before-bookmark", i))
                .flex_none()
                .when_else(
                    horizontal,
                    |d| d.w(px(9.)).h(px(25.)),
                    |d| d.h(px(6.)).w_full(),
                )
                .drag_over::<Moving>(|s, _, _, _| s.bg(theme::signal()));
            let gap = Self::drop_here(gap, parent.clone(), i, cx);
            let row = if group {
                Self::drop_here(row, key, usize::MAX, cx)
            } else {
                Self::drop_here(row, parent.clone(), i, cx)
            };
            // Keep the insertion target with its bookmark across line breaks.
            if horizontal {
                rows.push(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .h(theme::scaled_px(34.))
                        .max_w_full()
                        .child(gap)
                        .child(row)
                        .into_any_element(),
                );
            } else {
                rows.push(gap.into_any_element());
                rows.push(row.into_any_element());
            }
        }
        // Empty strip space already appends. An extra end marker can wrap to a blank line.
        if !horizontal {
            let end = div().id("bookmark-end").flex_none().h(px(10.)).w_full();
            rows.push(Self::drop_here(end, parent, usize::MAX, cx).into_any_element());
        }
        rows
    }
    pub(in crate::explorer) fn bookmarks_bar(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.init_book(cx);
        icons::request(self, self.bookmarks.popup.as_ref(), cx);
        let limit = SettingsStore::try_global(cx)
            .map_or(2, |store| store.read(cx).settings.bookmark_rows.clamp(1, 4));
        let bar = div()
            .id("bookmarks")
            .flex()
            .items_center()
            .flex_none()
            .min_h(theme::scaled_px(34.) + px(1.))
            .debug_selector(|| "bookmarks".into())
            .px_2()
            .border_b_1()
            .border_color(theme::line())
            .text_size(theme::fs_14())
            .text_color(theme::text_muted());
        let Some(book) = cx.try_global::<Book>() else {
            return bar
                .child(
                    self.bookmarks
                        .error
                        .clone()
                        .unwrap_or_else(|| "正在讀取我的最愛…".into()),
                )
                .into_any_element();
        };
        let rows = Self::bookmark_rows(&book.tree, vec![], true, cx);
        let popup = self
            .bookmarks
            .popup
            .clone()
            .filter(|m| m.revision == book.revision);
        let plus = button("add-bookmark", "")
            .flex()
            .items_center()
            .child(tinted(Icon::Plus, theme::icon(), theme::text_muted()))
            .debug_selector(|| "bookmark-plus".into())
            .on_click(cx.listener(|this, e: &ClickEvent, _, cx| {
                this.popup(Menu::Actions(vec![]), e.position(), cx)
            }));
        let all = button("all-bookmarks", "")
            .flex()
            .items_center()
            .child(tinted(Icon::More, theme::icon(), theme::text_muted()))
            .on_click(cx.listener(|this, e: &ClickEvent, _, cx| {
                this.popup(Menu::Group(vec![]), e.position(), cx)
            }));
        bar.on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, e: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.popup(Menu::Actions(vec![]), e.position, cx)
            }),
        )
        .child(Self::drop_here(
            div()
                .id("bookmark-strip")
                .max_h(theme::scaled_px(34. * limit as f32))
                .flex()
                .flex_1()
                .min_w_0()
                .flex_wrap()
                .content_start()
                .overflow_hidden()
                .overflow_y_scroll()
                .items_center()
                .children(rows),
            vec![],
            usize::MAX,
            cx,
        ))
        .child(Self::drop_here(plus, vec![], usize::MAX, cx))
        .child(all)
        .children(popup.map(|m| Self::bookmark_menu(m, cx)))
        .into_any_element()
    }
    fn bookmark_menu(menu: Popup, cx: &Context<Self>) -> AnyElement {
        use Operation::*;
        let pos = menu.pos;
        let mut previous = None;
        let mut panel = div()
            .id("bookmark-popup")
            .occlude()
            .flex()
            .flex_col()
            .w(px(252.))
            .max_h(px(430.))
            .overflow_y_scroll()
            .rounded(theme::r_12())
            .p_2()
            .bg(theme::overlay())
            .shadow(theme::elev_menu())
            .text_color(theme::text())
            .text_size(theme::fs_14());
        let tree = &cx.global::<Book>().tree;
        let action = |label: &'static str, op: Operation, key: &Key| {
            let key = key.clone();
            button(label, label)
                .debug_selector(move || format!("bookmark-{label}"))
                .on_click(cx.listener(move |this, _: &ClickEvent, w, cx| {
                    cx.stop_propagation();
                    this.run_bookmark(Action(op, key.clone()), pos, w, cx)
                }))
        };
        let cancel = button("close-bookmarks", "取消").on_click(cx.listener(
            |this, _: &ClickEvent, window, cx| {
                window.focus(&this.list_focus, cx);
                this.bookmarks.popup = None;
                cx.notify()
            },
        ));
        match menu.kind {
            Menu::Group(key) => {
                let items = if let Some(Entry {
                    name,
                    target: Target::Group(children),
                }) = get(tree, &key)
                {
                    let mut parent = key.clone();
                    parent.pop();
                    if let Some(Entry {
                        target: Target::Group(siblings),
                        ..
                    }) = get(tree, &parent)
                    {
                        previous = Some(
                            div()
                                .id("parent-bookmarks")
                                .occlude()
                                .flex()
                                .flex_col()
                                .w(px(246.))
                                .max_h(px(430.))
                                .overflow_y_scroll()
                                .rounded_lg()
                                .p_2()
                                .bg(theme::overlay())
                                .shadow(theme::elev_menu())
                                .children(Self::bookmark_rows(siblings, parent.clone(), false, cx)),
                        );
                    }
                    panel = panel.child(action("‹  上一層", Back, &parent)).child(
                        div()
                            .truncate()
                            .px_2()
                            .text_color(theme::signal())
                            .child(name.clone()),
                    );
                    children
                } else {
                    tree
                };
                panel = panel
                    .children(Self::bookmark_rows(items, key.clone(), false, cx))
                    .child(action("＋  加入檔案", Pick, &key))
                    .child(action("＋  選擇資料夾", Folder, &key))
                    .child(action("＋  加入目前資料夾", Current, &key))
                    .child(action("＋  新增分類資料夾", New, &key));
            }
            Menu::Actions(key) => {
                let entry = get(tree, &key);
                if let Some(e) = entry {
                    panel = panel
                        .child(
                            div()
                                .truncate()
                                .px_2()
                                .text_color(theme::signal())
                                .child(e.name.clone()),
                        )
                        .child(action("開啟", Open, &key))
                        .child(action("重新命名", Rename, &key));
                    if matches!(e.target, Target::Link(_)) {
                        panel = panel.child(action("編輯路徑", Path, &key))
                    } else {
                        panel = panel.child(action("解散分類，保留所有書籤", Unpack, &key))
                    }
                    panel = panel.child(action("從我的最愛移除", Remove, &key));
                }
                if entry.is_none_or(|e| matches!(e.target, Target::Group(_))) {
                    panel = panel
                        .child(action("加入檔案…", Pick, &key))
                        .child(action("選擇資料夾…", Folder, &key))
                        .child(action("加入目前資料夾", Current, &key))
                        .child(action("輸入檔案或資料夾路徑", Add, &key))
                        .child(action("新增分類資料夾", New, &key));
                }
            }
            Menu::Confirm(key) => {
                panel = panel
                    .child("移除此最愛及其中的所有捷徑？實際檔案不會變動。")
                    .child(action("確定移除", Delete, &key))
                    .child(cancel);
            }
            Menu::Edit(a, input) => {
                let title = match a.0 {
                    New => "新增分類資料夾",
                    Rename => "重新命名最愛",
                    _ => "檔案或資料夾完整路徑",
                };
                panel = panel
                    .w(px(390.))
                    .gap_2()
                    .child(title)
                    .child(input.clone())
                    .child(
                        div().flex().justify_end().gap_2().child(cancel).child(
                            button("save-bookmark", "確定")
                                .debug_selector(|| "bookmark-save".into())
                                .bg(theme::selection())
                                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                    let value = input.read(cx).text().to_owned();
                                    this.submit_bookmark(a.clone(), value, cx);
                                    if this.bookmarks.popup.is_none() {
                                        window.focus(&this.list_focus, cx)
                                    }
                                })),
                        ),
                    );
            }
        }
        deferred(
            anchored()
                .position(pos)
                .snap_to_window_with_margin(theme::s_8())
                .child(
                    div()
                        .id("bookmark-popup-frame")
                        .flex()
                        .items_start()
                        .on_mouse_down_out(cx.listener(|this, _: &MouseDownEvent, window, cx| {
                            if let Some(Popup {
                                kind: Menu::Edit(_, input),
                                ..
                            }) = &this.bookmarks.popup
                                && input.focus_handle(cx).is_focused(window)
                            {
                                window.focus(&this.list_focus, cx);
                            }
                            this.bookmarks.popup = None;
                            cx.notify()
                        }))
                        .children(previous)
                        .child(panel),
                ),
        )
        .with_priority(3)
        .into_any_element()
    }
}

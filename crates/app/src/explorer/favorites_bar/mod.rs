mod html;
mod icons;
mod model;
#[cfg(test)]
mod tests;
mod view;
use super::{Explorer, NavKind, SettingsStore};
use crate::text_input::TextInput;
use gpui::{AppContext, Context, Entity, Focusable, Global, Pixels, Point, Window};
use model::*;
use std::{
    fs,
    io::{self, Write},
    path::PathBuf,
};

struct Book {
    path: PathBuf,
    tree: Tree,
    revision: u64,
}
impl Global for Book {}
struct ManagerStatus(String);
impl Global for ManagerStatus {}
#[derive(Default)]
pub(super) struct Panel {
    input_events: Option<gpui::Subscription>,
    popup: Option<Popup>,
    error: Option<String>,
}
#[derive(Clone)]
struct Popup {
    pos: Point<Pixels>,
    revision: u64,
    kind: Menu,
}
#[derive(Clone)]
enum Menu {
    Group(Key),
    Actions(Key),
    Edit(Action, Entity<TextInput>),
    Confirm(Key),
}
#[derive(Clone, Copy)]
enum Operation {
    New,
    Rename,
    Path,
    Add,
    Export,
    Import,
    Current,
    Remove,
    Delete,
    Open,
    Back,
    Pick,
    Folder,
    Unpack,
}
#[derive(Clone)]
struct Action(Operation, Key);

impl Explorer {
    pub(crate) fn bookmark_status(cx: &gpui::App) -> String {
        cx.try_global::<ManagerStatus>()
            .map(|s| s.0.clone())
            .unwrap_or_else(|| "匯入 Clover 書籤時，保留原本的分類與順序。".into())
    }
    pub(crate) fn bookmark_transfer(
        &mut self,
        import: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.init_book(cx);
        if !cx.has_global::<Book>() {
            self.message("書籤尚未載入，請先開啟檔案清單", cx);
            return;
        }
        self.run_bookmark(
            Action(
                if import {
                    Operation::Import
                } else {
                    Operation::Export
                },
                vec![],
            ),
            gpui::point(gpui::px(0.), gpui::px(0.)),
            window,
            cx,
        );
    }
    fn init_book(&mut self, cx: &mut Context<Self>) {
        if cx.has_global::<Book>() || self.bookmarks.error.is_some() {
            return;
        }
        let Some(store) = SettingsStore::try_global(cx) else {
            return;
        };
        let store = store.read(cx);
        let st = &store.settings;
        if !store.loaded || (st.favorites.is_none() && self.places.is_empty()) {
            return;
        }
        let path = if cfg!(test) {
            PathBuf::new()
        } else {
            let Some(p) = crate::settings::default_path() else {
                self.bookmarks.error = Some("找不到設定目錄".into());
                return;
            };
            p.with_file_name("favorites.json")
        };
        let initial = || {
            st.tiles(&self.places)
                .into_iter()
                .chain(st.pinned.iter().cloned())
                .filter(|p| p.is_absolute())
                .map(|p| {
                    let name = st.favorite_name(&p);
                    let mut e = Entry::link(p);
                    if let Some(n) = name {
                        e.name = n.to_owned()
                    }
                    e
                })
                .collect()
        };
        let result = if cfg!(test) {
            Ok(initial())
        } else {
            load(&path, initial)
        };
        match result {
            Ok(tree) => cx.set_global(Book {
                path,
                tree,
                revision: 0,
            }),
            Err(e) => self.bookmarks.error = Some(format!("無法讀取我的最愛，已停止寫入：{e}")),
        }
    }
    fn message(&mut self, s: impl Into<String>, cx: &mut Context<Self>) {
        let s = s.into();
        cx.set_global(ManagerStatus(s.clone()));
        cx.refresh_windows();
        self.notice.text = Some(s);
        cx.notify()
    }
    fn change_book(&mut self, cx: &mut Context<Self>, apply: impl FnOnce(&mut Tree) -> Option<()>) {
        self.init_book(cx);
        let Some(book) = cx.try_global::<Book>() else {
            self.message("我的最愛尚未就緒", cx);
            return;
        };
        let mut tree = book.tree.clone();
        if apply(&mut tree).is_none() {
            self.message("無法移到這個位置", cx);
            return;
        }
        if !cfg!(test)
            && let Err(e) = save(&book.path, &tree)
        {
            self.message(format!("無法儲存我的最愛：{e}"), cx);
            return;
        }
        let book = cx.global_mut::<Book>();
        book.tree = tree;
        book.revision += 1;
        icons::prune(cx);
        self.bookmarks.popup = None;
        cx.refresh_windows();
        cx.notify()
    }
    pub(crate) fn bookmark_targets(&mut self, targets: &[(PathBuf, bool)], cx: &mut Context<Self>) {
        let paths = if targets.is_empty() {
            self.current_path()
                .map(|p| p.to_owned())
                .into_iter()
                .collect()
        } else {
            targets.iter().map(|(p, _)| p.clone()).collect()
        };
        self.add_links(vec![], usize::MAX, paths, cx)
    }
    fn add_links(&mut self, parent: Key, at: usize, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        if paths.is_empty() || paths.iter().any(|p| !p.is_absolute()) {
            self.message("請選擇本機檔案或資料夾", cx);
            return;
        }
        self.change_book(cx, |tree| {
            let items = list(tree, &parent)?;
            let i = at.min(items.len());
            items.splice(i..i, paths.into_iter().map(Entry::link));
            Some(())
        })
    }
    fn popup(&mut self, kind: Menu, pos: Point<Pixels>, cx: &mut Context<Self>) {
        self.bookmarks.popup = Some(Popup {
            pos,
            kind,
            revision: cx.global::<Book>().revision,
        });
        cx.notify()
    }
    fn open_bookmark(&mut self, key: Key, pos: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(e) = get(&cx.global::<Book>().tree, &key) else {
            return;
        };
        let Target::Link(path) = &e.target else {
            self.popup(Menu::Group(key), pos, cx);
            return;
        };
        let path = path.clone();
        self.bookmarks.popup = None;
        cx.notify();
        let shell = self.services.shell.clone();
        cx.spawn(async move |this, cx| {
            let (tx, rx) = flume::bounded(1);
            super::spawn_thread("open-bookmark", move || {
                let _ = tx.send(match fs::metadata(&path) {
                    Ok(meta) if meta.is_dir() => Ok(Some(path)),
                    Ok(_) => shell
                        .open(&path, None)
                        .map(|_| None)
                        .map_err(|_| "無法使用預設程式開啟檔案"),
                    Err(_) => Err("找不到或無法存取路徑，已保留最愛"),
                });
            });
            let Ok(result) = rx.recv_async().await else {
                return;
            };
            let _ = this.update(cx, |this, cx| match result {
                Ok(Some(folder)) => this.navigate(folder, NavKind::New, cx),
                Ok(None) => (),
                Err(msg) => this.message(msg, cx),
            });
        })
        .detach();
    }
    fn pick_bookmark(&mut self, key: Key, import: bool, window: &Window, cx: &mut Context<Self>) {
        let request = crate::shell::PickRequest {
            folders: false,
            title: if import {
                "匯入我的最愛"
            } else {
                "加入檔案"
            }
            .into(),
            filter_name: if import {
                "HTML 書籤"
            } else {
                "所有檔案"
            }
            .into(),
            patterns: if import { "*.html;*.htm" } else { "*.*" }.into(),
            folder: self.current_path().map(|p| p.to_owned()),
        };
        let owner = Self::owner_from(window);
        let shell = self.services.shell.clone();
        let revision = cx.global::<Book>().revision;
        self.bookmarks.popup = None;
        cx.notify();
        let (tx, rx) = flume::bounded(1);
        super::spawn_thread("bookmark-picker", move || {
            let _ = tx.send(shell.pick_file(&request, owner));
        });
        cx.spawn(async move |this, cx| {
            let Ok(result) = rx.recv_async().await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                if cx.global::<Book>().revision != revision {
                    return;
                }
                match result {
                    Ok(Some(path)) if import => this.import_bookmarks(path, cx),
                    Ok(Some(path)) => this.add_links(key, usize::MAX, vec![path], cx),
                    Ok(None) => (),
                    Err(_) => this.message("無法開啟檔案選擇視窗", cx),
                }
            });
        })
        .detach()
    }
    fn import_bookmarks(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    use std::io::Read;
                    let mut data = String::new();
                    fs::File::open(path)?
                        .take(16_777_217)
                        .read_to_string(&mut data)?;
                    if data.len() > 16_777_216 {
                        return Err(io::Error::other("檔案超過 16 MB"));
                    }
                    html::import(&data)
                })
                .await;
            let _ = this.update(cx, |this, cx| match result {
                Ok((items, skip)) => {
                    let count = items.len();
                    let revision = cx.global::<Book>().revision;
                    this.change_book(cx, |tree| {
                        tree.extend(items);
                        Some(())
                    });
                    if revision != cx.global::<Book>().revision {
                        this.message(
                            format!("已加入 {count} 個頂層項目，略過 {skip} 個非檔案連結"),
                            cx,
                        )
                    }
                }
                Err(e) => this.message(format!("匯入失敗：{e}"), cx),
            });
        })
        .detach()
    }
    fn run_bookmark(
        &mut self,
        Action(op, key): Action,
        pos: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use Operation::*;
        match op {
            Open => self.open_bookmark(key, pos, cx),
            Unpack => self.change_book(cx, |tree| unpack(tree, &key)),
            Back => self.popup(Menu::Group(key), pos, cx),
            Current => {
                if let Some(p) = self.current_path() {
                    self.add_links(key, usize::MAX, vec![p.to_owned()], cx)
                }
            }
            Pick | Import => self.pick_bookmark(key, matches!(op, Import), window, cx),
            Folder => {
                let chooser = cx.prompt_for_paths(gpui::PathPromptOptions {
                    files: false,
                    directories: true,
                    multiple: true,
                    prompt: Some("選擇要加入的資料夾".into()),
                });
                let revision = cx.global::<Book>().revision;
                self.bookmarks.popup = None;
                cx.notify();
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(Some(paths))) = chooser.await {
                        let _ = this.update(cx, |this, cx| {
                            if revision == cx.global::<Book>().revision {
                                this.add_links(key, usize::MAX, paths, cx)
                            }
                        });
                    }
                })
                .detach();
            }
            Export => {
                let dir = self
                    .current_path()
                    .map(|p| p.to_owned())
                    .unwrap_or_else(crate::paths::home);
                let chooser = cx.prompt_for_new_path(&dir, Some("Arke-F.html"));
                let tree = cx.global::<Book>().tree.clone();
                self.bookmarks.popup = None;
                cx.notify();
                cx.spawn(async move |this, cx| {
                    let Ok(Ok(Some(mut path))) = chooser.await else {
                        return;
                    };
                    if path.extension().is_none() {
                        path.set_extension("html");
                    }
                    let result = cx
                        .background_executor()
                        .spawn(async move {
                            if !path.extension().is_some_and(|e| {
                                e.eq_ignore_ascii_case("html") || e.eq_ignore_ascii_case("htm")
                            }) {
                                return Err(io::Error::other("請使用 .html 副檔名"));
                            }
                            let data = html::export(&tree)?;
                            fs::File::create_new(path)?.write_all(data.as_bytes())
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| match result {
                        Ok(()) => this.message("已匯出 HTML 書籤", cx),
                        Err(e) => this.message(format!("匯出失敗，請使用未占用的檔名：{e}"), cx),
                    });
                })
                .detach();
            }
            Remove => self.popup(Menu::Confirm(key), pos, cx),
            Delete => self.change_book(cx, |tree| {
                let (&i, parent) = key.split_last()?;
                get(tree, &key)?;
                list(tree, parent)?.remove(i);
                Some(())
            }),
            _ => {
                let entry = get(&cx.global::<Book>().tree, &key);
                let value = match op {
                    Rename => entry.map(|e| e.name.clone()).unwrap_or_default(),
                    Path => match entry.map(|e| &e.target) {
                        Some(Target::Link(p)) => p.display().to_string(),
                        _ => return,
                    },
                    _ => String::new(),
                };
                let input = cx.new(|cx| {
                    let mut field = TextInput::new("請輸入內容", cx).key_stop();
                    field.set_text(value, cx);
                    field.select_all_text(cx);
                    field
                });
                self.bookmarks.input_events = Some(cx.subscribe_in(
                    &input,
                    window,
                    |this, input, event: &crate::text_input::InputEvent, window, cx| {
                        use crate::text_input::InputEvent;
                        let Some(Popup {
                            kind: Menu::Edit(action, field),
                            revision,
                            ..
                        }) = this.bookmarks.popup.clone()
                        else {
                            return;
                        };
                        if &field != input || revision != cx.global::<Book>().revision {
                            return;
                        }
                        match event {
                            InputEvent::Confirm => {
                                this.submit_bookmark(action, input.read(cx).text().to_owned(), cx);
                                if this.bookmarks.popup.is_none() {
                                    window.focus(&this.list_focus, cx)
                                }
                            }
                            InputEvent::Cancel => {
                                window.focus(&this.list_focus, cx);
                                this.bookmarks.popup = None;
                                cx.notify()
                            }
                            InputEvent::Changed => (),
                        }
                    },
                ));
                window.focus(&input.focus_handle(cx), cx);
                self.popup(Menu::Edit(Action(op, key), input), pos, cx)
            }
        }
    }
    fn submit_bookmark(&mut self, Action(op, key): Action, value: String, cx: &mut Context<Self>) {
        use Operation::*;
        let value = value.trim().to_owned();
        if value.is_empty() {
            self.message("請先輸入內容", cx);
            return;
        }
        let path = PathBuf::from(value.trim_matches('"'));
        if matches!(op, Path | Add) && !path.is_absolute() {
            self.message("請輸入完整路徑，包含磁碟機代號", cx);
            return;
        }
        match op {
            Add => self.add_links(key, usize::MAX, vec![path], cx),
            New => self.change_book(cx, |tree| {
                list(tree, &key)?.push(Entry::group(value));
                Some(())
            }),
            Rename | Path => self.change_book(cx, |tree| {
                let (&i, parent) = key.split_last()?;
                let e = list(tree, parent)?.get_mut(i)?;
                if matches!(op, Rename) {
                    e.name = value
                } else {
                    e.target = Target::Link(path)
                }
                Some(())
            }),
            _ => (),
        }
    }
}

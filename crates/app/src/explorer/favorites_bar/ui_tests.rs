use super::*;
use crate::settings::SettingsStore;

fn press(cx: &mut VisualTestContext, id: &str) {
    let at = bounds(cx, id).center();
    click(cx, at)
}

#[gpui::test]
fn bookmarks_ui_wrap_respects_limit(cx: &mut TestAppContext) {
    let (ws, _, cx) = window_and_shell(cx);
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    cx.update(|_, cx| {
        SettingsStore::global(cx).update(cx, |s, cx| {
            s.settings.favorites = Some(vec![p("long-bookmark-name")]);
            s.settings.pinned.clear();
            s.mark_loaded(cx);
        })
    });
    refresh(cx);
    let height = bounds(cx, "bookmarks").size.height;
    let width = bounds(cx, "bookmark-bar-0").size.width;
    let items = (0..45)
        .map(|i| (p(&format!("extra-long-bookmark-number-{i}")), false))
        .collect::<Vec<_>>();
    view.update(cx, |v, cx| v.bookmark_targets(&items, cx));
    refresh(cx);
    let two = bounds(cx, "bookmarks").size.height;
    assert!(two > height && two <= height * 2.0);
    assert!(bounds(cx, "bookmarks").bottom() <= bounds(cx, "path-bar").top());
    change(cx, |st| {
        st.bookmark_rows = 1;
        st.bookmark_font = 12;
    });
    refresh(cx);
    assert_eq!(bounds(cx, "bookmarks").size.height, height);
    assert!(bounds(cx, "bookmark-bar-0").size.width < width);
    change(cx, |st| st.bookmark_rows = 4);
    refresh(cx);
    assert!(bounds(cx, "bookmarks").size.height > two);
}

#[gpui::test]
fn bookmarks_ui_old_pins_and_drag_from_list(cx: &mut TestAppContext) {
    let (ws, shell, cx) = window_and_shell(cx);
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    cx.update(|_, cx| {
        SettingsStore::global(cx).update(cx, |s, cx| {
            s.settings.favorites = Some(vec![p("b")]);
            s.settings.pinned = vec![p("c")];
            s.settings.rename_favorite(&p("b"), "舊書籤", "b");
            s.mark_loaded(cx);
        })
    });
    refresh(cx);
    assert!(drawn(cx, "bookmark-bar-1"));
    assert!(!drawn(cx, "bookmark-bar-2"));
    assert!(bounds(cx, "bookmark-plus").bottom() <= bounds(cx, "path-bar").top());
    assert!(bounds(cx, "path-bar").bottom() <= bounds(cx, "row-0").top());
    let source = bounds(cx, "row-0");
    let dest = bounds(cx, "bookmark-plus").center();
    // A single-letter name leaves most of the row blank. Select it before dragging.
    let at = point(source.left() + px(60.), source.center().y);
    click(cx, at);
    assert_eq!(view.update(cx, |v, _| selected_names(v)), ["a"]);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(
        at + point(px(30.), px(4.)),
        Some(MouseButton::Left),
        Modifiers::none(),
    );
    refresh(cx);
    cx.update(|_, cx| assert!(cx.has_active_drag()));
    cx.simulate_mouse_move(dest, Some(MouseButton::Left), Modifiers::none());
    refresh(cx);
    cx.simulate_mouse_up(dest, MouseButton::Left, Modifiers::none());
    refresh(cx);
    assert!(drawn(cx, "bookmark-bar-2"));
    assert!(shell.ops().is_empty());
    let at = bounds(cx, "bookmark-bar-0").center();
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    refresh(cx);
    press(cx, "bookmark-重新命名");
    cx.simulate_input("新的名字");
    refresh(cx);
    press(cx, "bookmark-save");
    assert_eq!(current(cx).favorite_name(&p("b")), Some("舊書籤"));
    assert_eq!(current(cx).pinned, vec![p("c")]);
    assert!(shell.ops().is_empty());
    assert!(view.update(cx, |v, _| v.current_path()
        == Some(std::path::Path::new(r"C:\w"))));
}

#[gpui::test]
fn bookmarks_ui_group_and_file(cx: &mut TestAppContext) {
    let (ws, shell, cx) = window_and_shell(cx);
    cx.update(|_, cx| SettingsStore::global(cx).update(cx, |s, cx| s.mark_loaded(cx)));
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "places", |v| !v.places.is_empty());
    refresh(cx);
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("中文 #1.txt");
    std::fs::write(&file, b"intact").unwrap();
    view.update(cx, |v, cx| v.bookmark_targets(&[(file.clone(), false)], cx));
    refresh(cx);
    press(cx, "bookmark-plus");
    press(cx, "bookmark-新增分類資料夾");
    cx.simulate_input("工作");
    refresh(cx);
    press(cx, "bookmark-save");
    let source = bounds(cx, "bookmark-bar-1");
    let dest = bounds(cx, "bookmark-bar-2").center();
    pick_up(cx, source);
    cx.simulate_mouse_move(dest, Some(MouseButton::Left), Modifiers::none());
    refresh(cx);
    cx.simulate_mouse_up(dest, MouseButton::Left, Modifiers::none());
    refresh(cx);
    assert!(!drawn(cx, "bookmark-bar-2"));
    press(cx, "bookmark-bar-1");
    press(cx, "bookmark-drop-0");
    wait_until(cx, &view, "default application", |_| {
        shell.opened.lock().contains(&file)
    });
    let at = bounds(cx, "bookmark-bar-1").center();
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    refresh(cx);
    press(cx, "bookmark-從我的最愛移除");
    press(cx, "bookmark-確定移除");
    assert!(!drawn(cx, "bookmark-bar-1"));
    assert_eq!(std::fs::read(&file).unwrap(), b"intact");
}

#[gpui::test]
fn bookmarks_ui_folder(cx: &mut TestAppContext) {
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("測試");
    std::fs::create_dir(&folder).unwrap();
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\w", vec![]);
    fs.insert_dir(folder.clone(), vec![]);
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::new(FakeShell::default()), r"C:\w");
    cx.update(|_, cx| SettingsStore::global(cx).update(cx, |s, cx| s.mark_loaded(cx)));
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "places", |v| !v.places.is_empty());
    wait_until(cx, &view, "load", loaded(r"C:\w"));
    refresh(cx);
    view.update(cx, |v, cx| {
        v.bookmark_targets(&[(folder.clone(), true)], cx)
    });
    refresh(cx);
    press(cx, "bookmark-bar-1");
    wait_until(cx, &view, "folder", loaded(folder.to_str().unwrap()));
}

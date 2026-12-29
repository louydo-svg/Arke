use super::*;
#[test]
fn bookmark_display_settings_round_trip() {
    let mut s = crate::settings::Settings::default();
    assert_eq!((s.bookmark_rows, s.bookmark_font), (2, 14));
    s.bookmark_rows = 3;
    s.bookmark_font = 16;
    let saved = serde_json::to_vec(&s).unwrap();
    let read: crate::settings::Settings = serde_json::from_slice(&saved).unwrap();
    assert_eq!((read.bookmark_rows, read.bookmark_font), (3, 16));
}
#[test]
fn clover_toolbar_promotes_only_its_direct_children() {
    let s = r#"<DL><p><DT><H3 ADD_DATE="123">書籤列</H3><DL><p>
    <DT><A HREF="file:///D:/">D:\</A>
    <DT><H3>常用工具</H3><DL><DT><A HREF="file:///D:/tools/test.exe">工具</A></DL>
    <DT><A HREF="file:///D:/test.lnk">捷徑</A></DL></DL>"#;
    let (tree, skipped) = html::import(s).unwrap();
    assert_eq!(skipped, 0);
    assert_eq!(
        tree.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(),
        [r"D:\", "常用工具", "捷徑"]
    );
    assert_eq!(get(&tree, &[1, 0]).unwrap().name, "工具");
    let marked = s
        .replace("ADD_DATE", "PERSONAL_TOOLBAR_FOLDER='true' ADD_DATE")
        .replace("書籤列", "自訂名稱");
    assert_eq!(html::import(&marked).unwrap().0, tree);
    let original = vec![Entry {
        name: "書籤列".into(),
        target: Target::Group(tree.clone()),
    }];
    assert_eq!(
        html::import(&html::export(&original).unwrap()).unwrap().0,
        original
    );
    let mut before = original;
    unpack(&mut before, &[0]).unwrap();
    assert_eq!(before, tree);
}
fn sample(root: &std::path::Path) -> Tree {
    let mut tree = vec![
        Entry::group("工作 <&> \"分類\"".into()),
        Entry::link(root.join("名冊 #1%.xlsx")),
    ];
    list(&mut tree, &[0])
        .unwrap()
        .push(Entry::group("空資料夾".into()));
    tree
}
#[test]
fn html_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let mut tree = sample(dir.path());
    relocate(&mut tree, &[1], vec![0, 0], 0).unwrap();
    tree.push(Entry::link(dir.path().to_owned()));
    let s = html::export(&tree).unwrap();
    assert!(s.contains("&lt;&amp;&gt;"));
    assert_eq!(html::import(&s).unwrap(), (tree, 0));
}
#[test]
fn ignore_web_and_reject_broken() {
    let s = "<dl><dt><h3>測試</h3><dl><dt><a href='https://example.org'>網頁</a></dl></dl>";
    assert_eq!(
        html::import(s).unwrap(),
        (vec![Entry::group("測試".into())], 1)
    );
    assert!(html::import("<DL><H3>bad").is_err());
    assert!(html::import("text").is_err());
}
#[test]
fn reorder_and_prevent_cycles() {
    let dir = tempfile::tempdir().unwrap();
    let mut tree = sample(dir.path());
    let old = tree.clone();
    assert!(relocate(&mut tree, &[0], vec![0, 0], 0).is_none());
    assert_eq!(tree, old);
    relocate(&mut tree, &[0], vec![], 2).unwrap();
    assert_eq!(tree[0], old[1]);
    relocate(&mut tree, &[0], vec![1, 0], 0).unwrap();
    assert_eq!(get(&tree, &[0, 0, 0]), Some(&old[1]));
    relocate(&mut tree, &[0, 0, 0], vec![], 1).unwrap();
    assert_eq!(tree, old);
}
#[test]
fn import_once_restore_backup_and_leave_files_alone() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("favorites.json");
    let original = dir.path().join("名冊 #1%.xlsx");
    fs::write(&original, b"original").unwrap();
    let initial = sample(dir.path());
    let mut t = load(&path, || initial.clone()).unwrap();
    t[1].name = "改名".into();
    relocate(&mut t, &[1], vec![0], 0).unwrap();
    save(&path, &t).unwrap();
    assert_eq!(load(&path, || panic!()).unwrap(), t);
    save(&path, &vec![]).unwrap();
    assert!(load(&path, || panic!()).unwrap().is_empty());
    fs::write(&path, b"broken").unwrap();
    assert_eq!(load(&path, || panic!()).unwrap(), t);
    assert_eq!(fs::read(&original).unwrap(), b"original");
}
#[test]
fn malformed_without_backup_is_preserved() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("favorites.json");
    fs::write(&p, b"broken").unwrap();
    assert!(load(&p, || panic!()).is_err());
    assert_eq!(fs::read(p).unwrap(), b"broken");
}
#[test]
fn no_official_updates() {
    assert!(crate::build_info::RELEASES_REPO.is_empty());
}

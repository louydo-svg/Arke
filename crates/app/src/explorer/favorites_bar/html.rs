use super::model::*;
use std::{fmt::Write as _, io};
use url::Url;
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn unescape(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}
fn bad() -> io::Error {
    io::Error::other("無法辨識書籤 HTML，請檢查檔案格式與分類層數")
}
pub(super) fn export(tree: &Tree) -> io::Result<String> {
    fn write_items(out: &mut String, tree: &Tree) -> io::Result<()> {
        out.push_str("<DL><p>\n");
        for e in tree {
            let name = escape(&e.name);
            match &e.target {
                Target::Group(children) => {
                    writeln!(out, "<DT><H3>{name}</H3>").unwrap();
                    write_items(out, children)?;
                }
                Target::Link(path) => {
                    let href = Url::from_file_path(path).map_err(|_| bad())?;
                    writeln!(out, "<DT><A HREF=\"{}\">{name}</A>", escape(href.as_str())).unwrap();
                }
            }
        }
        out.push_str("</DL><p>\n");
        Ok(())
    }
    let mut out="<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n<TITLE>Arke-F 我的最愛</TITLE>\n<H1>我的最愛</H1>\n".to_owned();
    out.push_str("<META NAME=\"Arke-F\" CONTENT=\"1\">\n");
    write_items(&mut out, tree)?;
    Ok(out)
}
pub(super) fn import(s: &str) -> io::Result<(Tree, usize)> {
    let tags=regex::Regex::new(r#"(?is)<(/?dl)\b[^>]*>|<h3\b[^>]*>([^<]*)</h3\s*>|<a\s+[^>]*?\bhref\s*=\s*["']([^"']*)["'][^>]*>([^<]*)</a\s*>"#).unwrap();
    let mut tree = vec![];
    let mut stack = vec![];
    let mut group = None;
    let mut depth = 0;
    let mut skipped = 0;
    let mut toolbar = Vec::new();
    let marker =
        regex::Regex::new(r#"(?i)\bpersonal_toolbar_folder\s*=\s*["']?(true|1)\b"#).unwrap();
    for c in tags.captures_iter(s) {
        if let Some(t) = c.get(1) {
            if t.as_str().starts_with('/') {
                if depth == 0 || group.is_some() {
                    return Err(bad());
                }
                depth -= 1;
                if depth > 0 {
                    stack.pop();
                }
            } else {
                if depth > 24 {
                    return Err(bad());
                }
                if depth > 0 {
                    let items = list(&mut tree, &stack).ok_or_else(bad)?;
                    stack.push(items.len());
                    items.push(Entry::group(group.take().ok_or_else(bad)?));
                }
                depth += 1;
            }
        } else if let Some(name) = c.get(2) {
            if depth == 1 && marker.is_match(&c[0]) {
                toolbar.push(tree.len());
            }
            group = Some(unescape(name.as_str()));
        } else {
            let href = unescape(&c[3]);
            let Some(path) = Url::parse(&href)
                .ok()
                .filter(|u| u.scheme() == "file" && u.query().is_none() && u.fragment().is_none())
                .and_then(|u| u.to_file_path().ok())
            else {
                skipped += 1;
                continue;
            };
            let mut item = Entry::link(path);
            if !c[4].trim().is_empty() {
                item.name = unescape(&c[4]);
            }
            list(&mut tree, &stack).ok_or_else(bad)?.push(item);
        }
    }
    if depth != 0 || group.is_some() || tree.is_empty() {
        return Err(bad());
    }
    // Clover adds a toolbar container. Never promote ordinary user folders, including
    // one with the same name in our own exports, or recursively unpack its children.
    if !s.contains("<META NAME=\"Arke-F\" CONTENT=\"1\">") {
        if toolbar.is_empty()
            && tree.len() == 1
            && matches!(
                tree[0].name.trim().to_lowercase().as_str(),
                "書籤列"
                    | "書籤欄"
                    | "书签栏"
                    | "书签列"
                    | "bookmarks bar"
                    | "bookmarks toolbar"
                    | "favorites bar"
                    | "我的最愛列"
            )
        {
            toolbar.push(0);
        }
        for i in toolbar.into_iter().rev() {
            if matches!(tree.get(i).map(|e| &e.target), Some(Target::Group(_))) {
                unpack(&mut tree, &[i]).ok_or_else(bad)?;
            }
        }
    }
    if tree.is_empty() {
        return Err(bad());
    }
    validate(&tree, 0)?;
    Ok((tree, skipped))
}

//! Resolve only visible levels, outside the UI thread. No icon data in favorites.json.
use super::*;
use crate::{
    assets::{self, Icon},
    media, theme,
};
use gpui::{AnyElement, App, IntoElement, RenderImage, Styled, StyledImage};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

#[derive(Default)]
struct Cache(HashMap<PathBuf, Option<Visual>>);
enum Visual {
    Folder,
    File(Arc<RenderImage>),
}
impl Global for Cache {}

pub(super) fn prune(cx: &mut App) {
    fn collect(tree: &Tree, paths: &mut HashSet<PathBuf>) {
        for e in tree {
            match &e.target {
                Target::Link(path) => {
                    paths.insert(path.clone());
                }
                Target::Group(children) => collect(children, paths),
            }
        }
    }
    let mut paths = HashSet::new();
    collect(&cx.global::<Book>().tree, &mut paths);
    let removed: Vec<_> = cx
        .default_global::<Cache>()
        .0
        .extract_if(|p, _| !paths.contains(p))
        .collect();
    for (_, img) in removed {
        if let Some(Visual::File(img)) = img {
            media::drop_image_later(img, cx)
        }
    }
}

pub(super) fn request(view: &Explorer, menu: Option<&Popup>, cx: &mut Context<Explorer>) {
    if cfg!(test) {
        return;
    }
    let Some(book) = cx.try_global::<Book>() else {
        return;
    };
    let mut levels = vec![&book.tree];
    if let Some(Popup {
        kind: Menu::Group(key),
        revision,
        ..
    }) = menu
        && *revision == book.revision
    {
        for n in [key.len(), key.len().saturating_sub(1)] {
            if let Some(Entry {
                target: Target::Group(items),
                ..
            }) = get(&book.tree, &key[..n])
            {
                levels.push(items);
            }
        }
    }
    let mut pending = Vec::new();
    let cache = cx.try_global::<Cache>();
    for entry in levels.into_iter().flatten() {
        if let Target::Link(p) = &entry.target
            && p.parent().is_some()
            && !arke_core::path::is_unc(p)
            && !cache.is_some_and(|c| c.0.contains_key(p))
        {
            pending.push(p.clone());
        }
    }
    if pending.is_empty() {
        return;
    }
    let cache = cx.default_global::<Cache>();
    pending.retain(|p| cache.0.insert(p.clone(), None).is_none());
    let shell = view.services.shell.clone();
    let (tx, rx) = flume::unbounded();
    super::super::spawn_thread("bookmark-icons", move || {
        for p in pending {
            let image = if p.is_dir() {
                Some(Visual::Folder)
            } else {
                shell
                    .file_icon(&p, 32)
                    .and_then(media::to_render_image)
                    .map(Visual::File)
            };
            if tx.send((p, image)).is_err() {
                break;
            }
        }
    });
    cx.spawn(async move |_, cx| {
        while let Ok((p, img)) = rx.recv_async().await {
            cx.update(|cx| {
                let cache = cx.default_global::<Cache>();
                if let Some(entry) = cache.0.get_mut(&p) {
                    *entry = img;
                }
                cx.refresh_windows();
            });
        }
    })
    .detach();
}

pub(super) fn visual(item: &Entry, cx: &App) -> AnyElement {
    let size = theme::icon();
    let folder = || assets::tinted(Icon::Folder, size, theme::text());
    let Target::Link(path) = &item.target else {
        return folder();
    };
    if path.parent().is_none() {
        return assets::place_visual(path, Icon::Drive, size, theme::text());
    }
    if let Some(Some(image)) = cx.try_global::<Cache>().and_then(|c| c.0.get(path)) {
        let Visual::File(image) = image else {
            return folder();
        };
        return gpui::img(image.clone())
            .size(size)
            .flex_none()
            .object_fit(gpui::ObjectFit::Contain)
            .into_any_element();
    }
    if path.extension().is_none() {
        folder()
    } else {
        crate::explorer::path_icon(path, size)
    }
}

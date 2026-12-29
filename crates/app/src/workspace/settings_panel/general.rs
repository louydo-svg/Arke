// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Settings › General: the language, how Arke starts and stays in the background (`startup.rs`
//! draws those), and the settings' own data: the backup and "Reset all" (`reset.rs`). The
//! portable copy's note heads this page and Integration.

use std::borrow::Cow;

use gpui::{AnyElement, Context, div, prelude::*};

use super::rows::{card, choice, expander, readable};
use super::{Page, SettingsPanel, backup};
use crate::assets::Icon;
use crate::settings::Language;
use crate::theme;

pub(super) fn bookmark_rows(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    let options = (1..=4)
        .map(|n| (n, Cow::Owned(format!("{n} 列"))))
        .collect::<Vec<_>>();
    card(
        Icon::Pin,
        "最愛列最多顯示幾列",
        Some(Cow::Borrowed(
            "放不下時自動換列。超過上限可用滾輪捲動，或按「⋯」查看全部。",
        )),
        choice(
            "bookmark-rows",
            &options,
            p.s.bookmark_rows.clamp(1, 4),
            |s, v| s.bookmark_rows = v,
            p.ui,
        ),
    )
}

pub(super) fn bookmark_font(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    let options = (12..=16)
        .map(|n| (n, Cow::Owned(n.to_string())))
        .collect::<Vec<_>>();
    card(
        Icon::Pin,
        "最愛列文字大小",
        Some(Cow::Borrowed("預設為 14，選單與檔案清單維持原大小。")),
        choice(
            "bookmark-font",
            &options,
            p.s.bookmark_font.clamp(12, 16),
            |s, v| s.bookmark_font = v,
            p.ui,
        ),
    )
}

pub(super) fn favorites_bar(_: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let action = |id: &'static str, label: &'static str, import: bool| {
        crate::components::Button::new(id, label)
            .key_stop()
            .on_click(cx.listener(move |panel, _: &gpui::ClickEvent, window, cx| {
                if let Some(ws) = panel.workspace.upgrade() {
                    let view = ws.read(cx).active_view().clone();
                    view.update(cx, |v, cx| v.bookmark_transfer(import, window, cx));
                }
            }))
    };
    card(
        Icon::Pin,
        "上方書籤列",
        Some(Cow::Owned(crate::explorer::Explorer::bookmark_status(cx))),
        div()
            .flex()
            .gap(theme::s_8())
            .child(action("favorites-import", "匯入 HTML…", true))
            .child(action("favorites-export", "匯出 HTML…", false))
            .into_any_element(),
    )
}

/// The languages, the system's first, then those of `arke_lang` in its order. Language names are
/// written in their own language (`Lang::native`), so every locale shows the same ones.
pub(super) fn language_options() -> Vec<(Language, Cow<'static, str>)> {
    std::iter::once((Language::System, t!("settings.language_system")))
        .chain(
            arke_lang::LANGS
                .iter()
                .map(|lang| (Language::Is(lang), Cow::Borrowed(lang.native))),
        )
        .collect()
}

pub(super) fn language(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Globe,
        t!("settings.language"),
        None,
        choice(
            "language",
            &language_options(),
            p.s.language,
            |st, v| st.language = v,
            p.ui,
        ),
    )
}

/// A portable copy writes nothing outside its folder: this says why what would is off (#345).
/// Only drawn in a portable copy (`registry.rs`).
pub(super) fn portable_note(_: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    div()
        .px(theme::s_4())
        .text_size(theme::fs_12())
        .text_color(theme::text_subtle())
        .child(readable(t!("settings.portable").into_owned()))
        .into_any_element()
}

/// The settings' backup: export to Downloads, import from a file, and how it went.
pub(super) fn backup(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let body = backup::backup_body(p.panel.backup.as_ref(), &p.panel.import_input, p.window, cx);
    expander(
        "backup",
        Icon::Restore,
        t!("backup.title"),
        t!("backup.desc"),
        backup::backup_summary(),
        p.panel.expanded.contains("backup"),
        body,
        cx,
    )
}

// SPDX-License-Identifier: GPL-2.0-only
//! Transfer notification policy. Completion toasts must not retain received
//! file names, URLs, sender identities, previews, or absolute paths.
use super::*;
use nekodrop_core::media_and_folders::MediaTypes;
use nekodrop_media::preview;
use nekodrop_win_shell::{contract::ToastPayload, toast::show_toast};

pub(super) fn link(msg: &Value, paths: &[String], trusted: bool) -> String {
    if paths.len() > 1 {
        return String::new();
    }
    // A sender's URL hint must not override the actual shared text.
    if let Some(path) = paths.first().map(Path::new).filter(|p| {
        p.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("txt"))
    }) {
        return if trusted && !path.is_symlink() {
            TransferHistory::try_read_url_file(path)
        } else {
            String::new()
        };
    }
    if let Some(url) = msg["urls"]
        .as_array()
        .filter(|urls| urls.len() == 1)
        .and_then(|urls| urls[0].as_str())
        .filter(|u| TransferHistory::is_web_url(u))
    {
        return url.to_owned();
    }
    // AirDrop stores .url and reports only names, not urls, in "stored".
    if let Some(path) = paths.first().map(Path::new).filter(|p| {
        trusted
            && !p.is_symlink()
            && p.metadata()
                .is_ok_and(|m| m.is_file() && m.len() <= 256 * 1024)
    }) {
        return TransferHistory::try_read_url_file(path);
    }
    String::new()
}

pub(super) fn copy_text(paths: &[String], url: &str, trusted: bool) -> Option<String> {
    if !url.is_empty() {
        return Some(url.to_owned());
    }
    if !trusted {
        return None;
    }
    nekodrop_core::media_and_folders::ReceivedText::try_read_batch(paths)
}

pub(super) fn icon(protocol: &str, msg: &Value) -> Option<PathBuf> {
    if protocol != "airdrop" {
        return None;
    }
    let path = PathBuf::from(msg["icon"].as_str()?);
    if path.parent()? != std::env::temp_dir().join("nekodrop-previews")
        || !path.file_name()?.to_str()?.starts_with("ask-")
        || path.is_symlink()
        || path.metadata().ok()?.len() > preview::MAX_PREVIEW_BYTES as u64
    {
        return None;
    }
    if MediaTypes::is_toast_previewable(&path) || path.extension()? == "jp2" {
        return nekodrop_media::jp2::prepare_toast_preview(&path);
    }
    None
}

fn received_payload(token: String) -> ToastPayload {
    ToastPayload::Inbox {
        id: token,
        title: L::t("main.received"),
        open_folder_label: L::t("main.openFolder"),
    }
}

pub(super) fn received(token: String) {
    // No remote link-preview requests, thumbnail generation, or history lookup.
    // The only activation target is the user's configured receive directory.
    let _ = show_toast(&received_payload(token));
}

pub(super) fn done(id: &str, title: String, body: String, folder: Option<PathBuf>) {
    let _ = show_toast(&ToastPayload::Done {
        id: id.to_owned(),
        title,
        body,
        folder,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use nekodrop_win_shell::toast::build_toast_xml;

    #[test]
    fn mixed_text_wins_over_url_hint_only_for_trusted_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("share.TXT");
        let text = "  标题 https://example.org/\r\n第二行  ";
        std::fs::write(&path, text).unwrap();
        let paths = vec![path.to_string_lossy().into_owned()];
        let msg = json!({"urls":["https://example.org/"]});
        for trusted in [false, true] {
            let url = link(&msg, &paths, trusted);
            assert!(url.is_empty());
            assert_eq!(copy_text(&paths, &url, trusted).as_deref(), trusted.then_some(text));
        }
        std::fs::write(path, "https://example.org/another\r\n").unwrap();
        assert_eq!(link(&msg, &paths, true), "https://example.org/another");
        assert_eq!(link(&msg, &[], false), "https://example.org/");
    }

    #[test]
    fn stored_shortcut_is_still_available_locally_without_a_network_preview() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("video.url");
        std::fs::write(&path, "[InternetShortcut]\r\nURL=https://example.org/private\r\n").unwrap();
        let paths = vec![path.to_string_lossy().into_owned()];
        let msg = json!({"names":["video.url"]});
        assert_eq!(link(&msg, &paths, false), "");
        assert_eq!(link(&msg, &paths, true), "https://example.org/private");
        assert_eq!(copy_text(&paths, &link(&msg, &paths, true), true).as_deref(),
                   Some("https://example.org/private"));
        std::fs::write(&path, "[InternetShortcut]\nURL=file:///C:/secret").unwrap();
        assert!(link(&msg, &paths, true).is_empty());
    }

    #[test]
    fn completion_toast_contains_only_a_fixed_inbox_action() {
        let (xml, tag, clear) = build_toast_xml(&received_payload("offer".into()));
        assert_eq!(clear.as_deref(), Some("ask-offer"));
        assert_eq!(tag.as_deref(), Some("received"));
        assert!(xml.contains("nekodrop:inbox"));
        for value in ["file://", "https://", "openurl?", "copy?", "folder?path=", "placement=\"hero\""] {
            assert!(!xml.contains(value), "{xml}");
        }
    }
}

#[cfg(test)]
#[test]
fn asked_through_stored_persists_url_and_expires_pending_tokens() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let folder = root.join("inbox");
    std::fs::create_dir(&folder).unwrap();
    let core = CoreRuntime::new(
        nekodrop_core::persistence::AppPaths::new(root, root),
        vec![],
    );
    core.update_settings(
        &json!({"SaveFolder":folder,"AutoAcceptMode":"off","AutoCopyReceivedText":false}),
    )
    .unwrap();
    let mut tr = Transfers::default();
    tr.set_foreground(true);
    let event = |data| json!({"protocol":"airdrop","data":data});
    let ask = event(json!({"event":"asked","id":"rx","sender":"Phone","waits":true,"links":1}));
    assert!(tr.event(&core, &ask).unwrap());
    let token = tr.incoming["rx"].token.clone();
    assert_eq!(tr.pending_token(&token).as_deref(), Some("rx"));
    assert!(tr.pending_token("rx").is_none());
    tr.event(
        &core,
        &event(json!({"event":"answered","id":"rx","how":"expired"})),
    )
    .unwrap();
    assert!(tr.finished() && !tr.radio_activity().0 && tr.pending_token(&token).is_none());
    tr.event(
        &core,
        &event(json!({"event":"asked","id":"rx","sender":"Phone","waits":false,"links":1})),
    )
    .unwrap();
    assert!(tr.radio_activity().0);
    std::fs::write(
        folder.join("example.url"),
        "[InternetShortcut]\r\nURL=https://example.com/ok\r\n",
    )
    .unwrap();
    tr.event(
        &core,
        &event(json!({"event":"stored","id":"rx","folder":folder,"names":["example.url"]})),
    )
    .unwrap();
    assert!(tr.finished() && !tr.radio_activity().0);
    assert!(core.history().is_empty());
    assert_eq!(TransferHistory::try_read_url_file(&folder.join("example.url")), "https://example.com/ok");
}

#[cfg(test)]
#[test]
fn received_shortcut_sort_preserves_link_and_history_path() {
    assert_received_shortcut_sort_preserves_link_and_history_path(
        "url",
        "[InternetShortcut]\r\nURL=https://example.com/received\r\n",
        "[InternetShortcut]\r\nURL=https://example.org/old\r\n",
    );
}

#[cfg(test)]
#[test]
fn received_shortcut_sort_preserves_link_and_history_path_webloc() {
    assert_received_shortcut_sort_preserves_link_and_history_path(
        "webloc",
        "<plist><dict><key>URL</key><string>https://example.com/received</string></dict></plist>",
        "<plist><dict><key>URL</key><string>https://example.org/old</string></dict></plist>",
    );
}

#[cfg(test)]
fn assert_received_shortcut_sort_preserves_link_and_history_path(
    ext: &str,
    shortcut: &str,
    existing_shortcut: &str,
) {
    for sort in [false, true] {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let folder = root.join("inbox");
        std::fs::create_dir_all(folder.join("Others")).unwrap();
        let core = CoreRuntime::new(
            nekodrop_core::persistence::AppPaths::new(root, root),
            vec![],
        );
        core.update_settings(&json!({
            "SaveFolder": folder,
            "AutoAcceptMode": "off",
            "AutoCopyReceivedText": false,
            "SortReceivedFiles": sort,
            "SortFolderLanguage": "en"
        }))
        .unwrap();
        let mut tr = Transfers::default();
        tr.set_foreground(true);
        let event = |data| json!({"protocol":"airdrop","data":data});
        let name = format!("example.{ext}");
        let url = "https://example.com/received";
        let original = folder.join(&name);
        let existing = folder.join("Others").join(&name);
        std::fs::write(&existing, existing_shortcut).unwrap();
        std::fs::write(&original, shortcut).unwrap();
        tr.event(
            &core,
            &event(json!({"event":"asked","id":"rx","sender":"Phone","waits":false,"links":1})),
        )
        .unwrap();
        tr.event(
            &core,
            &event(json!({"event":"stored","id":"rx","folder":folder,"names":[name]})),
        )
        .unwrap();
        let expected = if sort {
            assert!(!original.exists());
            folder.join("Others").join(format!("example (1).{ext}"))
        } else {
            original
        };
        assert_eq!(std::fs::read_to_string(&expected).unwrap(), shortcut);
        assert_eq!(
            TransferHistory::try_read_url_file(&existing),
            "https://example.org/old"
        );
        assert!(core.history().is_empty());
        assert_eq!(TransferHistory::try_read_url_file(&expected), url);
        assert_eq!(copy_text(&[expected.to_string_lossy().into_owned()], url, true).as_deref(), Some(url));
    }
}

//! Tasks → Export / Import (D-021): the list's addresses to a text file or an IDM export file
//! (`.ef2`), and downloads from either. IDM's import finds every web address in a file and shows
//! them to check before they are added; so does ours (in Link grabber, grabber.rs). An `.ef2` file holds one block per
//! download — `<`, the address, `referer: …` / `cookie: …` / `User-Agent: …` lines, `>` — so a
//! list moves between IDM and MDM with its request context.

use crate::model::Item;

/// A download read from a file: its address and what the browser sent with it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Imported {
    pub url: String,
    pub referer: Option<String>,
    pub cookies: Option<String>,
    pub user_agent: Option<String>,
    /// From a private window's page: kept out of the saved list.
    pub private: bool,
}

/// One address per line.
pub fn export_text(items: &[Item]) -> String {
    items.iter().map(|i| format!("{}\r\n", i.url)).collect()
}

/// IDM's export format.
pub fn export_ef2(items: &[Item]) -> String {
    let mut out = String::new();
    for i in items {
        out.push_str("<\r\n");
        out.push_str(&format!("{}\r\n", i.url));
        let c = &i.context;
        if let Some(r) = c.referer.as_deref().filter(|r| !r.is_empty()) {
            out.push_str(&format!("referer: {r}\r\n"));
        }
        if let Some(k) = c.cookies.as_deref().filter(|k| !k.is_empty()) {
            out.push_str(&format!("cookie: {k}\r\n"));
        }
        if let Some(u) = c.user_agent.as_deref().filter(|u| !u.is_empty()) {
            out.push_str(&format!("User-Agent: {u}\r\n"));
        }
        out.push_str(">\r\n");
    }
    out
}

/// The downloads in a file: `.ef2` blocks when it has them, else every http(s) and ftp(s)
/// address in the text (each once, in order).
pub fn import(text: &str) -> Vec<Imported> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let blocks = ef2_blocks(text);
    if !blocks.is_empty() {
        return blocks;
    }
    let mut seen = std::collections::HashSet::new();
    addresses(text)
        .into_iter()
        .filter(|u| seen.insert(u.clone()))
        .map(|url| Imported {
            url,
            ..Default::default()
        })
        .collect()
}

fn ef2_blocks(text: &str) -> Vec<Imported> {
    let mut out = Vec::new();
    let mut cur: Option<Imported> = None;
    for line in text.lines().map(str::trim) {
        match line {
            "<" => cur = Some(Imported::default()),
            ">" => {
                if let Some(d) = cur.take().filter(|d| downloadable(&d.url)) {
                    out.push(d);
                }
            }
            _ => {
                let Some(d) = cur.as_mut() else { continue };
                if d.url.is_empty() {
                    d.url = line.to_owned();
                } else if let Some((k, v)) = line.split_once(':') {
                    let v = v.trim().to_owned();
                    match k.trim().to_ascii_lowercase().as_str() {
                        "referer" => d.referer = Some(v),
                        "cookie" => d.cookies = Some(v),
                        "user-agent" => d.user_agent = Some(v),
                        _ => {}
                    }
                }
            }
        }
    }
    out
}

fn downloadable(url: &str) -> bool {
    url::Url::parse(url).is_ok_and(|u| mdm_engine::supported(&u))
}

/// Every http(s) and ftp(s) address in free text (a page saved as text, a list, a mail).
fn addresses(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(rel) = text[at..].find("://") {
        let sep = at + rel;
        // The scheme: the letters right before "://".
        let start = text[..sep]
            .char_indices()
            .rev()
            .find(|(_, c)| !c.is_ascii_alphabetic())
            .map_or(0, |(i, c)| i + c.len_utf8());
        let rest = &text[start..];
        let end = rest
            .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | '`'))
            .unwrap_or(rest.len());
        let cand = rest[..end].trim_end_matches(['.', ',', ';', '!', ')', ']', '}']);
        if downloadable(cand) {
            out.push(cand.to_owned());
        }
        at = (start + end).max(sep + 3);
    }
    out
}

/// Every `magnet:` link in free text (each once, in order).
pub fn extract_magnets(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let lower = text.to_ascii_lowercase();
    let mut at = 0;
    while let Some(rel) = lower[at..].find("magnet:?") {
        let start = at + rel;
        let rest = &text[start..];
        let end = rest
            .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | '`'))
            .unwrap_or(rest.len());
        let cand = rest[..end].trim_end_matches(['.', ',', ';', '!', ')', ']', '}']);
        if mdm_torrent::Source::magnet(cand).is_some() && seen.insert(cand.to_owned()) {
            out.push(cand.to_owned());
        }
        at = (start + end).max(start + 8);
    }
    out
}

/// Whether `url` points to a specific media/video page on a major streaming platform
/// supported by `yt-dlp`, excluding bare domain homepages.
pub fn is_video_site(url: &url::Url) -> bool {
    if !matches!(url.scheme(), "http" | "https") {
        return false;
    }
    let Some(raw_host) = url.host_str() else {
        return false;
    };
    let host = raw_host.to_ascii_lowercase();
    let host = host
        .strip_prefix("www.")
        .or_else(|| host.strip_prefix("m."))
        .unwrap_or(&host);
    let path = url.path();
    let has_path = path.len() > 1;
    match host {
        "youtube.com" | "music.youtube.com" => {
            path.starts_with("/watch")
                || path.starts_with("/shorts/")
                || path.starts_with("/live/")
                || path.starts_with("/playlist")
        }
        "youtu.be" | "dai.ly" | "fb.watch" | "b23.tv" | "v.redd.it" => has_path,
        "tiktok.com" => path.contains("/video/"),
        "instagram.com" => {
            path.starts_with("/reel/")
                || path.starts_with("/reels/")
                || path.starts_with("/p/")
                || path.starts_with("/tv/")
        }
        "twitter.com" | "x.com" => path.contains("/status/"),
        "twitch.tv" => path.contains("/videos/") || path.contains("/clip/"),
        "clips.twitch.tv" => has_path,
        "vimeo.com" => path.trim_matches('/').chars().all(|c| c.is_ascii_digit()) && has_path,
        "dailymotion.com" | "bilibili.com" => path.starts_with("/video/"),
        "reddit.com" | "old.reddit.com" => path.contains("/comments/"),
        "facebook.com" => {
            path.starts_with("/watch") || path.contains("/reel/") || path.contains("/videos/")
        }
        "soundcloud.com" => path.trim_matches('/').split('/').count() >= 2,
        "rumble.com" => path.starts_with("/v") && path.len() > 3,
        "kick.com" => path.contains("/video/") || path.contains("/clip/"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idm_export_files_round_trip() {
        let mut a = Item::new(
            1,
            "https://x.org/a.zip".parse().unwrap(),
            "C:\\d\\a.zip".into(),
            crate::model::Category::Compressed,
        );
        a.context.referer = Some("https://x.org/".into());
        a.context.cookies = Some("sid=1".into());
        let b = Item::new(
            2,
            "https://y.org/b.iso".parse().unwrap(),
            "C:\\d\\b.iso".into(),
            crate::model::Category::General,
        );
        let text = export_ef2(&[a, b]);
        assert_eq!(
            import(&text),
            vec![
                Imported {
                    url: "https://x.org/a.zip".into(),
                    referer: Some("https://x.org/".into()),
                    cookies: Some("sid=1".into()),
                    user_agent: None,
                    private: false,
                },
                Imported {
                    url: "https://y.org/b.iso".into(),
                    ..Default::default()
                },
            ]
        );
    }

    #[test]
    fn addresses_are_found_in_any_text() {
        let text = "See https://a.org/x.zip, and (http://b.org/y.rar). Again: https://a.org/x.zip\n\
                    <a href=\"https://c.org/z.7z\">z</a> ftp://f.org/f mailto://x httpnot";
        let urls: Vec<String> = import(text).into_iter().map(|d| d.url).collect();
        assert_eq!(
            urls,
            [
                "https://a.org/x.zip",
                "http://b.org/y.rar",
                "https://c.org/z.7z",
                "ftp://f.org/f"
            ]
        );
        assert_eq!(export_text(&[]), "");
    }

    #[test]
    fn addresses_strip_trailing_exclamation_and_extract_magnets() {
        let text = "Download https://a.org/setup.exe!\n\
                    Magnet: magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&dn=test,\n\
                    Duplicate: magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&dn=test";
        let urls: Vec<String> = import(text).into_iter().map(|d| d.url).collect();
        assert_eq!(urls, ["https://a.org/setup.exe"]);
        assert_eq!(
            extract_magnets(text),
            ["magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&dn=test"]
        );
    }

    #[test]
    fn detects_video_site_urls_without_matching_homepages() {
        for yes in [
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://youtu.be/dQw4w9WgXcQ",
            "https://youtube.com/shorts/abc123",
            "https://www.tiktok.com/@user/video/123456789",
            "https://x.com/user/status/123456789",
            "https://www.instagram.com/reel/Cxyz123/",
            "https://vimeo.com/12345678",
            "https://www.twitch.tv/videos/123456",
        ] {
            let u = url::Url::parse(yes).unwrap();
            assert!(is_video_site(&u), "expected video site: {yes}");
        }
        for no in [
            "https://www.youtube.com/",
            "https://x.com/",
            "https://www.instagram.com/explore/",
            "https://example.com/watch?v=1",
            "ftp://youtu.be/abc",
        ] {
            let u = url::Url::parse(no).unwrap();
            assert!(!is_video_site(&u), "expected non-video site: {no}");
        }
    }
}

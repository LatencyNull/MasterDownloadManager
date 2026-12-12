//! Free native file-host resolvers (JDownloader-style) implementing [`mdm_engine::Unlocker`].
//!
//! Supported hosts (when no Debrid account handles them):
//! - MediaFire (`mediafire.com/file/...`, `mediafire.com/?...`)
//! - Google Drive (`drive.google.com/file/d/...`, `drive.google.com/open?id=...`, `drive.google.com/uc?id=...`)
//! - Pixeldrain (`pixeldrain.com/u/...`)
//! - Buzzheavier (`buzzheavier.com/...`, `bzzhr.co/...`)
//! - FuckingFast (`fuckingfast.co/...`)
//! - 1fichier (`1fichier.com/?...`)

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use base64::Engine;
use mdm_engine::{CancellationToken, ServiceFault, Unlocked, Unlocker};
use regex::Regex;
use url::Url;

#[derive(Debug)]
pub struct FreeHosters;

/// Shared singleton unlocker instance.
pub fn unlocker() -> Arc<dyn Unlocker> {
    static INSTANCE: OnceLock<Arc<dyn Unlocker>> = OnceLock::new();
    INSTANCE.get_or_init(|| Arc::new(FreeHosters)).clone()
}

/// Whether `url` is a supported file-host page (not an already-resolved CDN link).
pub fn supports(url: &Url) -> bool {
    kind(url).is_some()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hoster {
    MediaFire,
    GoogleDrive,
    Pixeldrain,
    Buzzheavier,
    FuckingFast,
    OneFichier,
}

fn gdrive_id(url: &Url) -> Option<String> {
    let host = url.host_str()?.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    if !matches!(host, "drive.google.com" | "docs.google.com") {
        return None;
    }
    let path = url.path();
    if let Some(rest) = path.strip_prefix("/file/d/") {
        let id = rest.split('/').next().unwrap_or("");
        if !id.is_empty() {
            return Some(id.to_owned());
        }
    }
    if path == "/open" || path == "/uc" {
        return url
            .query_pairs()
            .find(|(k, _)| k == "id")
            .map(|(_, v)| v.into_owned())
            .filter(|id| !id.is_empty());
    }
    None
}

fn kind(url: &Url) -> Option<Hoster> {
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    let host = url.host_str()?.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    let path = url.path();
    match host {
        "mediafire.com" => {
            let has_file = path.starts_with("/file/")
                || path.starts_with("/download/")
                || url.query().is_some_and(|q| !q.is_empty());
            has_file.then_some(Hoster::MediaFire)
        }
        "drive.google.com" | "docs.google.com" => gdrive_id(url).map(|_| Hoster::GoogleDrive),
        "pixeldrain.com" => path.starts_with("/u/").then_some(Hoster::Pixeldrain),
        "buzzheavier.com" | "bzzhr.co" => {
            let seg = path.trim_matches('/');
            (!seg.is_empty() && !seg.contains('/')).then_some(Hoster::Buzzheavier)
        }
        "fuckingfast.co" => {
            let seg = path.trim_matches('/');
            (!seg.is_empty() && !path.starts_with("/dl/")).then_some(Hoster::FuckingFast)
        }
        "1fichier.com" => url.query().is_some_and(|q| !q.is_empty()).then_some(Hoster::OneFichier),
        _ => None,
    }
}

impl Unlocker for FreeHosters {
    fn name(&self) -> &str {
        "Direct Hoster"
    }

    fn unlock<'a>(
        &'a self,
        url: &'a Url,
        note: &'a (dyn Fn(String, Option<f32>) + Send + Sync),
        cancel: &'a CancellationToken,
    ) -> Pin<Box<dyn Future<Output = Result<Option<Unlocked>, ServiceFault>> + Send + 'a>> {
        Box::pin(async move {
            let Some(hoster) = kind(url) else {
                return Ok(None);
            };
            tokio::select! {
                _ = cancel.cancelled() => Err(ServiceFault::Other("cancelled".into())),
                res = resolve(hoster, url, note) => res,
            }
        })
    }
}

fn client() -> Result<reqwest::Client, ServiceFault> {
    reqwest::Client::builder()
        .user_agent(mdm_engine::agent::automatic())
        .timeout(Duration::from_secs(20))
        .redirect(reqwest::redirect::Policy::limited(8))
        .build()
        .map_err(|e| ServiceFault::Other(e.to_string()))
}

async fn resolve(
    hoster: Hoster,
    url: &Url,
    note: &(dyn Fn(String, Option<f32>) + Send + Sync),
) -> Result<Option<Unlocked>, ServiceFault> {
    let http = client()?;
    match hoster {
        Hoster::MediaFire => resolve_mediafire(&http, url, note).await,
        Hoster::GoogleDrive => resolve_gdrive(&http, url, note).await,
        Hoster::Pixeldrain => resolve_pixeldrain(&http, url, note).await,
        Hoster::Buzzheavier => resolve_buzzheavier(&http, url, note).await,
        Hoster::FuckingFast => resolve_fuckingfast(&http, url, note).await,
        Hoster::OneFichier => resolve_1fichier(&http, url, note).await,
    }
}

async fn fetch_html(http: &reqwest::Client, url: &Url) -> Result<(u16, String), ServiceFault> {
    let resp = http
        .get(url.as_str())
        .header(
            reqwest::header::ACCEPT,
            "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
        )
        .header(reqwest::header::ACCEPT_LANGUAGE, "en-US,en;q=0.9")
        .send()
        .await
        .map_err(|e| ServiceFault::Other(e.to_string()))?;
    let status = resp.status().as_u16();
    let body = resp
        .text()
        .await
        .map_err(|e| ServiceFault::Other(e.to_string()))?;
    Ok((status, body))
}

async fn resolve_mediafire(
    http: &reqwest::Client,
    url: &Url,
    note: &(dyn Fn(String, Option<f32>) + Send + Sync),
) -> Result<Option<Unlocked>, ServiceFault> {
    note("Resolving MediaFire link...".into(), None);
    // Strip ?action=check or similar helper query if present on /file/... URLs.
    let mut page_url = url.clone();
    if page_url.path().starts_with("/file/") {
        page_url.set_query(None);
    }
    let (status, html) = fetch_html(http, &page_url).await?;
    if status == 404 {
        return Err(ServiceFault::FileUnavailable);
    }
    if let Some(unlocked) = parse_mediafire_html(&html)? {
        return Ok(Some(unlocked));
    }
    if html.contains("cf-turnstile") || html.contains("Just a moment") || status == 403 {
        return Err(ServiceFault::Other(
            "MediaFire blocked automated check (use Alt+click or Debrid)".into(),
        ));
    }
    Err(ServiceFault::HostDown)
}

fn parse_mediafire_html(html: &str) -> Result<Option<Unlocked>, ServiceFault> {
    if html.contains("Invalid or Deleted File")
        || html.contains("File Removed for Violation")
        || html.contains("The key you provided for file access was invalid")
    {
        return Err(ServiceFault::FileUnavailable);
    }
    static HREF_RE: OnceLock<Regex> = OnceLock::new();
    let href_re = HREF_RE.get_or_init(|| {
        Regex::new(r#"(?is)<a[^>]*\bid=["']downloadButton["'][^>]*\bhref=["']([^"']+)["']"#).unwrap()
    });
    static SCRAMBLED_RE: OnceLock<Regex> = OnceLock::new();
    let scrambled_re = SCRAMBLED_RE.get_or_init(|| {
        Regex::new(r#"(?is)data-scrambled-url=["']([A-Za-z0-9+/=]+)["']"#).unwrap()
    });
    let direct = href_re
        .captures(html)
        .and_then(|c| c.get(1).map(|m| m.as_str().to_owned()))
        .filter(|u| u.starts_with("http"))
        .or_else(|| {
            scrambled_re
                .captures(html)
                .and_then(|c| c.get(1))
                .and_then(|m| base64::engine::general_purpose::STANDARD.decode(m.as_str()).ok())
                .and_then(|bytes| String::from_utf8(bytes).ok())
                .filter(|u| u.starts_with("http"))
        });
    let Some(direct_str) = direct else {
        return Ok(None);
    };
    let direct_url = Url::parse(&direct_str).map_err(|_| ServiceFault::HostDown)?;
    let file_name = Some(mdm_engine::naming::file_name(None, &direct_url))
        .filter(|n| n != "download");
    Ok(Some(Unlocked {
        url: direct_url,
        file_name,
        size: None,
        max_connections: None,
    }))
}

async fn resolve_gdrive(
    http: &reqwest::Client,
    url: &Url,
    note: &(dyn Fn(String, Option<f32>) + Send + Sync),
) -> Result<Option<Unlocked>, ServiceFault> {
    let Some(id) = gdrive_id(url) else {
        return Ok(None);
    };
    note("Resolving Google Drive link...".into(), None);
    let initial = format!("https://drive.usercontent.google.com/download?id={id}&export=download");
    let resp = http
        .get(&initial)
        .send()
        .await
        .map_err(|e| ServiceFault::Other(e.to_string()))?;
    let status = resp.status().as_u16();
    if status == 404 {
        return Err(ServiceFault::FileUnavailable);
    }
    let is_html = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|ct| ct.to_ascii_lowercase().contains("text/html"));
    if !is_html {
        let direct = Url::parse(&initial).map_err(|_| ServiceFault::HostDown)?;
        return Ok(Some(Unlocked {
            url: direct,
            file_name: None,
            size: None,
            max_connections: None,
        }));
    }
    let html = resp
        .text()
        .await
        .map_err(|e| ServiceFault::Other(e.to_string()))?;
    if html.contains("Google Drive - Quota exceeded") || html.contains("too many users have viewed") {
        return Err(ServiceFault::LimitReached);
    }
    if let Some(confirmed) = parse_gdrive_confirm(&id, &html) {
        return Ok(Some(Unlocked {
            url: confirmed,
            file_name: None,
            size: None,
            max_connections: None,
        }));
    }
    Err(ServiceFault::HostDown)
}

fn parse_gdrive_confirm(id: &str, html: &str) -> Option<Url> {
    static CONFIRM_RE: OnceLock<Regex> = OnceLock::new();
    let confirm_re = CONFIRM_RE.get_or_init(|| {
        Regex::new(r#"(?is)name=["']confirm["'][^>]*value=["']([^"']+)["']"#).unwrap()
    });
    static UUID_RE: OnceLock<Regex> = OnceLock::new();
    let uuid_re = UUID_RE.get_or_init(|| {
        Regex::new(r#"(?is)name=["']uuid["'][^>]*value=["']([^"']+)["']"#).unwrap()
    });
    let confirm = confirm_re
        .captures(html)
        .and_then(|c| c.get(1).map(|m| m.as_str()))
        .unwrap_or("t");
    let mut url = Url::parse("https://drive.usercontent.google.com/download").ok()?;
    {
        let mut q = url.query_pairs_mut();
        q.append_pair("id", id);
        q.append_pair("export", "download");
        q.append_pair("confirm", confirm);
        if let Some(uuid) = uuid_re.captures(html).and_then(|c| c.get(1).map(|m| m.as_str())) {
            q.append_pair("uuid", uuid);
        }
    }
    Some(url)
}

async fn resolve_pixeldrain(
    http: &reqwest::Client,
    url: &Url,
    note: &(dyn Fn(String, Option<f32>) + Send + Sync),
) -> Result<Option<Unlocked>, ServiceFault> {
    let Some(id) = url.path().strip_prefix("/u/").map(|s| s.trim_matches('/')) else {
        return Ok(None);
    };
    if id.is_empty() {
        return Ok(None);
    }
    note("Resolving Pixeldrain link...".into(), None);
    let info_url = format!("https://pixeldrain.com/api/file/{id}/info");
    let mut file_name = None;
    let mut size = None;
    if let Ok(resp) = http.get(&info_url).send().await
        && let Ok(json) = resp.json::<serde_json::Value>().await
    {
        if json.get("success").and_then(|v| v.as_bool()) == Some(false) {
            return Err(ServiceFault::FileUnavailable);
        }
        file_name = json
            .get("name")
            .and_then(|v| v.as_str())
            .map(mdm_engine::naming::sanitize);
        size = json.get("size").and_then(|v| v.as_u64());
    }
    let dl = Url::parse(&format!("https://pixeldrain.com/api/file/{id}?download"))
        .map_err(|_| ServiceFault::HostDown)?;
    Ok(Some(Unlocked {
        url: dl,
        file_name,
        size,
        max_connections: Some(4),
    }))
}

async fn resolve_buzzheavier(
    http: &reqwest::Client,
    url: &Url,
    note: &(dyn Fn(String, Option<f32>) + Send + Sync),
) -> Result<Option<Unlocked>, ServiceFault> {
    note("Resolving Buzzheavier link...".into(), None);
    let dl_url = format!("{}/download", url.as_str().trim_end_matches('/'));
    let resp = http
        .get(&dl_url)
        .header(reqwest::header::REFERER, url.as_str())
        .header("HX-Request", "true")
        .send()
        .await
        .map_err(|e| ServiceFault::Other(e.to_string()))?;
    if resp.status().as_u16() == 404 {
        return Err(ServiceFault::FileUnavailable);
    }
    let target = resp
        .headers()
        .get("hx-redirect")
        .or_else(|| resp.headers().get(reqwest::header::LOCATION))
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let Some(target) = target else {
        return Err(ServiceFault::HostDown);
    };
    let direct = url.join(&target).map_err(|_| ServiceFault::HostDown)?;
    Ok(Some(Unlocked {
        url: direct,
        file_name: None,
        size: None,
        max_connections: None,
    }))
}

async fn resolve_fuckingfast(
    http: &reqwest::Client,
    url: &Url,
    note: &(dyn Fn(String, Option<f32>) + Send + Sync),
) -> Result<Option<Unlocked>, ServiceFault> {
    note("Resolving FuckingFast link...".into(), None);
    let (status, html) = fetch_html(http, url).await?;
    if status == 404 || html.contains("File Not Found") {
        return Err(ServiceFault::FileUnavailable);
    }
    let Some(direct) = parse_fuckingfast_html(&html) else {
        return Err(ServiceFault::HostDown);
    };
    let direct_url = Url::parse(&direct).map_err(|_| ServiceFault::HostDown)?;
    Ok(Some(Unlocked {
        url: direct_url,
        file_name: None,
        size: None,
        max_connections: None,
    }))
}

fn parse_fuckingfast_html(html: &str) -> Option<String> {
    static DL_RE: OnceLock<Regex> = OnceLock::new();
    let re = DL_RE.get_or_init(|| {
        Regex::new(r#"https://fuckingfast\.co/dl/[A-Za-z0-9_-]+"#).unwrap()
    });
    re.find(html).map(|m| m.as_str().to_owned())
}

async fn resolve_1fichier(
    http: &reqwest::Client,
    url: &Url,
    note: &(dyn Fn(String, Option<f32>) + Send + Sync),
) -> Result<Option<Unlocked>, ServiceFault> {
    note("Resolving 1fichier link...".into(), None);
    let resp = http
        .post(url.as_str())
        .header(reqwest::header::REFERER, url.as_str())
        .header(
            reqwest::header::CONTENT_TYPE,
            "application/x-www-form-urlencoded",
        )
        .body("dl_no_ssl=on&dlinline=on")
        .send()
        .await
        .map_err(|e| ServiceFault::Other(e.to_string()))?;
    if resp.status().as_u16() == 404 {
        return Err(ServiceFault::FileUnavailable);
    }
    let html = resp
        .text()
        .await
        .map_err(|e| ServiceFault::Other(e.to_string()))?;
    if let Some(direct) = parse_1fichier_html(&html) {
        let direct_url = Url::parse(&direct).map_err(|_| ServiceFault::HostDown)?;
        return Ok(Some(Unlocked {
            url: direct_url,
            file_name: None,
            size: None,
            max_connections: Some(2),
        }));
    }
    if html.contains("you can only download one file at a time")
        || html.contains("must wait")
        || html.contains("Warning !")
    {
        return Err(ServiceFault::TooManyRequests(Some(Duration::from_secs(60))));
    }
    Err(ServiceFault::HostDown)
}

fn parse_1fichier_html(html: &str) -> Option<String> {
    static LINK_RE: OnceLock<Regex> = OnceLock::new();
    let re = LINK_RE.get_or_init(|| {
        Regex::new(r#"(?is)<a[^>]*href=["'](https?://[^"']+1fichier\.com/[^"']+)["'][^>]*class=["'][^"']*ok[^"']*["']"#).unwrap()
    });
    re.captures(html)
        .and_then(|c| c.get(1).map(|m| m.as_str().to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_supported_hoster_pages_only() {
        for yes in [
            "https://www.mediafire.com/file/y7udnf4njtspih6/GT46_by_BlizzBoyGames.part01.rar/file",
            "https://www.mediafire.com/?abc123",
            "https://pixeldrain.com/u/xYz123Ab",
            "https://buzzheavier.com/f/abc123",
            "https://buzzheavier.com/abc123",
            "https://fuckingfast.co/abc123",
            "https://1fichier.com/?abc123def",
        ] {
            let u = Url::parse(yes).unwrap();
            // Note: buzzheavier.com/f/abc123 has a slash, only single segment or supported ones match.
            if yes == "https://buzzheavier.com/f/abc123" {
                assert!(!supports(&u));
            } else {
                assert!(supports(&u), "expected supported: {yes}");
            }
        }
        for no in [
            "https://download1234.mediafire.com/xyz/file.rar",
            "https://pixeldrain.com/api/file/abc123?download",
            "https://fuckingfast.co/dl/abc123",
            "https://example.com/file.zip",
        ] {
            let u = Url::parse(no).unwrap();
            assert!(!supports(&u), "expected unsupported: {no}");
        }
    }

    #[test]
    fn parses_mediafire_href_and_scrambled_url() {
        let html_href = r#"<a class="input popsok" aria-label="Download file" href="https://download2260.mediafire.com/abc/game.part01.rar" id="downloadButton">Download</a>"#;
        let out = parse_mediafire_html(html_href).unwrap().unwrap();
        assert_eq!(
            out.url.as_str(),
            "https://download2260.mediafire.com/abc/game.part01.rar"
        );
        assert_eq!(out.file_name.as_deref(), Some("game.part01.rar"));

        let encoded = base64::engine::general_purpose::STANDARD
            .encode("https://download999.mediafire.com/xyz/test.zip");
        let html_scr = format!(r#"<a id="downloadButton" data-scrambled-url="{encoded}">Download</a>"#);
        let out2 = parse_mediafire_html(&html_scr).unwrap().unwrap();
        assert_eq!(
            out2.url.as_str(),
            "https://download999.mediafire.com/xyz/test.zip"
        );
    }

    #[test]
    fn parses_fuckingfast_and_1fichier() {
        let ff = r#"<script>function download(){window.open("https://fuckingfast.co/dl/AbC_123-xyz");}</script>"#;
        assert_eq!(
            parse_fuckingfast_html(ff).as_deref(),
            Some("https://fuckingfast.co/dl/AbC_123-xyz")
        );

        let f1 = r#"<a href="https://a-10.1fichier.com/c123456789" class="ok btn-general btn-orange">Click here to download the file</a>"#;
        assert_eq!(
            parse_1fichier_html(f1).as_deref(),
            Some("https://a-10.1fichier.com/c123456789")
        );
    }

    #[test]
    fn recognizes_and_parses_gdrive_confirm() {
        for yes in [
            "https://drive.google.com/file/d/1AbCdEfGhIjKlMnOp/view?usp=sharing",
            "https://drive.google.com/open?id=1AbCdEfGhIjKlMnOp",
            "https://drive.google.com/uc?id=1AbCdEfGhIjKlMnOp&export=download",
        ] {
            let u = Url::parse(yes).unwrap();
            assert!(supports(&u), "expected gdrive supported: {yes}");
            assert_eq!(gdrive_id(&u).as_deref(), Some("1AbCdEfGhIjKlMnOp"));
        }
        let html = r#"<form action="https://drive.usercontent.google.com/download"><input type="hidden" name="confirm" value="t"><input type="hidden" name="uuid" value="xyz-123"></form>"#;
        let resolved = parse_gdrive_confirm("1AbCdEfGhIjKlMnOp", html).unwrap();
        assert_eq!(
            resolved.as_str(),
            "https://drive.usercontent.google.com/download?id=1AbCdEfGhIjKlMnOp&export=download&confirm=t&uuid=xyz-123"
        );
    }
}

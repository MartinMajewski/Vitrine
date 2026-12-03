//! Blocking HTTPS calls to Meshy. Run them on a worker thread, never on the UI thread.
use crate::{Error, Kind, Page, parse_page};
use std::fmt;
use std::time::Duration;

const BASE: &str = "https://api.meshy.ai/openapi";
/// Tasks per list call and kind.
pub const PAGE_SIZE: usize = 24;
/// Largest file Vitrine downloads (models with textures can be big).
const MAX_DOWNLOAD: u64 = 1024 * 1024 * 1024;

/// The list endpoint for one page of a kind.
pub fn list_url(kind: Kind, page_num: u32, page_size: usize) -> String {
    format!(
        "{BASE}/{}?page_num={page_num}&page_size={page_size}&sort_order=desc",
        kind.path()
    )
}

/// The error for an HTTP status, or `None` for success. `download` marks signed file links,
/// where 403/404 means the link expired rather than a bad key.
pub fn status_error(status: u16, download: bool) -> Option<Error> {
    match status {
        200..=299 => None,
        403 | 404 if download => Some(Error::Expired),
        401 | 403 => Some(Error::Unauthorized),
        s => Some(Error::Server(s)),
    }
}

pub struct Client {
    key: String,
    agent: ureq::Agent,
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("Client { key: <hidden> }")
    }
}

impl Client {
    pub fn new(key: impl Into<String>) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(120)))
            .http_status_as_error(false)
            .build()
            .into();
        Self {
            key: key.into().trim().to_string(),
            agent,
        }
    }

    /// Checks the key with the smallest list call.
    pub fn verify(&self) -> Result<(), Error> {
        self.get(&list_url(Kind::Text, 1, 1), true).map(drop)
    }

    /// One page (1-based) of a kind's finished models.
    pub fn page(&self, kind: Kind, page_num: u32) -> Result<Page, Error> {
        let body = self.get(&list_url(kind, page_num, PAGE_SIZE), true)?;
        let text = String::from_utf8(body).map_err(|e| Error::Parse(e.to_string()))?;
        parse_page(kind, &text, PAGE_SIZE)
    }

    /// Downloads a file link from a list answer (thumbnail or model). Signed links carry their
    /// own authorisation, so the key is not sent.
    pub fn fetch(&self, url: &str) -> Result<Vec<u8>, Error> {
        self.get(url, false)
    }

    fn get(&self, url: &str, api: bool) -> Result<Vec<u8>, Error> {
        let mut req = self.agent.get(url);
        if api {
            req = req.header("Authorization", format!("Bearer {}", self.key));
        }
        let mut resp = req.call().map_err(|e| Error::Network(e.to_string()))?;
        if let Some(e) = status_error(resp.status().as_u16(), !api) {
            return Err(e);
        }
        resp.body_mut()
            .with_config()
            .limit(MAX_DOWNLOAD)
            .read_to_vec()
            .map_err(|e| Error::Network(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_name_the_kind_and_page() {
        assert_eq!(
            list_url(Kind::Text, 2, 24),
            "https://api.meshy.ai/openapi/v2/text-to-3d?page_num=2&page_size=24&sort_order=desc"
        );
        assert!(list_url(Kind::Retexture, 1, 1).contains("/v1/retexture?page_num=1&page_size=1"));
    }

    #[test]
    fn statuses_map_to_plain_errors() {
        assert_eq!(status_error(200, false), None);
        assert_eq!(status_error(401, false), Some(Error::Unauthorized));
        assert_eq!(status_error(403, false), Some(Error::Unauthorized));
        assert_eq!(status_error(403, true), Some(Error::Expired));
        assert_eq!(status_error(404, true), Some(Error::Expired));
        assert_eq!(status_error(500, false), Some(Error::Server(500)));
        assert_eq!(status_error(429, true), Some(Error::Server(429)));
    }

    #[test]
    fn the_key_never_shows() {
        let c = Client::new("msy_secret123");
        assert!(!format!("{c:?}").contains("msy_secret123"));
        for e in [
            Error::Unauthorized,
            Error::Expired,
            Error::Network("timeout".into()),
            Error::Server(500),
            Error::Parse("x".into()),
        ] {
            let text = e.to_string();
            assert!(!text.contains("msy_"), "{text}");
            assert!(!text.is_empty());
        }
    }
}

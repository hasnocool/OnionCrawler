// crates/onioncrawler-core/src/lib.rs
//! Core contracts for OnionCrawler.
//!
//! The core crate is deliberately independent of Tor, storage, and search. It
//! contains deterministic validation, policy, crawl-state, and document types.

use serde::{Deserialize, Serialize};
use std::{collections::HashSet, fmt};
use url::Url;

pub const ONION_V3_LABEL_LEN: usize = 56;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrawlPolicy {
    /// Only explicitly listed onion services may be fetched.
    pub allowlisted_onions: HashSet<String>,
    /// Maximum number of links accepted from one response.
    pub max_links_per_page: usize,
    /// Maximum bytes accepted for one response body.
    pub max_response_bytes: usize,
    /// Maximum redirects followed by the HTTP layer.
    pub max_redirects: usize,
    /// Maximum pages fetched for one service during one crawl run.
    pub max_pages_per_service: usize,
    /// Maximum crawl depth from the submitted seed.
    pub max_depth: u16,
}

impl Default for CrawlPolicy {
    fn default() -> Self {
        Self {
            allowlisted_onions: HashSet::new(),
            max_links_per_page: 200,
            max_response_bytes: 2 * 1024 * 1024,
            max_redirects: 5,
            max_pages_per_service: 100,
            max_depth: 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyError {
    InvalidUrl,
    NotOnionService,
    NotAllowlisted,
    UnsupportedScheme,
    DepthExceeded,
}

impl fmt::Display for PolicyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for PolicyError {}

/// Validate and normalize an onion URL before it reaches the network layer.
///
/// This function intentionally rejects ordinary Internet URLs. It also does
/// not support private/authenticated services; those require an explicit
/// operator-controlled test environment outside the public crawler policy.
pub fn validate_onion_url(raw: &str, policy: &CrawlPolicy, depth: u16) -> Result<Url, PolicyError> {
    if depth > policy.max_depth {
        return Err(PolicyError::DepthExceeded);
    }

    let mut url = Url::parse(raw).map_err(|_| PolicyError::InvalidUrl)?;
    if url.scheme() != "http" && url.scheme() != "https" {
        return Err(PolicyError::UnsupportedScheme);
    }

    let host = url
        .host_str()
        .ok_or(PolicyError::NotOnionService)?
        .to_ascii_lowercase();
    let Some(label) = host.strip_suffix(".onion") else {
        return Err(PolicyError::NotOnionService);
    };

    if label.len() != ONION_V3_LABEL_LEN
        || !label
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    {
        return Err(PolicyError::NotOnionService);
    }

    if !policy.allowlisted_onions.contains(&host) {
        return Err(PolicyError::NotAllowlisted);
    }

    // Fragments are client-side and should never be sent to the origin.
    url.set_fragment(None);
    Ok(url)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrawlRequest {
    pub url: String,
    pub depth: u16,
    pub discovered_from: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedLink {
    pub url: String,
    pub rel: Option<String>,
    pub text: String,
}

/// Information extracted from a v3 hidden service descriptor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DescriptorInfo {
    /// Revision counter of the descriptor.
    pub revision_counter: u64,

    /// Introduction points of the service.
    pub introduction_points: Vec<IntroductionPoint>,

    /// Expiry time of the descriptor.
    pub expiry_time: u64,

    /// Client authentication requirements, if any.
    pub client_auth: Option<ClientAuth>,
}

/// Introduction point information from a descriptor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntroductionPoint {
    /// The introduction point's onion address.
    pub onion_address: String,

    /// Port the introduction point is listening on.
    pub port: u16,

    /// Authentication key for the introduction point.
    pub auth_key: Vec<u8>,
}

/// Client authentication configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientAuth {
    /// Authentication type (e.g., "basic").
    pub auth_type: String,

    /// Authentication key material.
    pub auth_key: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub url: String,
    pub onion: String,
    pub title: Option<String>,
    pub text: String,
    pub content_type: Option<String>,
    pub status: u16,
    pub fetched_at: String,
    pub sha256_hex: String,
    pub links: Vec<ExtractedLink>,
    pub descriptor_info: Option<DescriptorInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CrawlOutcome {
    Indexed(Box<Document>),
    Skipped { url: String, reason: String },
    Failed { url: String, reason: String },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> CrawlPolicy {
        let mut p = CrawlPolicy::default();
        p.allowlisted_onions
            .insert(format!("{}.onion", "a".repeat(56)));
        p
    }

    #[test]
    fn accepts_allowlisted_v3_onion() {
        let p = policy();
        let url = validate_onion_url(&format!("http://{}.onion/path#frag", "a".repeat(56)), &p, 0)
            .unwrap();
        assert_eq!(url.fragment(), None);
    }

    #[test]
    fn rejects_non_allowlisted_onion() {
        let p = policy();
        let result = validate_onion_url(&format!("http://{}.onion/", "b".repeat(56)), &p, 0);
        assert_eq!(result, Err(PolicyError::NotAllowlisted));
    }

    #[test]
    fn rejects_non_onion_url() {
        let p = policy();
        let result = validate_onion_url("https://example.com/", &p, 0);
        assert_eq!(result, Err(PolicyError::NotOnionService));
    }
}

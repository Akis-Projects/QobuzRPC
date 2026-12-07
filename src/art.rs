use std::collections::HashMap;
use std::time::Duration;

use serde_json::Value;
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

const CAPACITY: usize = 256;

#[derive(Clone)]
pub struct Track {
    pub cover: Option<String>,
    pub album: String,
    pub length: Option<Duration>,
}

pub struct ArtLookup {
    agent: Agent,
    cache: HashMap<String, Option<Track>>,
}

impl ArtLookup {
    pub fn new() -> Self {
        let agent: Agent = Agent::config_builder()
            .timeout_global(Some(Duration::from_millis(2500)))
            .tls_config(
                TlsConfig::builder()
                    .provider(TlsProvider::NativeTls)
                    .root_certs(RootCerts::PlatformVerifier)
                    .build(),
            )
            .build()
            .into();
        Self {
            agent,
            cache: HashMap::new(),
        }
    }

    pub fn find(&mut self, artist: &str, title: &str) -> Option<Track> {
        let key = format!("{artist}\u{1}{title}");
        if let Some(hit) = self.cache.get(&key) {
            return hit.clone();
        }
        let found = self
            .search(&format!("artist:\"{artist}\" track:\"{title}\""))
            .or_else(|| self.search(&format!("{artist} {title}")));
        if self.cache.len() >= CAPACITY {
            self.cache.clear();
        }
        self.cache.insert(key, found.clone());
        found
    }

    fn search(&self, query: &str) -> Option<Track> {
        let mut response = self
            .agent
            .get("https://api.deezer.com/search")
            .query("q", query)
            .query("limit", "1")
            .call()
            .ok()?;
        let body: Value = response.body_mut().read_json().ok()?;
        let hit = body["data"].get(0)?;
        Some(Track {
            cover: hit["album"]["cover_xl"]
                .as_str()
                .filter(|u| u.starts_with("http"))
                .map(str::to_owned),
            album: hit["album"]["title"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
            length: hit["duration"].as_u64().map(Duration::from_secs),
        })
    }
}

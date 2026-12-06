use std::collections::HashMap;
use std::time::Duration;

use serde_json::Value;
use ureq::Agent;

const CAPACITY: usize = 256;

pub struct ArtLookup {
    agent: Agent,
    cache: HashMap<String, Option<String>>,
}

impl ArtLookup {
    pub fn new() -> Self {
        let agent: Agent = Agent::config_builder()
            .timeout_global(Some(Duration::from_millis(2500)))
            .build()
            .into();
        Self {
            agent,
            cache: HashMap::new(),
        }
    }

    pub fn find(&mut self, artist: &str, title: &str) -> Option<String> {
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

    fn search(&self, query: &str) -> Option<String> {
        let mut response = self
            .agent
            .get("https://api.deezer.com/search")
            .query("q", query)
            .query("limit", "1")
            .call()
            .ok()?;
        let body: Value = response.body_mut().read_json().ok()?;
        body["data"][0]["album"]["cover_xl"]
            .as_str()
            .filter(|u| u.starts_with("http"))
            .map(str::to_owned)
    }
}

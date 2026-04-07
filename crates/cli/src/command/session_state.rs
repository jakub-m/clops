use std::collections::HashMap;

use chrono::{DateTime, Utc};

pub struct SessionEntry {
    pub event_name: &'static str,
    pub timestamp: DateTime<Utc>,
    pub summary: String,
    pub tooltip: String,
}

#[derive(Default)]
pub struct SessionMap {
    inner: HashMap<String, Vec<SessionEntry>>,
}

impl SessionMap {
    pub fn remove(&mut self, session_id: &str) -> bool {
        self.inner.remove(session_id).is_some()
    }

    pub fn push_entry(&mut self, session_id: String, entry: SessionEntry) {
        self.inner.entry(session_id).or_default().push(entry);
    }

    pub fn session_ids(&self) -> Vec<&str> {
        self.inner.keys().map(|s| s.as_str()).collect()
    }

    pub fn iter_sessions(&self) -> impl Iterator<Item = (&String, &Vec<SessionEntry>)> {
        self.inner.iter()
    }
}

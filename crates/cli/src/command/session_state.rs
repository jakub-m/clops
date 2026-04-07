use std::collections::HashMap;

use chrono::{DateTime, Utc};

pub struct SessionEntry {
    pub event_name: &'static str,
    pub timestamp: DateTime<Utc>,
}

#[derive(Default)]
pub struct SessionMap {
    inner: HashMap<String, Vec<SessionEntry>>,
}

impl SessionMap {
    pub fn remove(&mut self, session_id: &str) {
        self.inner.remove(session_id);
    }

    pub fn push_entry(&mut self, session_id: String, entry: SessionEntry) {
        self.inner.entry(session_id).or_default().push(entry);
    }

    pub fn iter_sessions(&self) -> impl Iterator<Item = (&String, &Vec<SessionEntry>)> {
        self.inner.iter()
    }
}

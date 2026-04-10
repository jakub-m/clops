use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Serialize)]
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

    /// Removes sessions whose most recent event is older than `min_age`.
    /// Sessions with a recent event are skipped to avoid racing with a click
    /// that arrives while a new hook is being processed.
    pub fn clear_older_than(&mut self, min_age: chrono::Duration) {
        let cutoff = chrono::Utc::now() - min_age;
        self.inner.retain(|_, entries| {
            entries.last().map(|e| e.timestamp > cutoff).unwrap_or(false)
        });
    }

    pub fn push_entry(&mut self, session_id: String, entry: SessionEntry) {
        self.inner.entry(session_id).or_default().push(entry);
    }

    pub fn iter_sessions(&self) -> impl Iterator<Item = (&String, &Vec<SessionEntry>)> {
        self.inner.iter()
    }
}

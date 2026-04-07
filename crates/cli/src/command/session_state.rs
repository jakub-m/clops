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

    pub fn format_xbar(&self) -> String {
        if self.inner.is_empty() {
            return String::new();
        }
        let statuses: Vec<String> = self.inner.values().map(|entries| session_xbar_status(entries)).collect();
        statuses.join(" ")
    }
}

fn session_xbar_status(entries: &[SessionEntry]) -> String {
    let last_event = entries.last().map(|e| e.event_name).unwrap_or("");

    let base = match last_event {
        "Stop" => 'S',
        "PermissionRequest" => 'P',
        _ => '_',
    };

    let mut status = String::new();
    status.push(base);

    if last_event == "Notification" {
        status.push('N');
    }

    let starts = entries.iter().filter(|e| e.event_name == "SubagentStart").count();
    let stops = entries.iter().filter(|e| e.event_name == "SubagentStop").count();
    let active = starts.saturating_sub(stops);
    for _ in 0..active {
        status.push('A');
    }

    status
}

use std::collections::HashMap;

use chrono::{DateTime, Local, Utc};

pub struct SessionEntry {
    pub event_name: &'static str,
    pub timestamp: DateTime<Utc>,
}

#[derive(Default)]
pub struct SessionMap {
    inner: HashMap<String, Vec<SessionEntry>>,
}

impl SessionMap {
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn remove(&mut self, session_id: &str) {
        self.inner.remove(session_id);
    }

    pub fn push_entry(&mut self, session_id: String, entry: SessionEntry) {
        self.inner.entry(session_id).or_default().push(entry);
    }

    pub fn format_ps(&self) -> String {
        if self.inner.is_empty() {
            return "no sessions\n".to_string();
        }
        let now = Utc::now();
        let mut out = String::new();
        for (session_id, entries) in self.inner.iter() {
            out.push_str(session_id);
            out.push('\n');
            for entry in entries {
                let elapsed = format_elapsed(entry.timestamp, now);
                out.push_str(&format!("  {} {}\n", entry.event_name, elapsed));
            }
        }
        out
    }

    pub fn format_xbar(&self) -> String {
        if self.inner.is_empty() {
            return String::new();
        }
        let statuses: Vec<String> = self.inner.values().map(|entries| session_xbar_status(entries)).collect();
        statuses.join(" ")
    }
}

fn format_elapsed(from: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let delta = now.signed_duration_since(from);
    let total_secs = delta.num_seconds().max(0);

    if total_secs < 60 {
        return format!("{total_secs}s");
    }

    let hours = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;

    if hours >= 24 {
        return from.with_timezone(&Local).format("%Y-%m-%d %H:%M").to_string();
    }

    if hours > 0 {
        format!("{hours}h{mins}m")
    } else {
        format!("{mins}m")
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

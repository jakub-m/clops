use super::session_state::{SessionEntry, SessionMap};

pub struct EventFilter {
    event_name: &'static str,
    icon: &'static str,
}

impl EventFilter {
    pub const fn new(event_name: &'static str, icon: &'static str) -> Self {
        Self { event_name, icon }
    }
}

#[derive(Clone)]
pub struct Formatter {
    filters: &'static [EventFilter],
    /// How many icons per session to show.
    tail: usize,
}

impl Formatter {
    pub fn new(filters: &'static [EventFilter], tail: usize) -> Self {
        Self { filters, tail }
    }

    pub fn format(&self, sessions: &SessionMap) -> String {
        let session_lines: Vec<String> = sessions
            .iter_sessions()
            .map(|(id, entries)| {
                let short_id = &id[..id.len().min(8)];
                let icons = self.recent_icons(entries);
                format!("{short_id}: {icons} | bash=clops param1=remove param2={id} terminal=false refresh=true")
            })
            .collect();

        let top_icon = sessions
            .iter_sessions()
            .flat_map(|(_, entries)| entries.last())
            .max_by_key(|e| e.timestamp)
            .and_then(|e| self.icon_for(e.event_name))
            .unwrap_or("-");

        let mut out = format!("{top_icon}\n---\n");
        for line in &session_lines {
            out.push_str(line);
            out.push('\n');
        }
        out
    }

    fn recent_icons(&self, entries: &[SessionEntry]) -> String {
        let matched: Vec<&str> = entries
            .iter()
            .filter_map(|e| self.icon_for(e.event_name))
            .collect();
        let start = matched.len().saturating_sub(self.tail);
        matched[start..].join("")
    }

    fn icon_for(&self, event_name: &str) -> Option<&'static str> {
        self.filters
            .iter()
            .find(|f| f.event_name == event_name)
            .map(|f| f.icon)
    }
}

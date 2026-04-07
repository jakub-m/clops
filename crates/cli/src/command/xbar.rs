use super::session_state::{SessionEntry, SessionMap};

#[derive(Clone)]
pub struct Formatter {
    icons: &'static [(&'static str, &'static str)],
    tail: usize,
}

impl Formatter {
    pub fn new(icons: &'static [(&'static str, &'static str)], tail: usize) -> Self {
        Self { icons, tail }
    }

    pub fn format(&self, sessions: &SessionMap) -> String {
        let session_lines: Vec<String> = sessions
            .iter_sessions()
            .map(|(id, entries)| {
                let short_id = &id[..id.len().min(8)];
                let icons = self.recent_icons(entries);
                format!("{short_id}: {icons}")
            })
            .collect();

        let total = session_lines.len();
        let mut out = format!("{total}\n---\n");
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
        self.icons
            .iter()
            .find(|(name, _)| *name == event_name)
            .map(|(_, icon)| *icon)
    }
}

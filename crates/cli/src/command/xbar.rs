use super::session_state::{SessionEntry, SessionMap};

#[derive(Clone)]
pub struct Formatter {
    count_events: Vec<&'static str>,
}

impl Formatter {
    pub fn new(count_events: Vec<&'static str>) -> Self {
        Self { count_events }
    }

    pub fn format(&self, sessions: &SessionMap) -> String {
        let session_lines: Vec<String> = sessions
            .iter_sessions()
            .map(|(id, entries)| {
                let short_id = &id[..id.len().min(8)];
                let count = self.count_matching(entries);
                format!("{short_id}: {count}")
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

    fn count_matching(&self, entries: &[SessionEntry]) -> usize {
        entries
            .iter()
            .filter(|e| self.count_events.contains(&e.event_name))
            .count()
    }
}

use super::session_state::{SessionEntry, SessionMap};

#[derive(Clone)]
pub struct Formatter;

impl Formatter {
    pub fn format(&self, sessions: &SessionMap) -> String {
        let statuses: Vec<String> = sessions
            .iter_sessions()
            .map(|(_id, entries)| session_status(entries))
            .collect();
        statuses.join(" ")
    }
}

fn session_status(entries: &[SessionEntry]) -> String {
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

    let starts = entries
        .iter()
        .filter(|e| e.event_name == "SubagentStart")
        .count();
    let stops = entries
        .iter()
        .filter(|e| e.event_name == "SubagentStop")
        .count();
    let active = starts.saturating_sub(stops);
    for _ in 0..active {
        status.push('A');
    }

    status
}

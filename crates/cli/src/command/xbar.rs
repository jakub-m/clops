use clops_hooks::HookInput;

use super::icons;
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
                let label = last_summary(entries, 10);
                let tooltip = last_tooltip(entries);
                let icons = self.recent_icons(entries);
                format!("{label}: {icons} | tooltip={tooltip} bash=clops param1=remove param2={id} terminal=false refresh=true")
            })
            .collect();

        let top_icon = sessions
            .iter_sessions()
            .flat_map(|(_, entries)| entries.iter())
            .filter_map(|e| self.icon_for(e.event_name).map(|icon| (e.timestamp, icon)))
            .max_by_key(|(ts, _)| *ts)
            .map(|(_, icon)| icon);

        if session_lines.is_empty() && top_icon.is_none() {
            return String::new();
        }

        let top_icon = top_icon.unwrap_or(icons::CENTRAL_DOT);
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

/// Best short label for the session, derived from the event payload.
/// Returns empty for events that don't produce useful session labels —
/// `last_summary` skips empties when picking what to display.
pub fn summarize(hook: &HookInput) -> String {
    match hook {
        HookInput::UserPromptSubmit(h) => h.prompt.clone(),
        HookInput::PreToolUse(h) => tool_input_summary(&h.tool_input),
        HookInput::PermissionRequest(h) => tool_input_summary(&h.tool_input),
        HookInput::PermissionDenied(h) => tool_input_summary(&h.tool_input),
        HookInput::PostToolUse(h) => tool_input_summary(&h.tool_input),
        HookInput::PostToolUseFailure(h) => tool_input_summary(&h.tool_input),
        HookInput::SubagentStart(h) => h.agent_type.clone(),
        HookInput::TaskCompleted(h) => h.task_subject.clone(),
        HookInput::WorktreeCreate(h) => h.name.clone(),
        _ => String::new(),
    }
}

pub fn tooltip_for(hook: &HookInput) -> String {
    let event = hook.event_name();
    let detail = match hook {
        HookInput::UserPromptSubmit(h) => h.prompt.clone(),
        HookInput::PreToolUse(h) => tool_input_tooltip(&h.tool_name, &h.tool_input),
        HookInput::PermissionRequest(h) => tool_input_tooltip(&h.tool_name, &h.tool_input),
        HookInput::PermissionDenied(h) => {
            format!("{}: {}", tool_input_tooltip(&h.tool_name, &h.tool_input), h.reason)
        }
        HookInput::PostToolUse(h) => tool_input_tooltip(&h.tool_name, &h.tool_input),
        HookInput::PostToolUseFailure(h) => {
            format!("{}: {}", tool_input_tooltip(&h.tool_name, &h.tool_input), h.error)
        }
        HookInput::Stop(h) => h.stop_reason.clone().unwrap_or_default(),
        HookInput::SubagentStart(h) => format!("agent: {}", h.agent_type),
        HookInput::TaskCompleted(h) => {
            let mut s = h.task_subject.clone();
            if let Some(desc) = &h.task_description {
                s.push_str(" - ");
                s.push_str(desc);
            }
            s
        }
        _ => String::new(),
    };
    if detail.is_empty() {
        event.to_string()
    } else {
        format!("[{event}] {detail}")
    }
}

fn tool_input_tooltip(tool_name: &str, input: &serde_json::Value) -> String {
    let mut parts = vec![tool_name.to_string()];
    for key in &["command", "file_path", "pattern", "query", "prompt", "url"] {
        if let Some(v) = input.get(key).and_then(|v| v.as_str()) {
            parts.push(v.to_string());
        }
    }
    if let Some(v) = input.get("description").and_then(|v| v.as_str()) {
        parts.push(v.to_string());
    }
    parts.join(": ")
}

fn tool_input_summary(input: &serde_json::Value) -> String {
    for key in &["command", "file_path", "pattern", "query", "prompt"] {
        if let Some(v) = input.get(key).and_then(|v| v.as_str()) {
            return v.to_string();
        }
    }
    if let Some(v) = input.get("description").and_then(|v| v.as_str()) {
        return v.to_string();
    }
    input.to_string()
}

fn last_tooltip(entries: &[SessionEntry]) -> String {
    entries
        .iter()
        .rev()
        .map(|e| e.tooltip.as_str())
        .find(|s| !s.is_empty())
        .unwrap_or("?")
        .to_string()
}

fn last_summary(entries: &[SessionEntry], max_len: usize) -> String {
    let s = entries
        .iter()
        .rev()
        .map(|e| e.summary.as_str())
        .find(|s| !s.is_empty())
        .unwrap_or("?");
    if s.len() <= max_len {
        s.to_string()
    } else {
        // Truncate at char boundary
        let end = s.char_indices().nth(max_len).map(|(i, _)| i).unwrap_or(s.len());
        format!("{}..", &s[..end])
    }
}

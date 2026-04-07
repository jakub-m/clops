use clops_hooks::HookInput;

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
                let icons = self.recent_icons(entries);
                format!("{label}: {icons} | bash=clops param1=remove param2={id} terminal=false refresh=true")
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

pub fn summarize(hook: &HookInput) -> String {
    match hook {
        HookInput::SessionStart(h) => format!("{:?}", h.source),
        HookInput::UserPromptSubmit(h) => h.prompt.clone(),
        HookInput::PreToolUse(h) => h.tool_name.clone(),
        HookInput::PermissionRequest(h) => h.tool_name.clone(),
        HookInput::PermissionDenied(h) => h.tool_name.clone(),
        HookInput::PostToolUse(h) => h.tool_name.clone(),
        HookInput::PostToolUseFailure(h) => h.tool_name.clone(),
        HookInput::Notification(h) => h.message.clone(),
        HookInput::SubagentStart(h) => h.agent_type.clone(),
        HookInput::SubagentStop(h) => h.agent_type.clone(),
        HookInput::Stop(h) => h.stop_reason.clone().unwrap_or_default(),
        HookInput::TeammateIdle(h) => h.teammate_name.clone(),
        HookInput::TaskCompleted(h) => h.task_subject.clone(),
        HookInput::ConfigChange(h) => format!("{:?}", h.source),
        HookInput::WorktreeCreate(h) => h.name.clone(),
        HookInput::WorktreeRemove(h) => h.worktree_path.clone(),
        HookInput::PreCompact(h) => format!("{:?}", h.trigger),
        HookInput::SessionEnd(h) => format!("{:?}", h.reason),
    }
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

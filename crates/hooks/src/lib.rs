//! Taken from https://code.claude.com/docs/en/hooks

use serde::{Deserialize, Serialize};
use serde_json::Value;

// ---------------------------------------------------------------------------
// Common fields present in every hook input
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommonFields {
    pub session_id: String,
    pub transcript_path: String,
    pub cwd: String,
    pub permission_mode: Option<PermissionMode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PermissionMode {
    Default,
    Plan,
    AcceptEdits,
    Auto,
    DontAsk,
    BypassPermissions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HookEventName {
    SessionStart,
    UserPromptSubmit,
    PreToolUse,
    PermissionRequest,
    PermissionDenied,
    PostToolUse,
    PostToolUseFailure,
    Notification,
    SubagentStart,
    SubagentStop,
    Stop,
    TeammateIdle,
    TaskCompleted,
    ConfigChange,
    WorktreeCreate,
    WorktreeRemove,
    PreCompact,
    SessionEnd,
}

impl HookEventName {
    pub const ALL_NAMES: &[&str] = &[
        "SessionStart",
        "UserPromptSubmit",
        "PreToolUse",
        "PermissionRequest",
        "PermissionDenied",
        "PostToolUse",
        "PostToolUseFailure",
        "Notification",
        "SubagentStart",
        "SubagentStop",
        "Stop",
        "TeammateIdle",
        "TaskCompleted",
        "ConfigChange",
        "WorktreeCreate",
        "WorktreeRemove",
        "PreCompact",
        "SessionEnd",
    ];
}

// ---------------------------------------------------------------------------
// Per-hook input payloads
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionStartInput {
    #[serde(flatten)]
    pub common: CommonFields,
    pub source: SessionStartSource,
    pub model: Option<String>,
    pub agent_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionStartSource {
    Startup,
    Resume,
    Clear,
    Compact,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPromptSubmitInput {
    #[serde(flatten)]
    pub common: CommonFields,
    pub prompt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreToolUseInput {
    #[serde(flatten)]
    pub common: CommonFields,
    pub tool_name: String,
    pub tool_input: Value,
    pub tool_use_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionSuggestion {
    #[serde(rename = "type")]
    pub suggestion_type: PermissionSuggestionType,
    pub behavior: Option<PermissionSuggestionBehavior>,
    pub destination: Option<PermissionSuggestionDestination>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PermissionSuggestionType {
    AddRules,
    ReplaceRules,
    RemoveRules,
    SetMode,
    AddDirectories,
    RemoveDirectories,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PermissionSuggestionBehavior {
    Allow,
    Deny,
    Ask,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PermissionSuggestionDestination {
    Session,
    LocalSettings,
    ProjectSettings,
    UserSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionRequestInput {
    #[serde(flatten)]
    pub common: CommonFields,
    pub tool_name: String,
    pub tool_input: Value,
    pub permission_suggestions: Option<Vec<PermissionSuggestion>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionDeniedInput {
    #[serde(flatten)]
    pub common: CommonFields,
    pub tool_name: String,
    pub tool_input: Value,
    pub tool_use_id: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostToolUseInput {
    #[serde(flatten)]
    pub common: CommonFields,
    pub tool_name: String,
    pub tool_input: Value,
    pub tool_response: Value,
    pub tool_use_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostToolUseFailureInput {
    #[serde(flatten)]
    pub common: CommonFields,
    pub tool_name: String,
    pub tool_input: Value,
    pub tool_use_id: String,
    pub error: String,
    pub is_interrupt: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationInput {
    #[serde(flatten)]
    pub common: CommonFields,
    pub message: String,
    pub title: Option<String>,
    pub notification_type: NotificationType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationType {
    PermissionPrompt,
    IdlePrompt,
    AuthSuccess,
    ElicitationDialog,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubagentStartInput {
    #[serde(flatten)]
    pub common: CommonFields,
    pub agent_id: String,
    pub agent_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubagentStopInput {
    #[serde(flatten)]
    pub common: CommonFields,
    pub stop_hook_active: bool,
    pub agent_id: String,
    pub agent_type: String,
    pub agent_transcript_path: String,
    pub last_assistant_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StopInput {
    #[serde(flatten)]
    pub common: CommonFields,
    pub stop_hook_active: bool,
    pub last_assistant_message: Option<String>,
    pub stop_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeammateIdleInput {
    #[serde(flatten)]
    pub common: CommonFields,
    pub teammate_name: String,
    pub team_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskCompletedInput {
    #[serde(flatten)]
    pub common: CommonFields,
    pub task_id: String,
    pub task_subject: String,
    pub task_description: Option<String>,
    pub teammate_name: Option<String>,
    pub team_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigChangeInput {
    #[serde(flatten)]
    pub common: CommonFields,
    pub source: ConfigChangeSource,
    pub file_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfigChangeSource {
    UserSettings,
    ProjectSettings,
    LocalSettings,
    PolicySettings,
    Skills,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorktreeCreateInput {
    #[serde(flatten)]
    pub common: CommonFields,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorktreeRemoveInput {
    #[serde(flatten)]
    pub common: CommonFields,
    pub worktree_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreCompactInput {
    #[serde(flatten)]
    pub common: CommonFields,
    pub trigger: PreCompactTrigger,
    pub custom_instructions: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PreCompactTrigger {
    Manual,
    Auto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionEndInput {
    #[serde(flatten)]
    pub common: CommonFields,
    pub reason: SessionEndReason,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionEndReason {
    Clear,
    Logout,
    PromptInputExit,
    BypassPermissionsDisabled,
    Other,
}

// ---------------------------------------------------------------------------
// Tool input structs (used inside PreToolUse / PostToolUse / etc.)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BashToolInput {
    pub command: String,
    pub description: Option<String>,
    pub timeout: Option<u64>,
    pub run_in_background: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WriteToolInput {
    pub file_path: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditToolInput {
    pub file_path: String,
    pub old_string: String,
    pub new_string: String,
    pub replace_all: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadToolInput {
    pub file_path: String,
    pub offset: Option<u64>,
    pub limit: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobToolInput {
    pub pattern: String,
    pub path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrepToolInput {
    pub pattern: String,
    pub path: Option<String>,
    pub glob: Option<String>,
    pub output_mode: Option<String>,
    #[serde(rename = "-i")]
    pub case_insensitive: Option<bool>,
    pub multiline: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebFetchToolInput {
    pub url: String,
    pub prompt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebSearchToolInput {
    pub query: String,
    pub allowed_domains: Option<Vec<String>>,
    pub blocked_domains: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskToolInput {
    pub prompt: String,
    pub description: String,
    pub subagent_type: String,
    pub model: Option<String>,
}

// ---------------------------------------------------------------------------
// Unified envelope: deserialize any hook input
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "hook_event_name")]
pub enum HookInput {
    SessionStart(SessionStartInput),
    UserPromptSubmit(UserPromptSubmitInput),
    PreToolUse(PreToolUseInput),
    PermissionRequest(PermissionRequestInput),
    PermissionDenied(PermissionDeniedInput),
    PostToolUse(PostToolUseInput),
    PostToolUseFailure(PostToolUseFailureInput),
    Notification(NotificationInput),
    SubagentStart(SubagentStartInput),
    SubagentStop(SubagentStopInput),
    Stop(StopInput),
    TeammateIdle(TeammateIdleInput),
    TaskCompleted(TaskCompletedInput),
    ConfigChange(ConfigChangeInput),
    WorktreeCreate(WorktreeCreateInput),
    WorktreeRemove(WorktreeRemoveInput),
    PreCompact(PreCompactInput),
    SessionEnd(SessionEndInput),
}

impl HookInput {
    pub fn from_stdin() -> Result<Self, serde_json::Error> {
        serde_json::from_reader(std::io::stdin())
    }

    pub fn from_str(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }

    pub fn session_id(&self) -> &str {
        match self {
            Self::SessionStart(h) => &h.common.session_id,
            Self::UserPromptSubmit(h) => &h.common.session_id,
            Self::PreToolUse(h) => &h.common.session_id,
            Self::PermissionRequest(h) => &h.common.session_id,
            Self::PermissionDenied(h) => &h.common.session_id,
            Self::PostToolUse(h) => &h.common.session_id,
            Self::PostToolUseFailure(h) => &h.common.session_id,
            Self::Notification(h) => &h.common.session_id,
            Self::SubagentStart(h) => &h.common.session_id,
            Self::SubagentStop(h) => &h.common.session_id,
            Self::Stop(h) => &h.common.session_id,
            Self::TeammateIdle(h) => &h.common.session_id,
            Self::TaskCompleted(h) => &h.common.session_id,
            Self::ConfigChange(h) => &h.common.session_id,
            Self::WorktreeCreate(h) => &h.common.session_id,
            Self::WorktreeRemove(h) => &h.common.session_id,
            Self::PreCompact(h) => &h.common.session_id,
            Self::SessionEnd(h) => &h.common.session_id,
        }
    }

    pub fn event_name(&self) -> &'static str {
        match self {
            Self::SessionStart(_) => "SessionStart",
            Self::UserPromptSubmit(_) => "UserPromptSubmit",
            Self::PreToolUse(_) => "PreToolUse",
            Self::PermissionRequest(_) => "PermissionRequest",
            Self::PermissionDenied(_) => "PermissionDenied",
            Self::PostToolUse(_) => "PostToolUse",
            Self::PostToolUseFailure(_) => "PostToolUseFailure",
            Self::Notification(_) => "Notification",
            Self::SubagentStart(_) => "SubagentStart",
            Self::SubagentStop(_) => "SubagentStop",
            Self::Stop(_) => "Stop",
            Self::TeammateIdle(_) => "TeammateIdle",
            Self::TaskCompleted(_) => "TaskCompleted",
            Self::ConfigChange(_) => "ConfigChange",
            Self::WorktreeCreate(_) => "WorktreeCreate",
            Self::WorktreeRemove(_) => "WorktreeRemove",
            Self::PreCompact(_) => "PreCompact",
            Self::SessionEnd(_) => "SessionEnd",
        }
    }
}

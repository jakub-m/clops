use std::path::Path;

const NOTIFY_COMMAND: &str = "cloudbar notify";

pub fn run(claude_settings: &Path) {
    let content =
        std::fs::read_to_string(claude_settings).unwrap_or_else(|_| "{}".to_string());

    let mut settings: serde_json::Value =
        serde_json::from_str(&content).expect("failed to parse settings JSON");

    let hooks = settings
        .as_object_mut()
        .expect("settings is not a JSON object")
        .entry("hooks")
        .or_insert_with(|| serde_json::json!({}))
        .as_object_mut()
        .expect("hooks is not a JSON object");

    let mut added = 0u32;

    for hook_name in cloudbar_hooks::HookEventName::ALL_NAMES {
        let hook_entries = hooks
            .entry(*hook_name)
            .or_insert_with(|| serde_json::json!([]))
            .as_array_mut()
            .expect("hook entry is not an array");

        let already_present = hook_entries.iter().any(|entry| {
            entry
                .get("hooks")
                .and_then(|h| h.as_array())
                .is_some_and(|inner| {
                    inner.iter().any(|hook| {
                        hook.get("command")
                            .and_then(|c| c.as_str())
                            .is_some_and(|c| c.contains(NOTIFY_COMMAND))
                    })
                })
        });

        if !already_present {
            hook_entries.push(serde_json::json!({
                "matcher": "*",
                "hooks": [
                    {
                        "type": "command",
                        "command": NOTIFY_COMMAND
                    }
                ]
            }));
            added += 1;
        }
    }

    let output =
        serde_json::to_string_pretty(&settings).expect("failed to serialize settings JSON");
    std::fs::write(claude_settings, output).expect("failed to write settings file");

    let total = cloudbar_hooks::HookEventName::ALL_NAMES.len();
    let skipped = total as u32 - added;
    eprintln!(
        "installed cloudbar notify into {path}: {added} added, {skipped} already present",
        path = claude_settings.display()
    );
}

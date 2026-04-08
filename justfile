check:
    cargo check --workspace

test:
    cargo test --workspace

build:
    cargo build --workspace

install:
    cargo install --path crates/cli
    -kill $(cat ~/.clops.pid)

listen:
  cargo run -- listen -v

notify: _send-notify xbar

[private]
_send-notify:
  echo '{"hook_event_name":"PermissionRequest","session_id":"deadbeef-1234-5678-9abc-def012345678","transcript_path":"/tmp/fake","cwd":"/tmp","tool_name":"Bash","tool_input":{}}' | cargo run -- notify

xbar:
  curl http://127.0.0.1:8009/xbar

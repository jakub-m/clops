check:
    cargo check --workspace

test:
    cargo test --workspace

build:
    cargo build --workspace

install-bin:
    cargo install --path crates/cli

listen:
  cargo run -- listen

notify:
  cargo run -- notify

ps:
  curl 'http://127.0.0.1:8009/ps'


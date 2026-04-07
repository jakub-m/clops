check:
    cargo check --workspace

test:
    cargo test --workspace

build:
    cargo build --workspace

install:
    cargo install --path crates/cli

listen:
  cargo run -- listen

notify:
  cargo run -- notify



check:
    cargo check --workspace

test:
    cargo test --workspace

build:
    cargo build --workspace

listen:
  cargo run -- listen

notify:
  echo '{}' | cargo run -- notify

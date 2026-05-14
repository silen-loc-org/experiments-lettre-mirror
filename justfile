export PORT := "8081"

run: kill
    cargo run

kill:
    #!/usr/bin/env bash
    lsof -ti:8080 | xargs -r kill -9 || true

alias v := verify


down:
    just docker stop

test:
    cargo test

verify:
    cargo fmt -- --check
    cargo check
    cargo clippy
    cargo test


fmt:
    cargo fmt
    cargo clippy --fix --allow-dirty

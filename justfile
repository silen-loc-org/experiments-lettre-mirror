export PORT := "8081"
export MAIN_KEY := "secure"

run: kill
    cargo run

kill:
    #!/usr/bin/env bash
    lsof -ti:8081 | xargs -r kill -9 || true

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

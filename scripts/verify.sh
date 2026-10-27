#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
cargo fmt --all -- --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
cargo test --release --locked --offline
trace_file=$(mktemp)
repeat_file=$(mktemp)
trap 'rm -f -- "$trace_file" "$repeat_file"' EXIT
cargo run --quiet --release --locked --offline -- --ticks 20 > "$trace_file"
cargo run --quiet --release --locked --offline -- --ticks 20 > "$repeat_file"
diff -u fixtures/demo-20.jsonl "$trace_file"
cmp "$trace_file" "$repeat_file"
printf '%s\n' 'PASS: formatting, lint, debug/release tests, golden trace, repeatability'

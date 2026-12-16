#!/bin/sh
# The formatting, lint and test steps of CI. Arguments go to `cargo test`:
#   scripts/check.sh git::    runs only the tests whose name contains "git::"
set -eu
cd "$(dirname "$0")/.."

cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked "$@"

#!/usr/bin/env bash
# meow autonomous QA script.
#
# Runs the full verification pipeline and fails non-zero on any issue, so it
# can be used as the gate for the agent self-test & repair loop.
set -euo pipefail

cd "$(dirname "$0")/.."

echo "==> cargo fmt --check"
cargo fmt --check

echo "==> cargo clippy --workspace -- -D warnings"
cargo clippy --workspace -- -D warnings

echo "==> cargo test --workspace"
cargo test --workspace

echo "==> cargo build -p meow-code"
cargo build -p meow-code

echo "==> LOC audit: every file under crates/*/src/ must be <= 300 LOC"
oversized=$(find crates -name '*.rs' -path '*/src/*' -exec wc -l {} + | sort -n | awk '$1 > 300 && $2 ~ /\// {print $2 ": " $1 " lines"}')
if [ -n "$oversized" ]; then
    echo "ERROR: the following source files exceed the 300 LOC hard cap:"
    echo "$oversized"
    exit 1
fi
echo "LOC audit passed (all files <= 300 LOC)"

echo "==> QA pipeline complete: all checks passed"

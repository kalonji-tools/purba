#!/usr/bin/env bash
# mac.sh <sha>: clippy of purba for macOS on Linux, with compilers that make empty files. It links and runs nothing.
set -uo pipefail
B=/tmp/purba-macos.9o7dsM T=/tmp/claude-1973/mac-$1
mkdir -p "$T/src"; git archive "$1" | tar x -C "$T/src"; cd "$T/src" || exit 1
export RUSTUP_HOME=$B/rustup CARGO_TARGET_DIR=$T/target PYO3_CROSS_PYTHON_VERSION=3.13 PYO3_CROSS_PYTHON_IMPLEMENTATION=CPython
export CC_aarch64_apple_darwin=$B/bin/fakecc AR_aarch64_apple_darwin=$B/bin/fakear
cargo +nightly-2026-12-28 clippy --workspace --all-targets --target aarch64-apple-darwin --keep-going >"$T/out" 2>&1; echo "macOS clippy: exit $?"
grep -E '^(error|warning)' -A8 "$T/out" | head -60

#!/usr/bin/env bash
# Build a porter's folder for one form: purba's rules with that form's
# SWITCHES.md, the pytest original of the dateutil test, and a port that holds
# the project's file and the loguru port, which both forms share.
# $1 = the eval folder; it holds the venv at $1/.venv. $2 = decorator or comment.
set -euo pipefail
E="$1"
F="$2"
H="$(cd "$(dirname "$0")/.." && pwd)" # proto/1383/
P="$E/porter-$F"
rm -rf "$P"
mkdir -p "$P/rules" "$P/ORIGINAL_pytest/tests" "$P/port/tests"
cp "$H"/rules/*.md "$H/rules-$F/SWITCHES.md" "$P/rules/"
cp "$H/benchmark/pytest/tests/test_parser.py" "$P/ORIGINAL_pytest/tests/"
cp "$H/benchmark/pytest/pyproject.toml" "$P/ORIGINAL_pytest/"
cp "$H/benchmark/purba-$F/pyproject.toml" "$P/port/"
cp "$H/benchmark/purba-$F/tests/test_add_option_format.py" "$P/port/tests/"

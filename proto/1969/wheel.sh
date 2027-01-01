#!/usr/bin/env bash
# wheel.sh <tree> <name> [fault]: the release wheel of <tree>, and a venv for 3.14.4, 3.13 and 3.12
set -uo pipefail
tree=$1 name=$2 T=/tmp/claude-1969 P=~/.local/share/uv/python
features=(); kind=release; [ "${3:-}" = fault ] && features=(--features extension-module,fault) && kind=fault
cd "$tree" || exit 1
rm -rf "$T/wheels-$name"
CARGO_TARGET_DIR=$T/target-$kind mise exec -- maturin build --release --quiet "${features[@]}" --out "$T/wheels-$name" 2>&1 | grep -E '^(error|warning)' -A9
ls "$T/wheels-$name"/*.whl >/dev/null || exit 1
for v in 3.14.4:3.14 3.13.13:3.13 3.12.15:3.12; do
  ( "$P/cpython-${v%:*}-linux-x86_64-gnu/bin/python${v#*:}" -m venv --clear "$T/venv-$name-${v#*:}" &&
    "$T/venv-$name-${v#*:}/bin/python" -m pip install -q --no-index --find-links "$T/wheels-$name" purba 2>&1 | grep -v notice
    "$T/venv-$name-${v#*:}/bin/purba" --version ) &
done; wait

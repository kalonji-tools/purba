#!/usr/bin/env bash
# wheel.sh <tree> <name> [fault]: the release wheel of <tree>, and a venv for 3.14, 3.13 and 3.12.
# The normal and the fault build have a target folder each, so the two can run at the same time.
set -uo pipefail
tree=$1 name=$2 T=/tmp/claude-1787 P=~/.local/share/uv/python
features=(); kind=release
[ "${3:-}" = fault ] && features=(--features extension-module,fault) && kind=fault
cd "$tree" || exit 1
rm -rf "$T/wheels-$name"
CARGO_BUILD_JOBS=10 CARGO_TARGET_DIR=$T/target-$kind mise exec -- \
  maturin build --release --quiet "${features[@]}" --out "$T/wheels-$name" || exit 1
pids=()
for v in 3.14.4:3.14 3.13.13:3.13 3.12.15:3.12; do
  (
    set -e
    venv=$T/venv-$name-${v#*:}
    "$P/cpython-${v%:*}-linux-x86_64-gnu/bin/python${v#*:}" -m venv --clear "$venv"
    "$venv/bin/python" -m pip install -q --disable-pip-version-check --no-index --find-links "$T/wheels-$name" purba
    echo "$name ${v#*:}: $("$venv/bin/purba" --version) of $(git rev-parse --short HEAD)"
  ) &
  pids+=($!)
done
rc=0
for pid in "${pids[@]}"; do wait "$pid" || rc=1; done
exit $rc

#!/usr/bin/env bash
# build.sh <src folder> <venv name>: the release wheel of a checkout, in a venv of CPython 3.14.4
B=/tmp/claude-1789-25340d; cd "$B/$1" || exit 2
[ -d "$B/venv-$2" ] || uv venv -q --python 3.14.4 "$B/venv-$2"
mkdir -p "$B/wheels-$2"; rm -f "$B/wheels-$2"/*.whl
CARGO_TARGET_DIR=$B/target mise exec -- maturin build --quiet --release -o "$B/wheels-$2" > "$B/build-$2.log" 2>&1 || { grep -E '^(error|warning)' -A12 "$B/build-$2.log" | head -70; exit 1; }
uv pip install -q --reinstall --python "$B/venv-$2/bin/python" --no-index --no-deps "$B/wheels-$2"/*.whl && echo "built $2"

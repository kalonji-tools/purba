#!/usr/bin/env bash
# PROTOTYPE (#1903), throwaway: builds the release wheel, and installs it in the venv at $1.
set -euo pipefail
venv=${1:?venv}
cd "$(dirname "$0")/../.."
rm -f target/proto/purba-*.whl
mise exec -- maturin build --release --quiet --out target/proto --interpreter "$venv/bin/python"
uv pip install -q --offline --no-deps --reinstall -p "$venv/bin/python" target/proto/purba-*.whl
echo "built $(git rev-parse --short HEAD)$(git diff --quiet HEAD -- crates || echo ' + changes')"

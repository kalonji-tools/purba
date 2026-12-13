#!/usr/bin/env bash
# Make one venv at $1, with the packages the originals and the ports import. $2 = the oxitest wheel.
set -euo pipefail
uv venv -q -p 3.12.15 "$1"
VIRTUAL_ENV="$1" uv pip install -q pytest==9.2.0 loguru==0.8.0 "$2" \
  'freezegun @ git+https://github.com/spulec/freezegun@92d61b3f5c31942a1039713574487bdcfcdbbfff'

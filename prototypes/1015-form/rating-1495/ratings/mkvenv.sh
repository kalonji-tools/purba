#!/usr/bin/env bash
# Make one venv at $1, with the packages the originals and the ports import. $2 = the oxitest wheel.
set -euo pipefail
uv venv -q -p 3.12.15 "$1"
VIRTUAL_ENV="$1" uv pip install -q pytest==9.2.0 loguru==0.8.0 flask==3.1.3 "$2" \
  'activesoup @ git+https://github.com/jelford/activesoup@3ae6c8301222824bb4fed151e8ca77ebebbbac66'

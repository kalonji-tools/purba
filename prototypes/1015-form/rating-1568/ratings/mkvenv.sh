#!/usr/bin/env bash
# Make one venv at $1, with the packages the originals and the ports import.
set -euo pipefail
uv venv -q -p 3.12.15 "$1"
VIRTUAL_ENV="$1" uv pip install -q pytest==9.2.0 pytest-mock==3.17.0 oxitest==4.0.0 loguru==0.8.0 flask==3.1.2

#!/usr/bin/env bash
# Make one venv at $1 with the packages the ports import, and each wheel or
# package that follows: a purba wheel, or the oxitest wheel.
set -euo pipefail
uv venv -q -p 3.12.14 "$1"
VIRTUAL_ENV="$1" uv pip install -q pytest==9.2.0 loguru==0.8.0 activesoup==0.3.1 flask==3.1.3 requests==2.34.2 "${@:2}"

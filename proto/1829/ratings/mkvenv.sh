#!/usr/bin/env bash
# Make one venv at $1 with the packages the ports import, and each wheel or
# package that follows: a purba wheel, or the oxitest wheel.
set -euo pipefail
uv venv -q -p 3.12.15 "$1"
VIRTUAL_ENV="$1" uv pip install -q pytest==9.2.0 loguru==0.8.0 pytest-asyncio==1.5.0 cashews==7.6.0 "${@:2}"

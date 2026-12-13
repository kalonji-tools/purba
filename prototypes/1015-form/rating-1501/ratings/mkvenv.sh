#!/usr/bin/env bash
# Make one venv at $1, with the packages the originals and the ports import. $2 = the oxitest wheel.
set -euo pipefail
uv venv -q -p 3.12.15 "$1"
VIRTUAL_ENV="$1" uv pip install -q pytest==9.2.0 loguru==0.8.0 "$2" \
  'dogpile.cache @ git+https://github.com/sqlalchemy/dogpile.cache@dc9f42331aeb796694c0d04b9a8cd01cbaa4e09d'

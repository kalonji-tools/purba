#!/usr/bin/env bash
# Make one venv at $1. openfisca-survey-manager writes its test data into its own package, so each
# porter and each rater gets a venv of their own: a file that one run leaves never reaches another.
# $2 = the oxitest wheel.
set -euo pipefail
uv venv -q -p 3.12.15 "$1"
VIRTUAL_ENV="$1" uv pip install -q pytest==8.4.2 pytest-order==1.5.0 pytest-mock==3.17.0 \
  loguru==0.8.0 "$2" 'openfisca-country-template>=7.1.5,<8.0.0' \
  'openfisca-survey-manager @ git+https://github.com/openfisca/openfisca-survey-manager@022e72f765e7fb5c554a56bb039bd03881c7307e'

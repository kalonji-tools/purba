#!/usr/bin/env bash
# Build a porter's folder for one runner: the two pytest originals that carry a
# skipif, the conftest they use, and an empty port.
# $1 = the eval folder; it holds the venv at $1/.venv. $2 = purba or oxitest.
set -euo pipefail
E="$1"
R="$2"
H="$(cd "$(dirname "$0")/.." && pwd)" # proto/1391/
P="${E}/porter-${R}"
rm -rf "${P}"
mkdir -p "${P}/ORIGINAL_pytest/tests" "${P}/port/tests"
O="${H}/benchmark/pytest"
cp "${O}/pyproject.toml" "${O}/LICENSE.loguru" "${P}/ORIGINAL_pytest/"
cp "${O}/tests/conftest.py" "${O}/tests/test_filesink_watch.py" "${O}/tests/test_template_strings.py" "${P}/ORIGINAL_pytest/tests/"
cp "${H}/benchmark/${R}/pyproject.toml" "${P}/port/"
if [[ "${R}" = purba ]]; then
  mkdir -p "${P}/rules"
  cp "${H}"/rules/*.md "${P}/rules/"
else
  cp "${H}/benchmark/oxitest/tests/__fixtures__.py" "${P}/port/tests/"
  # $3 = a checkout of oxitest; its README and user docs at 731c2b3f.
  mkdir -p "${P}/docs"
  cp -r "$3/README.md" "$3/docs/user" "${P}/docs/"
fi

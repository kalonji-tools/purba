#!/usr/bin/env bash
# Run shape/test_shape.py on each venv that follows, in a copy of the folder:
# a sync test that runs a nested async worker by asyncio.run, and an async def
# test. Print each venv's purba commit, what purba printed, and its exit code.
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
for venv in "$@"; do
  w="$(mktemp -d)"
  cp "${here}"/shape/* "${w}/"
  echo "## ${venv##*/}"
  (cd "${w}" && "${venv}/bin/purba" test_shape.py)
  echo "exit $?"
  rm -rf "${w}"
done

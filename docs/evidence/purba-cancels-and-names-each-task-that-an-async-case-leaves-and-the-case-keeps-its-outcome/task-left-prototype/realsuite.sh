#!/usr/bin/env bash
# cashews' test_add_prefix.py at 7.6.0, as ported for the rating of an async
# fixture, with no seed and with seed 1a of the rating of the line of a task
# left: a test starts `cache.set` and never awaits it. Under `breach`, with one
# check and with two. $V = a venv with the purba wheel and cashews 7.6.0.
# Writes raw/realsuite.out.
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
V=${V:?a venv with the purba wheel and cashews 7.6.0}
F=tests/cashews/test_add_prefix.py
out="${here}/raw/realsuite.out"
: >"${out}"
for seed in none 1a; do
  for n in one two; do
    w="$(mktemp -d)"
    cp -r "${here}/../1829/ports/candidate/." "${w}/"
    if [[ ${seed} == 1a ]]; then
      "${V}/bin/python" -I - "${w}/${F}" <<'PY'
import sys

path = sys.argv[1]
text = open(path).read()
text = text.replace("from unittest.mock import Mock", "import asyncio\nfrom unittest.mock import Mock", 1)
old = '    await cache.set(key="key", value="value")\n'
assert old in text, old
text = text.replace(old, old + '    asyncio.create_task(cache.set(key="later", value="v"))\n', 1)
open(path, "w").write(text)
PY
    fi
    {
      echo "== seed ${seed}, ${n} check(s)"
      (cd "${w}" && PURBA_PROTO_STRAY=breach PURBA_PROTO_STRAY_CHECKS="${n}" timeout 60 "${V}/bin/purba" "${F}" 2>&1 | grep -E 'task-|cases:|error' | sed "s#${w}#.#g")
      echo "exit ${PIPESTATUS[0]}"
    } >>"${out}"
    rm -rf "${w}"
  done
done

#!/usr/bin/env bash
# Seeds 1 to 3 of the rating, and 1a, in the purba port of cashews' file, each alone,
# on wheel A and on wheel B, before the raters ran.
# $1 = the venv of A, $2 = the venv of B. Writes seedprobe.out beside this script.
set -uo pipefail
H="$(cd "$(dirname "$0")/../.." && pwd)" # proto/
F=tests/cashews/test_add_prefix.py
out="$(dirname "$0")/seedprobe.out"
: >"${out}"
for seed in 1a 1 2 3; do
  for v in A B; do
    venv=$1
    [[ ${v} == B ]] && venv=$2
    w="$(mktemp -d)"
    cp -r "${H}/1829/ports/candidate/." "${w}/"
    "${venv}/bin/python" -I - "${w}/${F}" "${seed}" <<'EOF'
import sys

path, seed = sys.argv[1], sys.argv[2]
text = open(path).read()
text = text.replace("from unittest.mock import Mock", "import asyncio\nfrom unittest.mock import Mock", 1)
if seed == "1a":  # the task runs in the undo of the stocks, before the check
    old = '    await cache.set(key="key", value="value")\n'
    new = old + '    asyncio.create_task(cache.set(key="later", value="v"))\n'
elif seed == "1":
    text = text.replace(
        "def backend_factory():",
        'async def warm(cache):\n    await asyncio.sleep(0.05)\n    await cache.set(key="later", value="v")\n\n\ndef backend_factory():',
        1,
    )
    old = '    await cache.set(key="key", value="value")\n'
    new = old + "    asyncio.create_task(warm(cache))\n"
elif seed == "2":
    text = text.replace(
        "def backend_factory():",
        'async def refresh():\n    await asyncio.sleep(0)\n    raise RuntimeError("refresh failed")\n\n\ndef backend_factory():',
        1,
    )
    old = '    await cache.get(key="key")\n'
    new = "    asyncio.create_task(refresh())\n    await asyncio.sleep(0.01)\n" + old
else:
    text += (
        "\n\nasync def expiring():\n    backend = Memory(check_interval=0.01)\n"
        "    await backend.init()\n    return backend\n\n\n"
        "async def test_expiring(backend=use(expiring)):\n"
        '    got = await backend.get("missing")\n    assert got is None\n'
    )
    old = new = ""
assert old in text, old
text = text.replace(old, new, 1)
open(path, "w").write(text)
EOF
    {
      echo "== seed ${seed}, wheel ${v}"
      (cd "${w}" && "${venv}/bin/purba" "${F}" 2>&1 | grep -E 'task-|cases:|raised|error' | sed "s#${w}#.#g")
    } >>"${out}"
    rm -rf "${w}"
  done
done

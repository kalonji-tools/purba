#!/usr/bin/env bash
# forks.sh <python> <purba>: a process that a coroutine forks inside a loop, and that awaits there. First under
# `asyncio.run` alone, which gets 10 s, and then in a test of purba with a time limit of 2 s.
set -euo pipefail
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
export PYTHONDONTWRITEBYTECODE=1
cd "${work}"
echo '[tool.purba]' >pyproject.toml
cat >own.py <<'PY'
import asyncio
import os


async def forks(awaits: bool) -> str:
    child = os.fork()
    if awaits:
        await asyncio.sleep(0)
    if child == 0:
        return "child"
    await asyncio.to_thread(os.waitpid, child, 0)
    return "parent"


if __name__ == "__main__":
    print(asyncio.run(forks(awaits=True)), "returns", flush=True)
PY
cat >test_forks.py <<'PY'
from own import forks


async def test_goes_on() -> None:
    name = await forks(awaits=False)
    assert name == "neither"


async def test_awaits() -> None:
    name = await forks(awaits=True)
    assert name == "parent"
PY
clean() { sed -E "s,${work}/,,; s,(File \").*/(lib/python),\1\2,"; }
echo '$ timeout 10 python own.py'
code=0
timeout --kill-after 1 10 "$1" own.py >out.txt 2>&1 || code=$?
clean <out.txt
echo "exits ${code}"
echo '$ purba --timeout 2s test_forks.py'
"$2" --timeout 2s test_forks.py --random-seed 1 >out.txt 2>&1 || true
clean <out.txt
# After a kill at the time limit, the process that the test forked lives on.
for process in /proc/[0-9]*; do
  if [[ $(readlink "${process}/cwd") == "${work}" && ${process#/proc/} != "$$" ]]; then
    kill -KILL "${process#/proc/}" || true
  fi
done 2>/dev/null

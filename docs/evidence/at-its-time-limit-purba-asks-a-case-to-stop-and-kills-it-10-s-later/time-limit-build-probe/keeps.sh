#!/usr/bin/env bash
# keeps.sh <purba> <follower>: what the limit of 1 s does where a debugger or a fork hook stands in its way.
# <follower> is the folder `tests/debugger/follower` of purba, whose code replaces `os.fork` as a debugger does.
set -euo pipefail
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
export PYTHONDONTWRITEBYTECODE=1
cd "${work}"
echo '[tool.purba]' >pyproject.toml
ran() { sed -E '/^--random-seed/d; s/ --random-seed [0-9]+$//' <<<"$1"; }

cat >test_own.py <<'PY'
import bdb
import time


class Own(bdb.Bdb):
    def user_line(self, frame) -> None:
        time.sleep(3)
        self.set_quit()


def test_calls_a_debugger_of_its_own() -> None:
    Own().set_trace()
    got = 1
    assert got == 1
PY
echo '$ purba --timeout 1s test_own.py    # a debugger that is no pdb.Pdb'
ran "$("$1" --timeout 1s test_own.py || true)"

cat >test_naps.py <<'PY'
import time


def test_naps() -> None:
    time.sleep(1.5)
    got = 1
    assert got == 1
PY
echo
echo '$ PYTHONPATH=<follower> purba --timeout 1s test_naps.py    # a debugger that follows each fork'
ran "$(PYTHONPATH=$2 "$1" --timeout 1s test_naps.py || true)"

cat >test_hook.py <<'PY'
import os
import time

os.register_at_fork(before=lambda: time.sleep(300))


def test_one() -> None:
    got = 1
    assert got == 1
PY
echo
echo '$ timeout -s KILL 14 purba --timeout 1s test_hook.py    # a hook before the fork'
code=0
{ timeout -s KILL 14 "$1" --timeout 1s test_hook.py || code=$?; } 2>/dev/null
echo "exit ${code}"

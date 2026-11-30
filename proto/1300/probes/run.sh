#!/usr/bin/env bash
# Probe builds A, B, C: the issue's two Done-when files, and the two files
# whose fork hook reaps purba's child (reader, test's process).
# $1 = the eval folder, which holds venv-a, venv-b, venv-c.
set -uo pipefail
E="$1"
P="$E/probe"
rm -rf "$P"
mkdir -p "$P"
printf '[project]\nname = "p"\nversion = "0"\n\n[tool.purba]\n' >"$P/pyproject.toml"
cat >"$P/test_reading.py" <<'EOF'
import signal

seen = []


def test_fails_alone():
    signal.signal(signal.SIGCHLD, signal.SIG_IGN)
    assert seen.append(1) is None
    assert seen == [1]


def test_fails_in_order():
    signal.signal(signal.SIGCHLD, signal.SIG_IGN)
    got = 1
    assert got == 1
    assert got == 2
EOF
cat >"$P/test_load.py" <<'EOF'
import os
import signal
signal.signal(signal.SIGCHLD, signal.SIG_IGN)

seen = []


def test_fails_alone():
    assert seen.append(1) is None
    assert seen == [1]


def test_killed():
    got = 1
    os.kill(os.getpid(), signal.SIGKILL)
    assert got == 1
EOF
cat >"$P/test_reap.py" <<'EOF'
import os


def test_reaps():
    os.register_at_fork(after_in_parent=lambda: os.waitpid(-1, 0))
    got = 1
    assert got == 1
    assert got == 2
EOF
cat >"$P/test_reap_module.py" <<'EOF'
import os

os.register_at_fork(after_in_parent=lambda: os.waitpid(-1, 0))


def test_one():
    assert 1 + 1 == 2
EOF
for v in a b c; do
  for f in test_reading.py test_load.py test_reap.py test_reap_module.py; do
    echo "===== build $v: purba $f"
    (
      cd "$P" && "$E/venv-$v/bin/purba" "$f" 2>&1
      echo "exit $?"
    )
  done
done
echo "===== pytest (venv-a)"
(cd "$P" && "$E/venv-a/bin/pytest" -q -p no:cacheprovider test_reap.py test_reap_module.py 2>&1 | tail -4)

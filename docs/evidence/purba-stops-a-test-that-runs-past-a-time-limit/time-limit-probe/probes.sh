#!/usr/bin/env bash
# What a test that hangs does on purba's main, under ^C, SIGTERM, a held ^C and SIGKILL.
# Usage: probes.sh <path to purba> ; run it from an empty folder.
set -u
purba=${1:?path to purba}
printf '[tool.purba]\n' > pyproject.toml
cat > test_hang.py <<'PY'
import time


def test_before():
    assert 1 == 1


def test_hangs():
    time.sleep(3600)
    assert 1 == 1


def test_after():
    assert 2 == 2
PY
cat > test_masked.py <<'PY'
import signal
import time


def test_masked_hang():
    signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGINT, signal.SIGTERM})
    time.sleep(3600)
    assert 1 == 1
PY

# The tree of a run: purba, its zygote, the test's process.
tree() { local k; for k in $(pgrep -P "$1"); do echo "$k"; tree "$k"; done; }
# setsid makes purba lead a process group of its own, so -pid names that group.
start() { setsid env --default-signal=INT "$purba" "$@" & pid=$!; sleep 3; procs=$(tree "$pid"); }
left() {
  local p n=0
  for p in $procs; do kill -0 "$p" 2>/dev/null && { n=$((n + 1)); kill -KILL "$p"; }; done
  echo "processes of the run left alive: $n"
}

echo "=== A: one SIGINT to purba's process group, as a Ctrl-C does"
start test_hang.py; kill -INT -- "-$pid"; wait "$pid"; echo "exit $?"; sleep 1; left
echo "=== B: one SIGTERM to purba alone, as a CI cancel does"
start test_hang.py; kill -TERM "$pid"; wait "$pid"; echo "exit $?"; sleep 1; left
echo "=== C: the test holds SIGINT back; SIGINT to purba, then a second one 2 s later"
start test_masked.py; kill -INT "$pid"; sleep 2; kill -INT "$pid"; wait "$pid"; echo "exit $?"; sleep 1; left
echo "=== D: SIGKILL to purba alone"
start test_hang.py; kill -KILL "$pid"; wait "$pid" 2>/dev/null; echo "exit $?"; sleep 2; left

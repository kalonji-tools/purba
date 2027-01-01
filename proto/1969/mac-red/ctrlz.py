"""ctrlz.py <purba>: the Ctrl-Z test of tests/guard.bats, and what each process does after the fg.

It runs in a copy of tests/guard.
"""
import os
import signal
import subprocess
import sys
import time

from look import look

purba = sys.argv[1]
script = '"$0" "$1" & echo $! >../purba; wait 2>/dev/null; '
script += 'until [ "$(cat ../row)" = clean ]; do sleep 0.1; done'
child = subprocess.Popen(
    ["sh", "-c", script, purba, "test_runs.py::test_slow"],
    stdout=subprocess.PIPE, stderr=subprocess.PIPE, process_group=0,
)
began = time.monotonic()
while not os.path.exists("../marker") and time.monotonic() - began < 20:
    time.sleep(0.02)
pid = int(open("../purba").read())
look(child.pid, "the test runs", False)
os.killpg(child.pid, signal.SIGTSTP)
time.sleep(1)
look(child.pid, "after the Ctrl-Z", False)
os.kill(pid, signal.SIGKILL)
time.sleep(0.2)
os.killpg(child.pid, signal.SIGCONT)
began = time.monotonic()
while not os.path.exists("../undoing") and time.monotonic() - began < 4:
    time.sleep(0.02)
started = os.path.exists("../undoing")
print(f"   the undo started: {started}, {time.monotonic() - began:.2f} s after the fg")
look(child.pid, "after the fg", not started)
os.killpg(child.pid, signal.SIGKILL)

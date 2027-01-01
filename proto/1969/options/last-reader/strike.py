"""strike.py <purba> <test file>: a Ctrl-C to the whole group once the last reader reads"""
import os
import signal
import subprocess
import sys
import time

marker = "../marker-" + os.path.basename(os.getcwd())
if os.path.exists(marker):
    os.remove(marker)
run = subprocess.Popen(
    [sys.argv[1], sys.argv[2], "--random-seed", "7"],
    start_new_session=True,
    preexec_fn=lambda: signal.signal(signal.SIGINT, signal.SIG_DFL),
)
end = time.monotonic() + 20
while not os.path.exists(marker) and time.monotonic() < end:
    time.sleep(0.01)
time.sleep(0.2)
os.killpg(run.pid, signal.SIGINT)
print("exit", run.wait(30))

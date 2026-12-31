"""blocked.py <purba>: a second interrupt while nobody reads the stdout of purba."""

import os
import signal
import subprocess
import sys
import tempfile
import time

TEST = """import time


def test_hangs() -> None:
    print("x" * 300_000, flush=True)
    open("../ready", "w").close()
    while True:
        try:
            time.sleep(60)
        except KeyboardInterrupt:
            print(end="")
    assert time.time() > 0
"""

for reads in (False, True):
    with tempfile.TemporaryDirectory() as folder:
        run = os.path.join(folder, "run")
        os.mkdir(run)
        with open(os.path.join(run, "pyproject.toml"), "w") as file:
            file.write("[tool.purba]\n")
        with open(os.path.join(run, "test_h.py"), "w") as file:
            file.write(TEST)
        out, into = os.pipe()
        purba = subprocess.Popen(
            [sys.argv[1], "test_h.py"],
            cwd=run,
            stdout=into,
            stderr=subprocess.DEVNULL,
            preexec_fn=lambda: signal.signal(signal.SIGINT, signal.SIG_DFL),
        )
        os.close(into)
        while not os.path.exists(os.path.join(folder, "ready")):
            time.sleep(0.01)
        purba.send_signal(signal.SIGINT)
        time.sleep(0.2)
        start = time.monotonic()
        purba.send_signal(signal.SIGINT)
        got = 0
        if reads:
            while chunk := os.read(out, 65536):
                got += len(chunk)
        code = purba.wait(5)
        took = time.monotonic() - start
        if not reads:
            got = len(os.read(out, 1 << 20))
        os.close(out)
        print(f"{'a reader' if reads else 'nobody reads'}: exit {code} after {took:.2f} s, {got} bytes")

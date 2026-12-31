"""Tests that wait for a child of their own."""

import itertools
import os
import subprocess
import time


def test_run() -> None:
    got = subprocess.run(["sleep", "301"], check=False).returncode
    assert got == 0


def test_popen() -> None:
    got = subprocess.Popen(["sleep", "302"]).wait()
    assert got == 0


def test_popen_in_c_code() -> None:
    subprocess.Popen(["sleep", "303"])
    got = sum(itertools.repeat(1, 10**13))
    assert got == 1


def test_forks() -> None:
    pid = os.fork()
    if pid == 0:
        time.sleep(304)
        os._exit(0)
    got = os.waitpid(pid, 0)[1]
    assert got == 0

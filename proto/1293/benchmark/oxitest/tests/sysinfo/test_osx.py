"""One test of psutil's tests/test_osx.py at 9410f432, ported to oxitest.

psutil skips its macOS tests on another system with a skipif on a base class.
oxitest registers no skipif marker, so the test calls oxi.skip() first.
"""

import subprocess

import oxitest as oxi
import psutil
from psutil import MACOS


def sysctl(name: str) -> int | str:
    """A wrapper around sysctl command on POSIX (psutil's tests/__init__.py)."""
    out = subprocess.run(
        ["sysctl", name], capture_output=True, text=True, check=True
    ).stdout.rstrip("\n")
    result = out[out.find(": ") + 2 :]
    try:
        return int(result)
    except ValueError:
        return result


def test_total() -> None:
    if not MACOS:
        oxi.skip("MACOS only")
    sysctl_hwphymem = sysctl("hw.memsize")
    assert sysctl_hwphymem == psutil.memory_physical().total, "hw.memsize is the total"

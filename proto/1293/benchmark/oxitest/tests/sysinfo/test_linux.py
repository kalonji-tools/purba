"""Two tests of psutil's tests/test_linux.py at 9410f432, ported to oxitest.

psutil skips its Linux tests on another system with a skipif on a base class.
oxitest registers no skipif marker, so each test calls oxi.skip() first.
"""

import os
import re

import oxitest as oxi
import psutil
from psutil import LINUX


def test_against_sysdev_cpu_online() -> None:
    if not LINUX:
        oxi.skip("LINUX only")
    if not os.path.exists("/sys/devices/system/cpu/online"):
        oxi.skip("/sys/devices/system/cpu/online does not exist")
    with open("/sys/devices/system/cpu/online") as f:
        value = f.read().strip()
    if "-" in str(value):
        value = int(value.split("-")[1]) + 1
        assert psutil.cpu_count() == value, "cpu_count() counts the online CPUs"


def test_against_sysdev_cpu_num() -> None:
    if not LINUX:
        oxi.skip("LINUX only")
    if not os.path.exists("/sys/devices/system/cpu"):
        oxi.skip("/sys/devices/system/cpu does not exist")
    # The kernel creates a directory for every *possible* CPU, so
    # this is an upper bound: cpu_count() counts the online ones.
    ls = os.listdir("/sys/devices/system/cpu")
    count = len([x for x in ls if re.search(r"cpu\d+$", x) is not None])
    assert psutil.cpu_count() <= count, "cpu_count() is at most the possible CPUs"

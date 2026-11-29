# Copyright (c) 2009, Giampaolo Rodola'. All rights reserved.
# Use of this source code is governed by a BSD-style license that can be
# found in the LICENSE file.

"""Linux specific tests.

Two tests of psutil's tests/test_linux.py at 9410f432, with the imports they
use.
"""

import os
import re

import psutil
from psutil import LINUX

from . import PsutilTestCase
from . import skipif


@skipif(not LINUX, reason="LINUX only")
class LinuxTestCase(PsutilTestCase):
    pass


class TestCpuCountLogical(LinuxTestCase):
    @skipif(
        not os.path.exists("/sys/devices/system/cpu/online"),
        reason="/sys/devices/system/cpu/online does not exist",
    )
    def test_against_sysdev_cpu_online(self):
        with open("/sys/devices/system/cpu/online") as f:
            value = f.read().strip()
        if "-" in str(value):
            value = int(value.split('-')[1]) + 1
            assert psutil.cpu_count() == value

    @skipif(
        not os.path.exists("/sys/devices/system/cpu"),
        reason="/sys/devices/system/cpu does not exist",
    )
    def test_against_sysdev_cpu_num(self):
        # The kernel creates a directory for every *possible* CPU, so
        # this is an upper bound: cpu_count() counts the online ones.
        ls = os.listdir("/sys/devices/system/cpu")
        count = len([x for x in ls if re.search(r"cpu\d+$", x) is not None])
        assert psutil.cpu_count() <= count

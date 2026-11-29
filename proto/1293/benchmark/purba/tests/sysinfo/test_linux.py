# Copyright (c) 2009, Giampaolo Rodola'. All rights reserved.
# Use of this source code is governed by a BSD-style license that can be
# found in the LICENSE file.

"""Linux specific tests.

Port of two tests of psutil's tests/test_linux.py at 9410f432 to purba.
purba calls no method of a class, refuses an `if` before the expectations,
and takes a literal as the expected value. See NOTES.md.
"""

import os
import re

import psutil


def test_against_sysdev_cpu_online():
    with open("/sys/devices/system/cpu/online") as f:
        value = f.read().strip()
    value = int(value.split('-')[-1]) + 1
    assert psutil.cpu_count() - value == 0


def test_against_sysdev_cpu_num():
    # The kernel creates a directory for every *possible* CPU, so
    # this is an upper bound: cpu_count() counts the online ones.
    ls = os.listdir("/sys/devices/system/cpu")
    count = len([x for x in ls if re.search(r"cpu\d+$", x) is not None])
    assert count - psutil.cpu_count() >= 0

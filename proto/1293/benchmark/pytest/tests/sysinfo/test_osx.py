# Copyright (c) 2009, Giampaolo Rodola'. All rights reserved.
# Use of this source code is governed by a BSD-style license that can be
# found in the LICENSE file.

"""macOS specific tests.

One test of psutil's tests/test_osx.py at 9410f432, with the imports it uses.
"""

import psutil
from psutil import MACOS

from . import PsutilTestCase
from . import skipif
from . import sysctl


@skipif(not MACOS, reason="MACOS only")
class MacosTestCase(PsutilTestCase):
    pass


class TestMemoryPhysical(MacosTestCase):

    def test_total(self):
        sysctl_hwphymem = sysctl('hw.memsize')
        assert sysctl_hwphymem == psutil.memory_physical().total

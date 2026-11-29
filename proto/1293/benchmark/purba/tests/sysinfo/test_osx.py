# Copyright (c) 2009, Giampaolo Rodola'. All rights reserved.
# Use of this source code is governed by a BSD-style license that can be
# found in the LICENSE file.

"""macOS specific tests.

Port of one test of psutil's tests/test_osx.py at 9410f432 to purba, with
the helpers it imported from tests/__init__.py. purba loads a test file with
no parent package, so `from . import sysctl` fails; and it refuses a branch
of a helper that goes one way only. See NOTES.md.
"""

import os
import shlex
import subprocess

import psutil


def sh(cmd):
    """Run cmd in a subprocess and return its output.
    raises CalledProcessError on error.
    """
    # Tests parse the output of these commands, so decimal separators
    # and month names must not depend on the user's locale.
    env = dict(os.environ, LC_NUMERIC="C", LC_TIME="C")
    env.pop("LC_ALL", None)
    p = subprocess.run(
        shlex.split(cmd),
        capture_output=True,
        universal_newlines=True,
        env=env,
        check=True,
    )
    return p.stdout.removesuffix('\n')


def sysctl(name):
    """A wrapper around sysctl command on POSIX."""
    out = sh(f"sysctl {name}")
    result = out[out.find(": ") + 2 :]
    return int(result)


def test_total():
    sysctl_hwphymem = sysctl('hw.memsize')
    assert sysctl_hwphymem - psutil.memory_physical().total == 0

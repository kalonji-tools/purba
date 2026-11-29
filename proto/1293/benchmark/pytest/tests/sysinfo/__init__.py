# Copyright (c) 2009, Giampaolo Rodola'. All rights reserved.
# Use of this source code is governed by a BSD-style license that can be
# found in the LICENSE file.

"""The helpers of psutil's tests/__init__.py that the tests here use.

Trimmed from psutil's tests/__init__.py at 9410f432: only the names that
test_linux.py and test_osx.py of this folder import, without the branches of
other systems.
"""

import os
import shlex
import subprocess
import unittest

import pytest

skipif = pytest.mark.skipif


class PsutilTestCase(unittest.TestCase):
    """Test class providing auto-cleanup wrappers on top of process
    test utilities. All test classes should derive from this one, even
    if we use pytest.
    """


def sh(cmd):
    """Run cmd in a subprocess and return its output.
    raises RuntimeError on error.
    """
    # Tests parse the output of these commands, so decimal separators
    # and month names must not depend on the user's locale.
    env = dict(os.environ, LC_NUMERIC="C", LC_TIME="C")
    env.pop("LC_ALL", None)
    if isinstance(cmd, str):
        cmd = shlex.split(cmd)
    p = subprocess.Popen(
        cmd,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        universal_newlines=True,
        env=env,
    )
    stdout, stderr = p.communicate()
    if p.returncode != 0:
        raise RuntimeError(stdout + stderr)
    if stdout.endswith('\n'):
        stdout = stdout[:-1]
    return stdout


def sysctl(name):
    """A wrapper around sysctl command on POSIX."""
    out = sh(f"sysctl {name}")
    result = out[out.find(": ") + 2 :]
    try:
        return int(result)
    except ValueError:
        return result

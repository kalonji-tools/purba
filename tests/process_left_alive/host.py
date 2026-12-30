"""Runs purba beside a child of its own, and goes on, as a program that calls purba can."""

import subprocess
import sys

import purba
from daemons import start, stop

CHILD = subprocess.Popen(["sh", "-c", "exit 3"])
sys.argv = ["purba", "test_daemon.py"]
purba._main()
print("the child of the program gave", CHILD.wait(), flush=True)
print("the pid of its daemon went away:", stop(start()), flush=True)

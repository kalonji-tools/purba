import os
import subprocess
import sys


def test_passes() -> None:
    print("HIDDEN of a pass")
    got = 1
    assert got == 1


def test_fails() -> None:
    print("to stdout first")
    print("to stderr second", file=sys.stderr)
    print("to stdout third")
    subprocess.run(["sh", "-c", "echo from a child"], check=True)
    got = 1
    assert got == 2


# purba: known_failure[the shop rounds down]
def test_known_failure() -> None:
    print("HIDDEN of a known failure")
    got = 1
    assert got == 2


def test_raises() -> None:
    print("before the raise")
    raise ValueError("no")


def test_states_nothing() -> None:
    print("before the end")


# purba prints a notice of the private name, and the text comes after it.
def test_dies() -> None:
    print("before the exit")
    os._exit(3)

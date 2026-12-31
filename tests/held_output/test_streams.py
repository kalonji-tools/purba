import subprocess
import sys


def test_no_stream_is_a_terminal() -> None:
    assert not sys.stdin.isatty()
    assert not sys.stdout.isatty()
    assert not sys.stderr.isatty()


def test_stdin_is_empty() -> None:
    got = sys.stdin.read()
    child = subprocess.check_output(["cat"], text=True)
    assert got == ""
    assert child == ""

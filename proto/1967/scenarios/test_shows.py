"""Which outcome shows the text of its case."""

import subprocess
import sys
import threading


def test_passes_and_writes() -> None:
    print("HIDDEN of a pass")
    got = 1
    assert got == 1


def test_fails_and_writes() -> None:
    print("to stdout first")
    print("to stderr second", file=sys.stderr)
    print("to stdout third")
    subprocess.run(["sh", "-c", "echo from a child"], check=True)
    got = 1
    assert got == 2


def test_raises_and_leaves_a_colour_on() -> None:
    print("\x1b[31mred, with no newline", end="")
    raise ValueError("no")


def test_writes_carriage_returns() -> None:
    print("row 1\rrow 2\rrow 3")
    print()
    print("after an empty line")
    got = 1
    assert got == 2


# purba: known_failure[the shop rounds down]
def test_known_failure() -> None:
    print("HIDDEN of a known failure")
    got = 1
    assert got == 2


def test_passes_beside_an_error_of_a_thread() -> None:
    def work() -> None:
        raise OSError("disk full")

    print("before the thread")
    thread = threading.Thread(target=work, name="worker")
    thread.start()
    thread.join()
    got = 1
    assert got == 1


def test_passes_and_cpython_warns_of_a_source() -> None:
    print("before the compile")
    compile("1 is 1", "made.py", "eval")
    got = 1
    assert got == 1


def test_reads_an_empty_stdin() -> None:
    got = sys.stdin.read()
    assert got == ""
    assert not sys.stdin.isatty()
    assert not sys.stdout.isatty()
    assert not sys.stderr.isatty()


def test_reads_twice() -> None:
    def loud() -> int:
        print("ONCE")
        return 1

    assert loud() == 1
    assert loud() == 1
    assert loud() == 2


def test_dies() -> None:
    import os

    print("before the end", flush=True)
    os._exit(3)

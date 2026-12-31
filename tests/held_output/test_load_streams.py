import sys

TERMINALS = [stream.isatty() for stream in (sys.stdin, sys.stdout, sys.stderr)]
# A read of a terminal waits for a line.
LINE = "" if TERMINALS[0] else sys.stdin.read()


def test_no_stream_is_a_terminal() -> None:
    got = TERMINALS
    assert got == [False, False, False]


def test_stdin_is_empty() -> None:
    got = LINE
    assert got == ""

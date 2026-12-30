import os
import socket

from folders import count, own

# Each act counts its runs. The case runs it once, and so does each replay.


def test_a_file() -> None:
    count("file")
    row = own() / "row"
    row.write_text("1")
    assert row.read_text() == "1"
    assert row.exists() is True


def test_a_hard_link() -> None:
    count("hard_link")
    row = own() / "row"
    row.write_text("1")
    os.link(row, own() / "second")
    assert row.read_text() == "1"
    assert row.exists() is True


# A copy of a file with a hole fills the hole. APFS makes one of 16 MiB or more:
# https://github.com/libarchive/libarchive/blob/2d3a8539/libarchive/test/test_sparse_basic.c#L75
def test_a_hole() -> None:
    count("hole")
    row = own() / "row"
    with row.open("wb") as file:
        file.truncate(64 << 20)
    assert row.stat().st_size == 67_108_864
    assert row.exists() is True


def test_a_pipe() -> None:
    count("pipe")
    pipe = own() / "pipe"
    os.mkfifo(pipe)
    assert pipe.is_fifo() is True
    assert pipe.exists() is True


# The path of a socket has a limit of 104 bytes on macOS, so the bind takes a short one:
# https://github.com/apple-oss-distributions/xnu/blob/ac9718fb/bsd/sys/un.h#L79
def test_a_socket() -> None:
    count("socket")
    os.chdir(own())
    with socket.socket(socket.AF_UNIX) as server:
        server.bind("s")
    here = own() / "s"
    assert here.is_socket() is True
    assert here.exists() is True

import socket
import subprocess
import sys
import time
from collections.abc import Iterator
from contextlib import contextmanager

from again import replays

SERVE = "import http.server as h; h.HTTPServer(('127.0.0.1', 8791), h.SimpleHTTPRequestHandler).serve_forever()"


@contextmanager
def server() -> Iterator[int]:
    process = subprocess.Popen([sys.executable, "-c", SERVE], stderr=subprocess.DEVNULL)
    try:
        for _ in range(200):
            with socket.socket() as probe:
                if probe.connect_ex(("127.0.0.1", 8791)) == 0:
                    break
            time.sleep(0.02)
        yield process.pid
    finally:
        process.kill()
        process.wait()


def port_is_free() -> bool:
    with socket.socket() as probe:
        return probe.connect_ex(("127.0.0.1", 8791)) != 0


def test_a_with_stops_its_server() -> None:
    replays()
    with server() as pid:
        assert pid > 1
        assert pid > 0


def test_the_port_is_free() -> None:
    got = port_is_free()
    assert got is True

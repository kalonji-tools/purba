import socket
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from again import replayed, start


# The process holds the port for as long as it lives.
@contextmanager
def server() -> Iterator[int]:
    with socket.create_server(("127.0.0.1", 0)) as listening:
        port = listening.getsockname()[1]
        process = start(listening.fileno())
    with Path("../ports").open("a") as ports:
        ports.write(f"{port}\n")
    try:
        yield port
    finally:
        process.kill()
        process.wait()


# Raises while a process holds the port.
def take(port: str) -> str:
    with socket.create_server(("127.0.0.1", int(port))):
        return "taken"


def test_stops_its_server() -> None:
    replayed()
    with server() as port:
        assert port > 0
        assert port < 65536


def test_takes_the_port_of_each_run() -> None:
    ports = Path("../ports").read_text().split()
    got = [take(port) for port in ports]
    assert got == ["taken", "taken"]

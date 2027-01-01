import dataclasses
import http.server
import os
import threading
import urllib.request

from purba import Fingerprints, Shared, use


@dataclasses.dataclass(frozen=True)
class Address:
    host: str
    port: int


class Answers(http.server.BaseHTTPRequestHandler):
    def do_GET(self) -> None:
        self.send_response(200)
        self.end_headers()
        self.wfile.write(b"up")

    def log_message(self, format: str, *args: object) -> None:
        pass


# A server in a thread of the process of the stock. It answers while purba asks nothing.
class Server(Shared[Address], Fingerprints[Address]):
    def start(self) -> Address:
        self.server = http.server.HTTPServer(("127.0.0.1", 0), Answers)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        return Address("127.0.0.1", self.server.server_port)

    def stop(self, value: Address, /) -> None:
        self.server.shutdown()
        self.server.server_close()

    def fingerprint(self, value: Address, /) -> object:
        return value


def group() -> int:
    return os.getpgid(0)


# Each fixture below a shared stock runs in the process of the stock.
class Process(Shared[dict[str, int]], Fingerprints[dict[str, int]]):
    def __init__(self, below: int = use(group)) -> None:
        self.below = below

    def start(self) -> dict[str, int]:
        os.environ["STARTED"] = "yes"
        breakpoint()
        return {"pid": os.getpid(), "group": group(), "below": self.below}

    def stop(self, value: dict[str, int], /) -> None:
        pass

    def fingerprint(self, value: dict[str, int], /) -> object:
        return 0


def test_server(address: Address = use(Server)) -> None:
    url = f"http://{address.host}:{address.port}"
    with urllib.request.urlopen(url, timeout=5) as reply:
        got = (isinstance(address, Address), reply.read())
    assert got == (True, b"up")


def test_process(ids: dict[str, int] = use(Process)) -> None:
    pid = ids["pid"]
    got = (ids["group"] == pid, ids["below"] == pid, pid == os.getpid(), group() == pid)
    assert got == (True, True, False, False)


# A case gets a copy, so what it changes in the value reaches no other case.
def test_copy(ids: dict[str, int] = use(Process)) -> None:
    ids.clear()
    got = len(ids)
    assert got == 0


def test_environment(ids: dict[str, int] = use(Process)) -> None:
    got = (len(ids), os.environ.get("STARTED"))
    assert got == (3, None)

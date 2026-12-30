import threading

from processes import leave
from purba import use


# With a thread alive, purba replays the case to read a later expectation alone.
def server() -> int:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    leave("sleep", "20")
    return 8001


def test_differs(port: int = use(server)) -> None:
    ports = [port]
    assert ports.pop() == 8001
    assert len(ports) == 0

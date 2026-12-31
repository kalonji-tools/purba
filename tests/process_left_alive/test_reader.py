import subprocess
import threading

from processes import LEFT, keep
from purba import use


def server() -> int:
    process = subprocess.Popen(["sleep", "20"], stdout=subprocess.PIPE)
    LEFT.append(process)
    keep(process.pid)
    threading.Thread(target=process.stdout.read).start()
    return 8001


def test_takes(port: int = use(server)) -> None:
    got = port + 1
    assert got == 8002
    assert got > 8000

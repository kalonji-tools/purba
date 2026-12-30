import multiprocessing
import time

from processes import LEFT, keep
from purba import use


def worker() -> int:
    process = multiprocessing.get_context("fork").Process(target=time.sleep, args=(20,))
    process.start()
    LEFT.append(process)
    keep(process.pid)
    return 8001


def test_takes(port: int = use(worker)) -> None:
    got = port + 1
    assert got == 8002

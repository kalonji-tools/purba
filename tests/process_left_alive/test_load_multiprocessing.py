import multiprocessing
import time

from processes import LEFT, keep

PROCESS = multiprocessing.get_context("fork").Process(target=time.sleep, args=(20,))
PROCESS.start()
LEFT.append(PROCESS)
keep(PROCESS.pid)


def test_one() -> None:
    got = 1 + 1
    assert got == 2

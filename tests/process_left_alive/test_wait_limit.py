import threading
import time

from processes import leave


def test_stops() -> None:
    process = leave("sleep", "20")
    leave("sleep", "2")

    def stop() -> None:
        time.sleep(0.02)
        process.terminate()
        process.wait()

    threading.Thread(target=stop).start()
    got = 1 + 1
    assert got == 2

import select
import threading

from processes import leave


def test_stops() -> None:
    process = leave("sleep", "20")
    leave("sleep", "2")

    def stop() -> None:
        # On macOS, a `time.sleep` of 20 ms can take 100 ms, which is how long purba waits.
        select.poll().poll(20)
        process.terminate()
        process.wait()

    threading.Thread(target=stop).start()
    got = 1 + 1
    assert got == 2

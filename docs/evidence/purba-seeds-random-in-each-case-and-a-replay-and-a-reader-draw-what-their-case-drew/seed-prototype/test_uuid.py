import threading
import uuid


# A thread alive at the first expectation makes a replay read the second one.
def test_uuid() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = uuid.uuid4().int % 2
    assert got != -1
    assert got == 0

import threading
from pathlib import Path

threading.Thread(target=threading.Event().wait, daemon=True).start()
if Path('../ran').exists():
    raise ValueError('the second load')


def test_one() -> None:
    Path('../ran').touch()
    assert 1 == 1
    assert 2 == 2

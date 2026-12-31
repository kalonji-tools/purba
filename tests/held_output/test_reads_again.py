import threading


def loud(what: str) -> int:
    print(what)
    return 1


def test_reads_alone() -> None:
    assert loud("first") == 1
    assert loud("second") == 1
    assert loud("third") == 2


def test_replays() -> None:
    # A thread alive at the first expectation makes a replay read each later one.
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    print("the act")
    assert loud("first") == 1
    assert loud("second") == 2

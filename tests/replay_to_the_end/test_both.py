from again import count, replayed, start

LEFT = []


def leave() -> int:
    LEFT.append(start())
    return LEFT[-1].pid


def test_each_run_leaves_one() -> None:
    count("both")
    replayed()
    pid = leave()
    assert pid > 0
    assert pid > 1
    assert pid > 2


# purba: suppress[process-left-alive] the daemon ends by itself
def test_says_why() -> None:
    count("suppressed")
    replayed()
    pid = leave()
    assert pid > 0
    assert pid > 1
    assert pid > 2

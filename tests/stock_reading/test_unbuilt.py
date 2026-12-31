from purba import use
from stocks import Link, Links, hold, runs


# Its raise stops the build of the replay, which holds a link by then.
def once() -> int:
    run = runs("built")
    if run > 1:
        raise ValueError("built already")
    return run


def test_a_replay_that_stops(link: Link = use(Links), run: int = use(once)) -> None:
    hold()
    name = type(link).__name__
    assert name == "Link"
    assert run + 1 == 2

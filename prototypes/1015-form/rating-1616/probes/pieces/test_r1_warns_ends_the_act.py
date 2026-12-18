from cases import warns
from library import shout

# R1: a line of the act after a `warns` is refused


def test_line_after_warns():
    seen = []
    with warns(UserWarning, match="loud"):
        got = shout("loud")
    seen.append(got)
    assert seen == [1]

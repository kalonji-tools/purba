from hypothesis import given, settings
from hypothesis import strategies as st
from say import hold, say


def test_hypothesis() -> None:
    hold()
    examples = []

    @settings(max_examples=5, database=None, deadline=None)
    @given(st.integers(0, 10**9))
    def check(number):
        examples.append(number)

    check()
    got = say("Hypothesis", "its examples", examples)
    assert got != []
    assert got != [1]

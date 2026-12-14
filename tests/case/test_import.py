import purba
from purba import case as given


def test_join(name: str, want: str) -> None:
    got = name.upper()
    assert got == want


dotted = purba.case(test_join, name="dot", want="DOT")
aliased = given(test_join, name="alias", want="ALIAS")

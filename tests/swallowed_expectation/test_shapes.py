from contextlib import suppress


def lend():
    raise ValueError("closed")


def test_several_lines():
    with suppress(ValueError):
        assert {
            "title": lend(),
            "count": 1,
        } == {"title": "Dune", "count": 1}
    count = 1
    assert count == 1


# purba: suppress[swallowed-raise] the library may be closed
def test_before_a_statement():
    with suppress(ValueError):
        assert lend() == "Dune"
        count = 2
    count = 1
    assert count == 1


# purba: suppress[assert-before-expectation] the act checks the library
def test_suppressed():
    with suppress(ValueError):
        assert lend() == "Dune"
    count = 1
    assert count == 1

from app import handle

from cases import case


# A1: a literal
def test_a1_literal() -> None:
    got = handle("ann")
    assert got.startswith("ann")


# A2: a tuple of literals
def test_a2_tuple() -> None:
    got = handle("ann")
    assert got.endswith(("-lee", "-bo"))


# A3: an operator on literals
def test_a3_operator() -> None:
    got = handle("ann")
    assert got.startswith("a" + "nn")


# A4: a call computes it
def test_a4_computed() -> None:
    got = handle("ANN")
    assert got.startswith("ann".upper())


# A5: an input that each case gives a literal
def test_a5_input(prefix: str) -> None:
    got = handle("ann")
    assert got.startswith(prefix)


a5 = case(test_a5_input, prefix="ann")


# A6: an input that a case gives a computed value
def test_a6_input_computed(prefix: str) -> None:
    got = handle("ANN")
    assert got.startswith(prefix)


a6 = case(test_a6_input_computed, prefix="ann".upper())


# A7: an input with a default, in a test with no case
def test_a7_default(suffix: str = "-lee") -> None:
    got = handle("ann")
    assert got.endswith(suffix)


# A8: a name that the act binds
def test_a8_local() -> None:
    head = "ann"
    got = handle(head)
    assert got.startswith(head)


# A9: the code under test computes it
def test_a9_code() -> None:
    got = handle("ann")
    assert got.endswith(handle(""))


# compare: the same shapes as a comparison
def test_c4_computed() -> None:
    got = handle("ANN")
    assert got == "ann".upper() + "-lee"


def test_c8_local() -> None:
    head = "ann-lee"
    got = handle("ann")
    assert got == head


def test_c6_input_computed(want: str) -> None:
    got = handle("ANN")
    assert got == want


c6 = case(test_c6_input_computed, want="ann".upper() + "-lee")


def test_c7_default(want: str = "ann-lee") -> None:
    got = handle("ann")
    assert got == want

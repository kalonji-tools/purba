from purba import case


def test_lend(member: str, library: str) -> None:
    got = member + library
    assert got == "catdune"


table = {"member": "cat", "library": "dune"}

good = case(test_lend, member="cat", library="dune")
few = case(test_lend, member="cat")
pos = case(test_lend, "cat", "emma")
one = case(test_lend, "kit", library="dune")
wide = case(test_lend, **table)
star = case(test_lend, *("cat", "dune"))
typo = case(test_lend, membr="cat", library="dune")


# purba passes nothing to **extra, so a key that only it would take is no input.
def test_kw(n: int, **extra: int) -> None:
    got = n
    assert got == 1


loose = case(test_kw, n=1, more=2)
# Its third value by position fills no input of test_lend.
extra = case(test_lend, "a", "b", "c")

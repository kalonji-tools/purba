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
# Its name, its case(…) and each key sit on lines of their own.
wrapped = (
    case(
        test_lend,
        member="cat",
        shelf=3,
    )
)
spread = case(
    test_lend,
    member="cat",
    **{"library": "dune"},
)
given = case(test_lend, member="cat", library="dune", membr="dog")


def test_none() -> None:
    got = 1
    assert got == 1


def test_rest(**extra: int) -> None:
    got = 1
    assert got == 1


nothing = case(test_none, x=1)
rest = case(test_rest, x=1)


def test_args(*args: int) -> None:
    got = 1
    assert got == 1


def test_both(*args: int, **extra: int) -> None:
    got = 1
    assert got == 1


values = (1,)

unpacked = case(test_none, **table)
starred = case(test_none, *values)
mixed = case(test_none, *values, **table)
rest_unpacked = case(test_rest, **table)
args_starred = case(test_args, *values)
both_unpacked = case(test_both, **table)
both_starred = case(test_both, *values)
kw_unpacked = case(test_kw, **table)
literal = case(
    test_none,
    **{
        "x": 1,
        "y": 2,
    },
)
more = {"z": 3}
twice = case(test_none, **table, **more)
args_key = case(test_args, x=1)
both_key = case(test_both, x=1)
two_keys = case(test_rest, x=1, y=2)
star_key = case(test_args, *values, x=1)

import pathlib


def note(name: str) -> int:
    with (pathlib.Path(__file__).parent / "seen").open("a") as seen:
        seen.write(name + "\n")
    return 1


def test_stops() -> None:
    got = note("stops")
    breakpoint()
    assert got == 1


def test_two() -> None:
    got = note("two")
    assert got == 1


def test_three() -> None:
    got = note("three")
    assert got == 1


def test_four() -> None:
    got = note("four")
    assert got == 1


def test_five() -> None:
    got = note("five")
    assert got == 2

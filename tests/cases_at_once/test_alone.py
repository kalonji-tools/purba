from pathlib import Path

from own import log, meets, runs
from purba import Checkpoints, Fingerprints, Samples, Shared, case, use

ROWS: list[int] = []


class Rows(Checkpoints[list[int], int], Fingerprints[list[int]]):
    def open(self) -> list[int]:
        return ROWS

    def checkpoint(self, value: list[int], /) -> int:
        return len(value)

    def restore(self, value: list[int], mark: int, /) -> None:
        del value[mark:]

    def fingerprint(self, value: list[int], /) -> object:
        return list(value)


class Name(Samples[str], Fingerprints[str]):
    def sample(self) -> str:
        return "a name"

    def discard(self, value: str, /) -> None:
        pass

    def fingerprint(self, value: str, /) -> object:
        return value


class Folder(Shared[str], Fingerprints[str]):
    def start(self) -> str:
        return "a folder"

    def stop(self, value: str, /) -> None:
        pass

    def fingerprint(self, value: str, /) -> object:
        return value


class Page(Samples[str], Fingerprints[str]):
    def sample(self, name: str = use(Name)) -> str:
        return f"a page of {name}"

    def discard(self, value: str, /) -> None:
        pass

    def fingerprint(self, value: str, /) -> object:
        return value


def count(rows: list[int] = use(Rows)) -> int:
    return len(rows)


def twice(counted: int = use(count)) -> int:
    return 2 * counted


# It logs each call, and one case takes it.
def plain() -> int:
    log("plain")
    return 0


def page(name: object = use(plain)) -> str:
    return f"a page of {name}"


# The two cases of a pair run side by side. Each case that runs alone stands next to one that
# would run beside it.
def test_pair_1_a() -> None:
    assert meets("1a", "1b") == "1a"


def test_pair_1_b(number: int = use(plain)) -> None:
    assert meets("1b", "1a") == "1b"


def test_checkpoints(rows: list[int] = use(Rows)) -> None:
    assert runs("checkpoints") == "checkpoints"


def test_pair_2_a() -> None:
    assert meets("2a", "2b") == "2a"


def test_pair_2_b() -> None:
    assert meets("2b", "2a") == "2b"


def test_samples(name: str = use(Name)) -> None:
    assert runs("samples") == "samples"


def test_plain_1() -> None:
    assert runs("plain 1") == "plain 1"


def test_shared(folder: str = use(Folder)) -> None:
    assert runs("shared") == "shared"


def test_plain_2() -> None:
    assert runs("plain 2") == "plain 2"


def test_of_a_stock(page: str = use(Page)) -> None:
    assert runs("of a stock") == "of a stock"


def test_plain_3() -> None:
    assert runs("plain 3") == "plain 3"


def test_of_a_fixture(number: int = use(twice)) -> None:
    assert runs("of a fixture") == "of a fixture"


def test_plain_4() -> None:
    assert runs("plain 4") == "plain 4"


# purba: suppress[file-changed-in-tree] a later run reads the file
def test_suppressed() -> None:
    Path("made.txt").write_text("of this run")
    assert runs("suppressed") == "suppressed"


def test_pair_3_a() -> None:
    assert meets("3a", "3b") == "3a"


def test_cased(name: str, other: str, rows: object) -> None:
    assert meets(name, other) == name


plain_value = case(test_cased, name="3b", other="3a", rows=0)
stock_value = case(test_cased, name="cased", other="3a", rows=use(Rows))
nested_value = case(
    test_cased, name="nested", other="3a", rows=use(page, name=use(Name))
)


def test_plain_5() -> None:
    assert runs("plain 5") == "plain 5"

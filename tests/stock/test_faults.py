from collections.abc import Iterator

from purba import Checkpoints, Fingerprints, Samples, use


class BothBases(Samples[int], Checkpoints[int, int], Fingerprints[int]):
    def sample(self) -> int:
        return 1

    def discard(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


class Printless(Samples[int]):
    def sample(self) -> int:
        return 1

    def discard(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


class Misspelled(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        return 1

    def discad(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


class Ported(Samples[int], Fingerprints[int]):
    def sample(self) -> Iterator[int]:
        value = 1
        yield value
        print("undone")

    def fingerprint(self, value: int, /) -> object:
        return value


class PrintlessMisspelled(Samples[int]):
    def sample(self) -> int:
        return 1

    def discad(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


class Odd:
    def __getattr__(self, name: str) -> object:
        raise LookupError("odd")


class Opaque(Samples[int]):
    sample = Odd()

    async def discard(self, value: int, /) -> None:
        pass


def test_both_bases(n: int = use(BothBases)) -> None:
    got = n
    assert got == 1


def test_printless(n: int = use(Printless)) -> None:
    got = n
    assert got == 1


def test_misspelled(n: int = use(Misspelled)) -> None:
    got = n
    assert got == 1


def test_ported(n: int = use(Ported)) -> None:
    got = n
    assert got == 1


def test_printless_misspelled(n: int = use(PrintlessMisspelled)) -> None:
    got = n
    assert got == 1


def test_opaque(n: int = use(Opaque)) -> None:
    got = n
    assert got == 1


class TwoLacked(Checkpoints[int, int], Fingerprints[int]):
    def open(self) -> int:
        return 1

    def fingerprint(self, value: int, /) -> object:
        return value


class TwoKinds(Samples[int], Fingerprints[int]):
    def sample(self) -> Iterator[int]:
        yield 1

    async def discard(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


def yielded() -> Iterator[int]:
    yield 1


class Checkpointed(Samples[int], Checkpoints[int, int], Fingerprints[int]):
    def open(self) -> int:
        return 1

    def checkpoint(self, value: int, /) -> int:
        return 0

    def restore(self, value: int, mark: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


class Methodless(Samples[int], Checkpoints[int, int], Fingerprints[int]):
    def fingerprint(self, value: int, /) -> object:
        return value


class PrintOnly(Fingerprints[int]):
    pass


def test_two_lacked(n: int = use(TwoLacked)) -> None:
    got = n
    assert got == 1


def test_two_kinds(n: int = use(TwoKinds)) -> None:
    got = n
    assert got == 1


def test_after_a_fault(
    n: int = use(yielded), m: int = use(PrintlessMisspelled)
) -> None:
    got = n + m
    assert got == 2


def test_checkpointed(n: int = use(Checkpointed)) -> None:
    got = n
    assert got == 1


def test_methodless(n: int = use(Methodless)) -> None:
    got = n
    assert got == 1


def test_print_only(n: int = use(PrintOnly)) -> None:
    got = n
    assert got == 1


class Carded(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        return 1

    def card(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


class Twice(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        return 1

    def discad(self, value: int, /) -> None:
        pass

    def discord(self, value: int, /) -> None:
        pass

    def fingerprint(self, value: int, /) -> object:
        return value


def test_carded(n: int = use(Carded)) -> None:
    got = n
    assert got == 1


def test_twice(n: int = use(Twice)) -> None:
    got = n
    assert got == 1

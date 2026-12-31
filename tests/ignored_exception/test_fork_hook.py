import os
from typing import Never

from purba import skip_if, use


def late() -> None:
    raise RuntimeError("of the hook")


os.register_at_fork(after_in_child=late)


def stops() -> Never:
    raise LookupError("ink")


def test_passes() -> None:
    got = 1
    assert got == 1


@skip_if(os.name == "posix", "not here")
def test_skipped() -> None:
    got = 1
    assert got == 1


def test_not_built(got: int = use(stops)) -> None:
    assert got == 1

import asyncio

from own import runs

# The loop holds file descriptors.
LOOP = asyncio.new_event_loop()


def test_one() -> None:
    assert runs("one") == "one"


def test_two() -> None:
    assert runs("two") == "two"

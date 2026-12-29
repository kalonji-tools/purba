from contextlib import contextmanager, suppress

LOST = KeyError("lost")


@contextmanager
def shelf():
    try:
        yield
    finally:
        raise KeyError("cleanup")


class Single:
    def __enter__(self):
        return self

    def __exit__(self, *raised):
        raise LOST


def lose():
    raise LOST


def test_the_act():
    count = 1
    with suppress(KeyError):
        with shelf():
            count = 2
    assert count == 2


def test_two_items():
    count = 1
    with suppress(KeyError), shelf():
        assert count == 1


def test_a_with_between():
    count = 1
    with suppress(KeyError):
        with suppress(ValueError):
            with shelf():
                assert count == 1


def test_two_cleanups():
    count = 1
    with suppress(KeyError):
        with shelf():
            with shelf():
                count = 2
    assert count == 2


def test_items_on_lines():
    count = 1
    with (
        suppress(KeyError),
        shelf(),
        shelf(),
    ):
        count = 2
    assert count == 2


def test_raised_again():
    count = 1
    with suppress(KeyError):
        try:
            with shelf():
                count = 2
        except KeyError as err:
            count = 3
            raise err
    assert count == 3


def test_one_raise_twice():
    count = 0
    try:
        with Single():
            count += 1
    except KeyError:
        count += 1
    with suppress(KeyError):
        count += 1
        lose()
    assert count == 3

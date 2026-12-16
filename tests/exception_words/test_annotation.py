from purba import use


class Count:
    pass


def counted() -> type:
    try:
        return Counts
    except NameError as error:
        error.add_note("an annotation counts")
        raise


def size() -> counted():
    return Count()


def test_size(n: Count = use(size)) -> None:
    got = n
    assert got == 1

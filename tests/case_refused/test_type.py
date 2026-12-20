from purba import case


def test_kind(kind: type) -> None:
    got = len("ann")
    assert isinstance(got, kind)


computed = case(test_kind, kind=type(3))
tupled = case(test_kind, kind=(int, str))
named = case(test_kind, kind=int)


def test_prefix(prefix: str) -> None:
    got = "ann-lee"
    assert got.startswith(prefix)


upper = case(test_prefix, prefix="ann".upper())


# purba: suppress[default-with-cases] the default shows the usual class
def test_left_out(n: int, kind: type = int) -> None:
    got = n
    assert isinstance(got, kind)


left = case(test_left_out, n=1)

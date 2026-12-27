from lazily import failing_then_warn, lazy, lazy_then_warn, threaded_then_warn


def test_lazy_loader_in_one_statement() -> None:
    got = lazy_then_warn()
    assert got == 1


def test_lazy_loader_one_line_before() -> None:
    hides = lazy("hides")
    first = hides.__doc__
    got = hides.noisy()
    assert got == 1


def test_import_in_a_thread() -> None:
    got = threaded_then_warn()
    assert got == 1


def test_import_that_raises() -> None:
    got = failing_then_warn()
    assert got == 1

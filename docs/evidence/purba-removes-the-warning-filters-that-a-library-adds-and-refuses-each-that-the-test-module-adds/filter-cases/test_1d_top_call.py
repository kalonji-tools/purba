import hides

VALUE = hides.noisy()


def test_value() -> None:
    assert VALUE == 1

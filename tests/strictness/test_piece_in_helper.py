from purba import raises


def expect_invalid():
    with raises(ValueError, match="invalid"):
        int("x")


def test_refused():
    expect_invalid()
    total = 1
    assert total == 1

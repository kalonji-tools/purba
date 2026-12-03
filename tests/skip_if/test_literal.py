import purba


@purba.skip_if(True, "off")
def test_off():
    assert 1 == 1


def test_add():
    assert 1 + 1 == 2

from library import shout

# U3: a warning as the file loads

LOUD = shout("as the file loads")


def test_after_load():
    got = LOUD + 1
    assert got == 2

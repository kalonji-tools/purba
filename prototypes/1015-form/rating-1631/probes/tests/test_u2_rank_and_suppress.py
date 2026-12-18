from library import Closed, shout

# U2: its rank among the other lines, and a suppression


def test_with_a_failed_check():
    got = shout("loud")
    assert got == 2


def test_with_a_raise():
    shout("loud")
    raise Closed("the library is closed")


# purba: suppress[unexpected-warning] the library warns on every call, and the test checks its value
def test_suppressed():
    got = shout("loud")
    assert got == 1


# purba: suppress[unexpected-warning] nothing warns here
def test_suppresses_nothing():
    got = 1 + 1
    assert got == 2


# purba: suppress[unexpected-warning]
def test_no_reason():
    got = shout("loud")
    assert got == 1

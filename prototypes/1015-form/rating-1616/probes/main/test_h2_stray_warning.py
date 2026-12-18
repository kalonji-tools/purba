from library import shout

# H2: a warning that the test does not expect


def test_stray_user_warning():
    got = shout("loud")
    assert got == 1


def test_stray_deprecation_warning():
    got = shout("old", DeprecationWarning)
    assert got == 1

# purba: suppress-module[not-one-comparison] the module once checked subsets


# purba: suppress[not-one-comparison] the test once checked a subset
def test_kept():
    value = int("3")
    assert value == 3


# purba: suppress[not-one-comparison] the first def once checked a subset
def test_twice():
    value = int("4")
    assert value == 4


# purba: suppress[not-one-comparison] the second def once checked a subset
def test_twice():
    value = int("4")
    assert value == 4

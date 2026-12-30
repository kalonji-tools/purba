import os


# purba: suppress[not-repeatable] this case shows the departure
def test_suppressed():
    shelf = ["Emma"]
    os.register_at_fork(after_in_child=shelf.clear)
    assert len(shelf) < 2
    assert shelf == ["Emma"]

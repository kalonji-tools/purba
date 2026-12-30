import os


# A fork that reads an expectation alone clears the shelf, and no other run does.
def test_refused():
    shelf = ["Emma"]
    os.register_at_fork(after_in_child=shelf.clear)
    assert len(shelf) < 2
    assert shelf == ["Emma"]

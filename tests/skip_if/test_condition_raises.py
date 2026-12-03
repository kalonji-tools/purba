import os

import purba


@purba.skip_if(len(os.sep) / 0 == 0, "never")
def test_pipe():
    assert 1 == 1


def test_add():
    assert 1 + 1 == 2

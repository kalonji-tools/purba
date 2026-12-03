import os

import purba


@purba.skip_if(os.name == "posix", None)
def test_pipe():
    assert 1 == 1


def test_add():
    assert 1 + 1 == 2

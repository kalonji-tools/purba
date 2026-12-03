import os

import purba


@purba.skip_if(os.name == "posix", " \t\x1c")
def test_pipe():
    assert 1 == 1

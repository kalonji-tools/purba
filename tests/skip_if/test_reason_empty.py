import os

import purba


@purba.skip_if(os.name == "posix", "")
def test_pipe():
    assert 1 == 1

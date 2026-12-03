import os

import purba


@purba.skip_if(os.name == "posix", reason="needs a POSIX pipe")
def test_pipe():
    assert 1 == 1

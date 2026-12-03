import os

import purba


@purba.skip_if(os.environ.get("PURBA_NO_SUCH_VARIABLE"), "not on CI")
def test_pipe():
    assert 1 == 1

import os

import purba


@purba.skip_if(os.environ.get("PURBA_FLAG", "0"), "not on CI")
def test_pipe():
    assert 1 == 1

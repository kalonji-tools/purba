import os

import purba
from purba import skip_if


@purba.skip_if(os.name == "posix", "needs a POSIX pipe")
def test_pipe():
    assert 1 == 1


@skip_if(os.name != "posix", "needs a POSIX path")
def test_path():
    assert os.sep == "/"

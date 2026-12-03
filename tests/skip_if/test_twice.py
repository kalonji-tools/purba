import os

import purba


@purba.skip_if(os.name == "posix", "the top one")
@purba.skip_if(os.name == "posix", "the bottom one")
def test_both_hold():
    assert 1 == 1


@purba.skip_if(os.name != "posix", "the top one")
@purba.skip_if(os.name == "posix", "the bottom one")
def test_bottom_holds():
    assert 1 == 1

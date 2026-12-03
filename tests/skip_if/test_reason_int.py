import purba


@purba.skip_if(len("posix") == 5, 1)
def test_pipe():
    assert 1 == 1

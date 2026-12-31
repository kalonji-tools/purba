from own import runs_c_code


def test_runs_c_code() -> None:
    assert runs_c_code() == 1

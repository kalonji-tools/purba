import host


def test_runs_a_stop() -> None:
    breakpoint()
    code = host.runs("test_twice.py")
    breakpoint()
    assert code == 0

print("the module before its stop")
breakpoint()
print("the module after its stop")


def test_of_the_load() -> None:
    print("the test before its stop")
    breakpoint()
    assert 1 == 1


def test_that_stops_nowhere() -> None:
    assert 1 == 2

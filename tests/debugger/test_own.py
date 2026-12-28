import own


def test_hook() -> None:
    own.hook()
    got = own.three()
    assert got == 3
    assert breakpoint() == "hooked"


def test_puts_back() -> None:
    own.put_back()
    got = own.three()
    assert got == 3
    assert own.held() == "back"


def test_hook_by_name() -> None:
    own.hook_by_name()
    got = own.three()
    assert got == 3
    assert breakpoint() == "called"


def test_child() -> None:
    got = own.three()
    assert got == 3
    assert own.child() == "debugger.stop"


def test_tracer() -> None:
    own.trace()
    got = own.three()
    assert got == 3
    assert own.tracer() == "traced"


def test_hides() -> None:
    own.hide()
    got = own.three()
    assert got == 3

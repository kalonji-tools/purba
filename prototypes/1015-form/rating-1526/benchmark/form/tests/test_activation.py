"""Port of loguru's tests/test_activation.py, with the fixtures it takes from loguru's
tests/conftest.py (MIT, Delgan/loguru@28349be)."""

from typing import Any

import loguru
from cases import before, case, raises, use
from loguru import logger


def reset_logger() -> None:
    """The autouse fixture of conftest.py: the process ends after a case, so only the reset before
    it is kept."""
    loguru.logger.remove()
    loguru.logger.__init__(
        loguru._logger.Core(), None, 0, False, False, False, False, True, [], {}
    )
    loguru._logger.context.set({})


def writer() -> Any:
    def w(message):
        w.written.append(message)

    w.written = []
    w.read = lambda: "".join(w.written)
    w.clear = lambda: w.written.clear()

    return w


def _simulate_f_globals_name_absent() -> None:
    """Simulate execution in Dask environment, where "__name__" is not available in globals.
    A param of conftest's `incomplete_frame_context`; the process ends after a case, so the patch
    is never undone."""
    getframe_ = loguru._get_frame.load_get_frame_function()

    def patched_getframe(*args, **kwargs):
        frame = getframe_(*args, **kwargs)
        frame.f_globals.pop("__name__", None)
        return frame

    loguru._logger.get_frame = patched_getframe


def _simulate_no_frame_available() -> None:
    """Simulate execution in Cython, where there is no stack frame to retrieve. The other param of
    conftest's `incomplete_frame_context`."""

    def patched_getframe(*args, **kwargs):
        raise ValueError("Call stack is not deep enough (dummy)")

    loguru._logger.get_frame = patched_getframe


# the act has one path: `should_log` picked one of two asserts; `expected` is the literal it picked
@before(reset_logger)
def test_disable(writer, name: str, expected: str) -> None:
    logger.add(writer, format="{message}")
    logger.disable(name)
    logger.debug("message")
    result = writer.read()
    assert result == expected


disable_empty = case(test_disable, writer=use(writer), name="", expected="")
disable_tests = case(test_disable, writer=use(writer), name="tests", expected="")
disable_test = case(test_disable, writer=use(writer), name="test", expected="message\n")
disable_testsx = case(test_disable, writer=use(writer), name="testsx", expected="message\n")
disable_tests_dot = case(test_disable, writer=use(writer), name="tests.", expected="message\n")
disable_module = case(test_disable, writer=use(writer), name="tests.test_activation", expected="")
disable_module_dot = case(
    test_disable, writer=use(writer), name="tests.test_activation.", expected="message\n"
)
disable_bare_module = case(
    test_disable, writer=use(writer), name="test_activation", expected="message\n"
)
disable_dot = case(test_disable, writer=use(writer), name=".", expected="message\n")


@before(reset_logger)
def test_enable(writer, name: str, expected: str) -> None:
    logger.add(writer, format="{message}")
    logger.disable("")
    logger.enable(name)
    logger.debug("message")
    result = writer.read()
    assert result == expected


enable_empty = case(test_enable, writer=use(writer), name="", expected="message\n")
enable_tests = case(test_enable, writer=use(writer), name="tests", expected="message\n")
enable_test = case(test_enable, writer=use(writer), name="test", expected="")
enable_testsx = case(test_enable, writer=use(writer), name="testsx", expected="")
enable_tests_dot = case(test_enable, writer=use(writer), name="tests.", expected="")
enable_module = case(
    test_enable, writer=use(writer), name="tests.test_activation", expected="message\n"
)
enable_module_dot = case(test_enable, writer=use(writer), name="tests.test_activation.", expected="")
enable_bare_module = case(test_enable, writer=use(writer), name="test_activation", expected="")
enable_dot = case(test_enable, writer=use(writer), name=".", expected="")


@before(reset_logger)
def test_log_before_enable(writer=use(writer)) -> None:
    logger.add(writer, format="{message}")
    logger.disable("")
    logger.debug("nope")
    logger.enable("tests")
    logger.debug("yes")
    result = writer.read()
    assert result == "yes\n"


@before(reset_logger)
def test_log_before_disable(writer=use(writer)) -> None:
    logger.add(writer, format="{message}")
    logger.enable("")
    logger.debug("yes")
    logger.disable("tests")
    logger.debug("nope")
    result = writer.read()
    assert result == "yes\n"


@before(reset_logger)
def test_multiple_activations() -> None:
    def n():
        return len(logger._core.activation_list)

    # the act ends at the first check: each count the original asserted in place is kept here
    counts = [n()]
    logger.enable("")
    counts.append(n())
    logger.disable("")
    counts.append(n())
    logger.enable("foo")
    counts.append(n())
    logger.enable("foo.bar")
    counts.append(n())
    logger.disable("foo")
    counts.append(n())
    logger.disable("foo.bar")
    counts.append(n())
    logger.enable("foo.bar")
    counts.append(n())
    logger.disable("foo.bar.baz")
    counts.append(n())
    logger.disable("foo.baz")
    counts.append(n())
    logger.disable("foo.baz.bar")
    counts.append(n())
    logger.enable("foo.baz.bar")
    counts.append(n())
    logger.enable("")
    counts.append(n())
    assert counts == [0, 0, 1, 2, 2, 1, 1, 2, 3, 3, 3, 4, 0]


@before(reset_logger)
def test_log_before_enable_incomplete_frame_context(writer, incomplete_frame_context: None) -> None:
    logger.add(writer, format="{message}")
    logger.disable(None)
    logger.debug("nope")
    logger.enable(None)
    logger.debug("yes")
    result = writer.read()
    assert result == "yes\n"


enable_f_globals_name_absent = case(
    test_log_before_enable_incomplete_frame_context,
    writer=use(writer),
    incomplete_frame_context=use(_simulate_f_globals_name_absent),
)
enable_no_frame_available = case(
    test_log_before_enable_incomplete_frame_context,
    writer=use(writer),
    incomplete_frame_context=use(_simulate_no_frame_available),
)


@before(reset_logger)
def test_log_before_disable_incomplete_frame_context(writer, incomplete_frame_context: None) -> None:
    logger.add(writer, format="{message}")
    logger.enable(None)
    logger.debug("yes")
    logger.disable(None)
    logger.debug("nope")
    result = writer.read()
    assert result == "yes\n"


disable_f_globals_name_absent = case(
    test_log_before_disable_incomplete_frame_context,
    writer=use(writer),
    incomplete_frame_context=use(_simulate_f_globals_name_absent),
)
disable_no_frame_available = case(
    test_log_before_disable_incomplete_frame_context,
    writer=use(writer),
    incomplete_frame_context=use(_simulate_no_frame_available),
)


@before(reset_logger)
def test_incomplete_frame_context_with_others(writer, incomplete_frame_context: None) -> None:
    logger.add(writer, format="{message}")
    logger.info("1")
    logger.enable(None)
    logger.disable("foobar")
    logger.enable("foo.bar")
    logger.disable(None)
    logger.info("2")
    logger.enable("foobar")
    logger.enable(None)
    logger.info("3")
    assert writer.read() == "1\n3\n"


others_f_globals_name_absent = case(
    test_incomplete_frame_context_with_others,
    writer=use(writer),
    incomplete_frame_context=use(_simulate_f_globals_name_absent),
)
others_no_frame_available = case(
    test_incomplete_frame_context_with_others,
    writer=use(writer),
    incomplete_frame_context=use(_simulate_no_frame_available),
)


# the form refuses a raise checked by its type alone: match= is added
@before(reset_logger)
def test_invalid_enable_name(name: object) -> None:
    with raises(TypeError, match=r"^Invalid name, it should be a string \(or None\), not: "):
        logger.enable(name)


invalid_enable_int = case(test_invalid_enable_name, name=42)
invalid_enable_list = case(test_invalid_enable_name, name=[])
invalid_enable_object = case(test_invalid_enable_name, name=object())


@before(reset_logger)
def test_invalid_disable_name(name: object) -> None:
    with raises(TypeError, match=r"^Invalid name, it should be a string \(or None\), not: "):
        logger.disable(name)


invalid_disable_int = case(test_invalid_disable_name, name=42)
invalid_disable_list = case(test_invalid_disable_name, name=[])
invalid_disable_object = case(test_invalid_disable_name, name=object())


# loguru activates by the caller module's __name__. pytest imports this file as
# tests.test_activation; run.py imports it as test_activation. Restore the original name for the
# cases' inputs. Keep this line last: the runner finds each test by its __module__, set at `def`.
__name__ = "tests.test_activation"

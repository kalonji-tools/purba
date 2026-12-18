"""Port of loguru's tests/test_add_option_format.py, with the two fixtures it takes from loguru's
tests/conftest.py (MIT, Delgan/loguru@28349be)."""

from collections.abc import Callable
from typing import Any

import loguru
from cases import before, case, use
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


@before(reset_logger)
def test_format(message: str, format: str | Callable[..., str], expected: str, writer) -> None:
    logger.add(writer, format=format)
    logger.debug(message)
    assert writer.read() == expected


format_message = case(
    test_format, message="a", format="Message: {message}", expected="Message: a\n", writer=use(writer)
)
format_no_field = case(test_format, message="b", format="Nope", expected="Nope\n", writer=use(writer))
format_level_twice = case(
    test_format,
    message="c",
    format="{level} {message} {level}",
    expected="DEBUG c DEBUG\n",
    writer=use(writer),
)
format_level_attributes = case(
    test_format,
    message="d",
    format="{message} {level} {level.no} {level.name}",
    expected="d DEBUG 10 DEBUG\n",
    writer=use(writer),
)
format_function = case(
    test_format, message="e", format=lambda _: "{message}", expected="e", writer=use(writer)
)
format_function_of_record = case(
    test_format,
    message="f",
    format=lambda r: "{message} " + r["level"].name,
    expected="f DEBUG",
    writer=use(writer),
)


@before(reset_logger)
def test_progressive_format(writer=use(writer)) -> None:
    def formatter(record):
        fmt = "[{level.name}] {message}"
        if "noend" not in record["extra"]:
            fmt += "\n"
        return fmt

    logger.add(writer, format=formatter)
    logger.bind(noend=True).debug("Start: ")
    for _ in range(5):
        logger.opt(raw=True).debug(".")
    logger.opt(raw=True).debug("\n")
    logger.debug("End")
    assert writer.read() == ("[DEBUG] Start: .....\n" "[DEBUG] End\n")


@before(reset_logger)
def test_function_format_without_exception(writer=use(writer)) -> None:
    logger.add(writer, format=lambda _: "{message}\n")
    try:
        1 / 0  # noqa: B018
    except ZeroDivisionError:
        logger.exception("Error!")
    assert writer.read() == "Error!\n"


@before(reset_logger)
def test_function_format_with_exception(writer=use(writer)) -> None:
    logger.add(writer, format=lambda _: "{message}\n{exception}")
    try:
        1 / 0  # noqa: B018
    except ZeroDivisionError:
        logger.exception("Error!")
    lines = writer.read().splitlines()
    assert lines[0] == "Error!"
    assert lines[-1] == "ZeroDivisionError: division by zero"


@before(reset_logger)
def test_invalid_format(writer, format: object) -> None:
    # the original checks the type alone: the port checks the message too
    got = None
    try:
        logger.add(writer, format=format)
    except TypeError as e:
        got = str(e)
    assert got.startswith("Invalid format, it should be a string or a function, not: ")


invalid_int = case(test_invalid_format, writer=use(writer), format=-1)
invalid_float = case(test_invalid_format, writer=use(writer), format=3.4)
invalid_object = case(test_invalid_format, writer=use(writer), format=object())


@before(reset_logger)
def test_invalid_markups(writer, format: str) -> None:
    got = None
    try:
        logger.add(writer, format=format)
    except ValueError as e:
        got = str(e)
    assert got == "Invalid format, color markups could not be parsed correctly"


markup_open = case(test_invalid_markups, writer=use(writer), format="<red>")
markup_close = case(test_invalid_markups, writer=use(writer), format="</red>")
markup_crossed = case(test_invalid_markups, writer=use(writer), format="</level><level>")
markup_bare_close = case(test_invalid_markups, writer=use(writer), format="</>")
markup_unknown = case(test_invalid_markups, writer=use(writer), format="<foobar>")


@before(reset_logger)
def test_markup_in_field(writer, colorize: bool) -> None:
    class F:
        def __format__(self, spec):
            return spec

    logger.add(writer, format="{extra[f]:</>} {extra[f]: <blue> } {message}", colorize=colorize)
    logger.bind(f=F()).info("Test")

    assert writer.read() == "</>  <blue>  Test\n"


colorized = case(test_markup_in_field, writer=use(writer), colorize=True)
not_colorized = case(test_markup_in_field, writer=use(writer), colorize=False)


@before(reset_logger)
def test_invalid_format_builtin(writer=use(writer)) -> None:
    got = None
    try:
        logger.add(writer, format=format)
    except ValueError as e:
        got = str(e)
    assert "most likely a mistake" in got

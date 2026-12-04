"""loguru's tests/test_add_option_format.py, ported to the form. `reset_logger` and `writer` come
from loguru's tests/conftest.py."""

from __future__ import annotations

from typing import TYPE_CHECKING, Any, cast

import loguru
import loguru._logger
from loguru import logger

from cases import before, case, raises, use

if TYPE_CHECKING:
    from loguru import FormatFunction


def reset_logger() -> None:
    """The conftest's autouse fixture: a logger with no handler. Each case runs in its own process,
    so the reset after the case is not needed."""
    loguru.logger.remove()
    cast(Any, loguru.logger).__init__(  # the stub hides Logger's real __init__
        loguru._logger.Core(), None, 0, False, False, False, False, True, [], {}
    )
    loguru._logger.context.set({})


class Writer:
    """The conftest's `writer`: a sink that keeps what it is given."""

    def __init__(self) -> None:
        self.written: list[str] = []

    def __call__(self, message: str) -> None:
        self.written.append(message)

    def read(self) -> str:
        return "".join(self.written)

    def clear(self) -> None:
        self.written.clear()


def writer() -> Writer:
    return Writer()


@before(reset_logger)
def test_format(
    message: str, format: str | FormatFunction, expected: str, writer: Writer = use(writer)
) -> None:
    logger.add(writer, format=format)
    logger.debug(message)
    assert writer.read() == expected


format_a = case(test_format, message="a", format="Message: {message}", expected="Message: a\n")
format_b = case(test_format, message="b", format="Nope", expected="Nope\n")
format_c = case(
    test_format, message="c", format="{level} {message} {level}", expected="DEBUG c DEBUG\n"
)
format_d = case(
    test_format,
    message="d",
    format="{message} {level} {level.no} {level.name}",
    expected="d DEBUG 10 DEBUG\n",
)
format_e = case(test_format, message="e", format=lambda _: "{message}", expected="e")
format_f = case(
    test_format, message="f", format=lambda r: "{message} " + r["level"].name, expected="f DEBUG"
)


@before(reset_logger)
def test_progressive_format(writer: Writer = use(writer)) -> None:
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
def test_function_format_without_exception(writer: Writer = use(writer)) -> None:
    logger.add(writer, format=lambda _: "{message}\n")
    try:
        1 / 0  # noqa: B018
    except ZeroDivisionError:
        logger.exception("Error!")
    assert writer.read() == "Error!\n"


@before(reset_logger)
def test_function_format_with_exception(writer: Writer = use(writer)) -> None:
    logger.add(writer, format=lambda _: "{message}\n{exception}")
    try:
        1 / 0  # noqa: B018
    except ZeroDivisionError:
        logger.exception("Error!")
    lines = writer.read().splitlines()
    assert lines[0] == "Error!"
    assert lines[-1] == "ZeroDivisionError: division by zero"


@before(reset_logger)
def test_invalid_format(format: object, writer: Writer = use(writer)) -> None:
    with raises(TypeError, match=r"^Invalid format, it should be a string or a function, not:"):
        logger.add(writer, format=format)  # type: ignore  # a wrong type on purpose


invalid_format_int = case(test_invalid_format, format=-1)
invalid_format_float = case(test_invalid_format, format=3.4)
invalid_format_object = case(test_invalid_format, format=object())


@before(reset_logger)
def test_invalid_markups(format: str, writer: Writer = use(writer)) -> None:
    with raises(
        ValueError, match=r"^Invalid format, color markups could not be parsed correctly$"
    ):
        logger.add(writer, format=format)


invalid_markups_red = case(test_invalid_markups, format="<red>")
invalid_markups_red_close = case(test_invalid_markups, format="</red>")
invalid_markups_level = case(test_invalid_markups, format="</level><level>")
invalid_markups_bare_close = case(test_invalid_markups, format="</>")
invalid_markups_foobar = case(test_invalid_markups, format="<foobar>")


@before(reset_logger)
def test_markup_in_field(colorize: bool, writer: Writer = use(writer)) -> None:
    class F:
        def __format__(self, spec):
            return spec

    logger.add(writer, format="{extra[f]:</>} {extra[f]: <blue> } {message}", colorize=colorize)
    logger.bind(f=F()).info("Test")

    assert writer.read() == "</>  <blue>  Test\n"


markup_in_field_colorized = case(test_markup_in_field, colorize=True)
markup_in_field_plain = case(test_markup_in_field, colorize=False)


@before(reset_logger)
def test_invalid_format_builtin(writer: Writer = use(writer)) -> None:
    with raises(ValueError, match=r".* most likely a mistake"):
        logger.add(writer, format=format)

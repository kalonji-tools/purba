"""A port of loguru's tests/test_add_option_format.py (MIT, Delgan/loguru@28349be), with the two
fixtures its conftest.py gives it."""

from __future__ import annotations

from collections.abc import Callable
from typing import TYPE_CHECKING

import loguru
import loguru._logger
from cases import before, case, raises, use
from loguru import logger

if TYPE_CHECKING:
    from loguru import Record


def reset_logger() -> None:
    """conftest's autouse `reset_logger`, run before each case by `@before`."""
    loguru.logger.remove()
    loguru.logger.__init__(
        loguru._logger.Core(), None, 0, False, False, False, False, True, [], {}  # type: ignore
    )
    loguru._logger.context.set({})


class Writer:
    """conftest's `writer`: a sink that keeps each message it is sent."""

    def __init__(self) -> None:
        self.written: list[str] = []

    def __call__(self, message: str) -> None:
        self.written.append(message)

    def read(self) -> str:
        return "".join(self.written)


@before(reset_logger)
def test_format(
    message: str,
    format: str | Callable[[Record], str],
    expected: str,
    writer: Writer = use(Writer),
) -> None:
    logger.add(writer, format=format)
    logger.debug(message)
    assert writer.read() == expected


message_field = case(test_format, message="a", format="Message: {message}", expected="Message: a\n")
no_field = case(test_format, message="b", format="Nope", expected="Nope\n")
level_twice = case(
    test_format, message="c", format="{level} {message} {level}", expected="DEBUG c DEBUG\n"
)
level_attributes = case(
    test_format,
    message="d",
    format="{message} {level} {level.no} {level.name}",
    expected="d DEBUG 10 DEBUG\n",
)
function_format = case(test_format, message="e", format=lambda _: "{message}", expected="e")
function_reads_record = case(
    test_format, message="f", format=lambda r: "{message} " + r["level"].name, expected="f DEBUG"
)


@before(reset_logger)
def test_progressive_format(writer: Writer = use(Writer)) -> None:
    def formatter(record: Record) -> str:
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
def test_function_format_without_exception(writer: Writer = use(Writer)) -> None:
    logger.add(writer, format=lambda _: "{message}\n")
    try:
        1 / 0  # noqa: B018
    except ZeroDivisionError:
        logger.exception("Error!")
    assert writer.read() == "Error!\n"


@before(reset_logger)
def test_function_format_with_exception(writer: Writer = use(Writer)) -> None:
    logger.add(writer, format=lambda _: "{message}\n{exception}")
    try:
        1 / 0  # noqa: B018
    except ZeroDivisionError:
        logger.exception("Error!")
    lines = writer.read().splitlines()
    assert lines[0] == "Error!"
    assert lines[-1] == "ZeroDivisionError: division by zero"


@before(reset_logger)
def test_invalid_format(format: object, writer: Writer = use(Writer)) -> None:
    with raises(TypeError, match="Invalid format"):
        logger.add(writer, format=format)  # type: ignore  # a wrong type, on purpose


negative_int = case(test_invalid_format, format=-1)
a_float = case(test_invalid_format, format=3.4)
an_object = case(test_invalid_format, format=object())


@before(reset_logger)
def test_invalid_markups(format: str, writer: Writer = use(Writer)) -> None:
    with raises(
        ValueError, match=r"^Invalid format, color markups could not be parsed correctly$"
    ):
        logger.add(writer, format=format)


open_red = case(test_invalid_markups, format="<red>")
close_red = case(test_invalid_markups, format="</red>")
close_then_open_level = case(test_invalid_markups, format="</level><level>")
bare_close = case(test_invalid_markups, format="</>")
unknown_tag = case(test_invalid_markups, format="<foobar>")


@before(reset_logger)
def test_markup_in_field(colorize: bool, writer: Writer = use(Writer)) -> None:
    class F:
        def __format__(self, spec: str) -> str:
            return spec

    logger.add(writer, format="{extra[f]:</>} {extra[f]: <blue> } {message}", colorize=colorize)
    logger.bind(f=F()).info("Test")

    assert writer.read() == "</>  <blue>  Test\n"


colorized = case(test_markup_in_field, colorize=True)
not_colorized = case(test_markup_in_field, colorize=False)


@before(reset_logger)
def test_invalid_format_builtin(writer: Writer = use(Writer)) -> None:
    with raises(ValueError, match=r".* most likely a mistake"):
        logger.add(writer, format=format)

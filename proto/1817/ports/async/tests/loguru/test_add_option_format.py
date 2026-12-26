"""A port of loguru's tests/test_add_option_format.py (MIT, Delgan/loguru@28349be), with the two
fixtures it takes from loguru's tests/conftest.py."""

import loguru
from loguru import logger

from purba import case, raises, use


def reset_logger():
    loguru.logger.remove()
    loguru.logger.__init__(
        loguru._logger.Core(), None, 0, False, False, False, False, True, [], {}
    )
    loguru._logger.context.set({})


reset_logger()  # the conftest's autouse `reset_logger`: each case forks from this state


def writer():
    def w(message):
        w.written.append(message)

    w.written = []
    w.read = lambda: "".join(w.written)
    w.clear = lambda: w.written.clear()

    return w


def test_format(message, format, expected, writer):
    logger.add(writer, format=format)
    logger.debug(message)
    assert writer.read() == expected


message_field = case(
    test_format, message="a", format="Message: {message}", expected="Message: a\n", writer=use(writer)
)
no_field = case(test_format, message="b", format="Nope", expected="Nope\n", writer=use(writer))
level_twice = case(
    test_format,
    message="c",
    format="{level} {message} {level}",
    expected="DEBUG c DEBUG\n",
    writer=use(writer),
)
level_attributes = case(
    test_format,
    message="d",
    format="{message} {level} {level.no} {level.name}",
    expected="d DEBUG 10 DEBUG\n",
    writer=use(writer),
)
function_format = case(
    test_format, message="e", format=lambda _: "{message}", expected="e", writer=use(writer)
)
function_reads_the_record = case(
    test_format,
    message="f",
    format=lambda r: "{message} " + r["level"].name,
    expected="f DEBUG",
    writer=use(writer),
)


# purba: tag[slow]
def test_progressive_format(writer=use(writer)):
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


def test_function_format_without_exception(writer=use(writer)):
    logger.add(writer, format=lambda _: "{message}\n")
    try:
        1 / 0  # noqa: B018
    except ZeroDivisionError:
        logger.exception("Error!")
    assert writer.read() == "Error!\n"


def test_function_format_with_exception(writer=use(writer)):
    logger.add(writer, format=lambda _: "{message}\n{exception}")
    try:
        1 / 0  # noqa: B018
    except ZeroDivisionError:
        logger.exception("Error!")
    lines = writer.read().splitlines()
    assert lines[0] == "Error!"
    assert lines[-1] == "ZeroDivisionError: division by zero"


def test_invalid_format(writer, format):
    with raises(TypeError, match=r"^Invalid format, it should be a string or a function, not: "):
        logger.add(writer, format=format)


minus_one = case(test_invalid_format, writer=use(writer), format=-1)
a_float = case(test_invalid_format, writer=use(writer), format=3.4)
an_object = case(test_invalid_format, writer=use(writer), format=object())


def test_invalid_markups(writer, format):
    with raises(
        ValueError, match=r"^Invalid format, color markups could not be parsed correctly$"
    ):
        logger.add(writer, format=format)


red_left_open = case(test_invalid_markups, writer=use(writer), format="<red>")
red_closed_unopened = case(test_invalid_markups, writer=use(writer), format="</red>")
level_closed_before_opened = case(
    test_invalid_markups, writer=use(writer), format="</level><level>"
)
bare_closing_tag = case(test_invalid_markups, writer=use(writer), format="</>")
unknown_tag = case(test_invalid_markups, writer=use(writer), format="<foobar>")


def test_markup_in_field(writer, colorize):
    class F:
        def __format__(self, spec):
            return spec

    logger.add(writer, format="{extra[f]:</>} {extra[f]: <blue> } {message}", colorize=colorize)
    logger.bind(f=F()).info("Test")

    assert writer.read() == "</>  <blue>  Test\n"


colorized = case(test_markup_in_field, writer=use(writer), colorize=True)
not_colorized = case(test_markup_in_field, writer=use(writer), colorize=False)


# purba: tag[network]
def test_invalid_format_builtin(writer=use(writer)):
    with raises(ValueError, match=r".* most likely a mistake"):
        logger.add(writer, format=format)

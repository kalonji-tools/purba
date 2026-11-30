import re

import loguru
from loguru import logger


# purba has no fixtures: these helpers are loguru's conftest fixtures reset_logger and writer.
def reset_logger():
    loguru.logger.remove()
    loguru.logger.__init__(
        loguru._logger.Core(), None, 0, False, False, False, False, True, [], {}
    )
    loguru._logger.context.set({})


def new_writer():
    """The writer fixture, after the autouse reset_logger fixture."""
    reset_logger()

    def w(message):
        w.written.append(message)

    w.written = []
    w.read = lambda: "".join(w.written)
    w.clear = lambda: w.written.clear()

    return w


def add_error(format):
    """What logger.add(writer, format=format) raises: the port of pytest.raises."""
    try:
        logger.add(new_writer(), format=format)
    except Exception as error:
        return error


# test_format, one test per parametrize case.
def test_format_a():
    writer = new_writer()
    logger.add(writer, format="Message: {message}")
    logger.debug("a")
    assert writer.read() == "Message: a\n"


def test_format_b():
    writer = new_writer()
    logger.add(writer, format="Nope")
    logger.debug("b")
    assert writer.read() == "Nope\n"


def test_format_c():
    writer = new_writer()
    logger.add(writer, format="{level} {message} {level}")
    logger.debug("c")
    assert writer.read() == "DEBUG c DEBUG\n"


def test_format_d():
    writer = new_writer()
    logger.add(writer, format="{message} {level} {level.no} {level.name}")
    logger.debug("d")
    assert writer.read() == "d DEBUG 10 DEBUG\n"


def test_format_e():
    writer = new_writer()
    logger.add(writer, format=lambda _: "{message}")
    logger.debug("e")
    assert writer.read() == "e"


def test_format_f():
    writer = new_writer()
    logger.add(writer, format=lambda r: "{message} " + r["level"].name)
    logger.debug("f")
    assert writer.read() == "f DEBUG"


def test_progressive_format():
    writer = new_writer()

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


def test_function_format_without_exception():
    writer = new_writer()
    logger.add(writer, format=lambda _: "{message}\n")
    try:
        1 / 0  # noqa: B018
    except ZeroDivisionError:
        logger.exception("Error!")
    assert writer.read() == "Error!\n"


def test_function_format_with_exception():
    writer = new_writer()
    logger.add(writer, format=lambda _: "{message}\n{exception}")
    try:
        1 / 0  # noqa: B018
    except ZeroDivisionError:
        logger.exception("Error!")
    lines = writer.read().splitlines()
    assert lines[0] == "Error!"
    assert lines[-1] == "ZeroDivisionError: division by zero"


# test_invalid_format, one test per parametrize case.
def test_invalid_format_minus_one():
    assert isinstance(add_error(-1), TypeError)


def test_invalid_format_float():
    assert isinstance(add_error(3.4), TypeError)


def test_invalid_format_object():
    assert isinstance(add_error(object()), TypeError)


# test_invalid_markups, one test per parametrize case.
def test_invalid_markups_open_red():
    error = add_error("<red>")
    assert isinstance(error, ValueError)
    assert re.search(r"^Invalid format, color markups could not be parsed correctly$", str(error)) is not None


def test_invalid_markups_close_red():
    error = add_error("</red>")
    assert isinstance(error, ValueError)
    assert re.search(r"^Invalid format, color markups could not be parsed correctly$", str(error)) is not None


def test_invalid_markups_close_level_open_level():
    error = add_error("</level><level>")
    assert isinstance(error, ValueError)
    assert re.search(r"^Invalid format, color markups could not be parsed correctly$", str(error)) is not None


def test_invalid_markups_close_any():
    error = add_error("</>")
    assert isinstance(error, ValueError)
    assert re.search(r"^Invalid format, color markups could not be parsed correctly$", str(error)) is not None


def test_invalid_markups_open_foobar():
    error = add_error("<foobar>")
    assert isinstance(error, ValueError)
    assert re.search(r"^Invalid format, color markups could not be parsed correctly$", str(error)) is not None


# test_markup_in_field, one test per parametrize case.
def test_markup_in_field_colorize_true():
    writer = new_writer()

    class F:
        def __format__(self, spec):
            return spec

    logger.add(writer, format="{extra[f]:</>} {extra[f]: <blue> } {message}", colorize=True)
    logger.bind(f=F()).info("Test")

    assert writer.read() == "</>  <blue>  Test\n"


def test_markup_in_field_colorize_false():
    writer = new_writer()

    class F:
        def __format__(self, spec):
            return spec

    logger.add(writer, format="{extra[f]:</>} {extra[f]: <blue> } {message}", colorize=False)
    logger.bind(f=F()).info("Test")

    assert writer.read() == "</>  <blue>  Test\n"


def test_invalid_format_builtin():
    error = add_error(format)
    assert isinstance(error, ValueError)
    assert re.search(r".* most likely a mistake", str(error)) is not None

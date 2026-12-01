import re

import loguru
from loguru import logger

# purba has no fixtures and no parametrize: each test calls the two helpers
# below (loguru's conftest fixtures), and each parametrize case is a test.


def reset_logger():
    # The autouse fixture also reset after the test; purba runs nothing after
    # the expectations, so each test resets before it starts instead.
    loguru.logger.remove()
    loguru.logger.__init__(
        loguru._logger.Core(), None, 0, False, False, False, False, True, [], {}
    )
    loguru._logger.context.set({})


def make_writer():
    def w(message):
        w.written.append(message)

    w.written = []
    w.read = lambda: "".join(w.written)
    w.clear = lambda: w.written.clear()

    return w


def test_format_a():
    reset_logger()
    writer = make_writer()
    logger.add(writer, format="Message: {message}")
    logger.debug("a")
    assert writer.read() == "Message: a\n"


def test_format_b():
    reset_logger()
    writer = make_writer()
    logger.add(writer, format="Nope")
    logger.debug("b")
    assert writer.read() == "Nope\n"


def test_format_c():
    reset_logger()
    writer = make_writer()
    logger.add(writer, format="{level} {message} {level}")
    logger.debug("c")
    assert writer.read() == "DEBUG c DEBUG\n"


def test_format_d():
    reset_logger()
    writer = make_writer()
    logger.add(writer, format="{message} {level} {level.no} {level.name}")
    logger.debug("d")
    assert writer.read() == "d DEBUG 10 DEBUG\n"


def test_format_e():
    reset_logger()
    writer = make_writer()
    logger.add(writer, format=lambda _: "{message}")
    logger.debug("e")
    assert writer.read() == "e"


def test_format_f():
    reset_logger()
    writer = make_writer()
    logger.add(writer, format=lambda r: "{message} " + r["level"].name)
    logger.debug("f")
    assert writer.read() == "f DEBUG"


def test_progressive_format():
    reset_logger()
    writer = make_writer()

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
    reset_logger()
    writer = make_writer()
    logger.add(writer, format=lambda _: "{message}\n")
    try:
        1 / 0  # noqa: B018
    except ZeroDivisionError:
        logger.exception("Error!")
    assert writer.read() == "Error!\n"


def test_function_format_with_exception():
    reset_logger()
    writer = make_writer()
    logger.add(writer, format=lambda _: "{message}\n{exception}")
    try:
        1 / 0  # noqa: B018
    except ZeroDivisionError:
        logger.exception("Error!")
    lines = writer.read().splitlines()
    assert lines[0] == "Error!"
    assert lines[-1] == "ZeroDivisionError: division by zero"


# pytest.raises is another framework's: each test catches the error itself and
# checks its type (and its message by the same regex) as its expectations.


def test_invalid_format_int():
    reset_logger()
    writer = make_writer()
    error = None
    try:
        logger.add(writer, format=-1)
    except Exception as e:
        error = e
    assert isinstance(error, TypeError)


def test_invalid_format_float():
    reset_logger()
    writer = make_writer()
    error = None
    try:
        logger.add(writer, format=3.4)
    except Exception as e:
        error = e
    assert isinstance(error, TypeError)


def test_invalid_format_object():
    reset_logger()
    writer = make_writer()
    error = None
    try:
        logger.add(writer, format=object())
    except Exception as e:
        error = e
    assert isinstance(error, TypeError)


def test_invalid_markups_open_red():
    reset_logger()
    writer = make_writer()
    error = None
    try:
        logger.add(writer, format="<red>")
    except Exception as e:
        error = e
    assert isinstance(error, ValueError)
    assert re.search(r"^Invalid format, color markups could not be parsed correctly$", str(error)) is not None


def test_invalid_markups_close_red():
    reset_logger()
    writer = make_writer()
    error = None
    try:
        logger.add(writer, format="</red>")
    except Exception as e:
        error = e
    assert isinstance(error, ValueError)
    assert re.search(r"^Invalid format, color markups could not be parsed correctly$", str(error)) is not None


def test_invalid_markups_close_level_open_level():
    reset_logger()
    writer = make_writer()
    error = None
    try:
        logger.add(writer, format="</level><level>")
    except Exception as e:
        error = e
    assert isinstance(error, ValueError)
    assert re.search(r"^Invalid format, color markups could not be parsed correctly$", str(error)) is not None


def test_invalid_markups_close_any():
    reset_logger()
    writer = make_writer()
    error = None
    try:
        logger.add(writer, format="</>")
    except Exception as e:
        error = e
    assert isinstance(error, ValueError)
    assert re.search(r"^Invalid format, color markups could not be parsed correctly$", str(error)) is not None


def test_invalid_markups_foobar():
    reset_logger()
    writer = make_writer()
    error = None
    try:
        logger.add(writer, format="<foobar>")
    except Exception as e:
        error = e
    assert isinstance(error, ValueError)
    assert re.search(r"^Invalid format, color markups could not be parsed correctly$", str(error)) is not None


def test_markup_in_field_colorize():
    reset_logger()
    writer = make_writer()

    class F:
        def __format__(self, spec):
            return spec

    logger.add(writer, format="{extra[f]:</>} {extra[f]: <blue> } {message}", colorize=True)
    logger.bind(f=F()).info("Test")

    assert writer.read() == "</>  <blue>  Test\n"


def test_markup_in_field_no_colorize():
    reset_logger()
    writer = make_writer()

    class F:
        def __format__(self, spec):
            return spec

    logger.add(writer, format="{extra[f]:</>} {extra[f]: <blue> } {message}", colorize=False)
    logger.bind(f=F()).info("Test")

    assert writer.read() == "</>  <blue>  Test\n"


def test_invalid_format_builtin():
    reset_logger()
    writer = make_writer()
    error = None
    try:
        logger.add(writer, format=format)
    except Exception as e:
        error = e
    assert isinstance(error, ValueError)
    assert re.search(r".* most likely a mistake", str(error)) is not None

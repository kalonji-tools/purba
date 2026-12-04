import loguru
from loguru import logger


def reset_logger():
    # loguru's conftest autouse fixture reset_logger, called by hand: purba has no fixtures.
    logger.remove()
    logger.__init__(loguru._logger.Core(), None, 0, False, False, False, False, True, [], {})
    loguru._logger.context.set({})


def make_writer():
    # loguru's conftest fixture writer, built by hand.
    def w(message):
        w.written.append(message)

    w.written = []
    w.read = lambda: "".join(w.written)
    w.clear = lambda: w.written.clear()

    return w


def format_output(message, format):
    reset_logger()
    writer = make_writer()
    logger.add(writer, format=format)
    logger.debug(message)
    return writer.read()


def test_format_a():
    assert format_output("a", "Message: {message}") == "Message: a\n"


def test_format_b():
    assert format_output("b", "Nope") == "Nope\n"


def test_format_c():
    assert format_output("c", "{level} {message} {level}") == "DEBUG c DEBUG\n"


def test_format_d():
    assert format_output("d", "{message} {level} {level.no} {level.name}") == "d DEBUG 10 DEBUG\n"


def test_format_e():
    assert format_output("e", lambda _: "{message}") == "e"


def test_format_f():
    assert format_output("f", lambda r: "{message} " + r["level"].name) == "f DEBUG"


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


def add_error(format):
    # Stands for pytest.raises: returns what logger.add raised for this format.
    reset_logger()
    error = None
    try:
        logger.add(make_writer(), format=format)
    except Exception as raised:
        error = raised
    return error


def test_invalid_format_int():
    assert isinstance(add_error(-1), TypeError)


def test_invalid_format_float():
    assert isinstance(add_error(3.4), TypeError)


def test_invalid_format_object():
    assert isinstance(add_error(object()), TypeError)


def test_invalid_markups_open():
    error = add_error("<red>")
    assert isinstance(error, ValueError)
    assert str(error) == "Invalid format, color markups could not be parsed correctly"


def test_invalid_markups_close():
    error = add_error("</red>")
    assert isinstance(error, ValueError)
    assert str(error) == "Invalid format, color markups could not be parsed correctly"


def test_invalid_markups_close_then_open():
    error = add_error("</level><level>")
    assert isinstance(error, ValueError)
    assert str(error) == "Invalid format, color markups could not be parsed correctly"


def test_invalid_markups_bare_close():
    error = add_error("</>")
    assert isinstance(error, ValueError)
    assert str(error) == "Invalid format, color markups could not be parsed correctly"


def test_invalid_markups_unknown():
    error = add_error("<foobar>")
    assert isinstance(error, ValueError)
    assert str(error) == "Invalid format, color markups could not be parsed correctly"


def markup_in_field_output(colorize):
    reset_logger()
    writer = make_writer()

    class F:
        def __format__(self, spec):
            return spec

    logger.add(writer, format="{extra[f]:</>} {extra[f]: <blue> } {message}", colorize=colorize)
    logger.bind(f=F()).info("Test")
    return writer.read()


def test_markup_in_field_colorize():
    assert markup_in_field_output(True) == "</>  <blue>  Test\n"


def test_markup_in_field_no_colorize():
    assert markup_in_field_output(False) == "</>  <blue>  Test\n"


def test_invalid_format_builtin():
    error = add_error(format)
    assert isinstance(error, ValueError)
    assert " most likely a mistake" in str(error)

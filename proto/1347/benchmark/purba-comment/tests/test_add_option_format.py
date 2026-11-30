import loguru
from loguru import logger


# The two fixtures of loguru's tests/conftest.py, as helpers: purba has no fixtures.
def reset_logger():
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


# test_format: one test per parametrize case, since purba has no parametrize.
def test_format_message():
    reset_logger()
    writer = make_writer()
    logger.add(writer, format="Message: {message}")
    logger.debug("a")
    assert writer.read() == "Message: a\n"


def test_format_no_field():
    reset_logger()
    writer = make_writer()
    logger.add(writer, format="Nope")
    logger.debug("b")
    assert writer.read() == "Nope\n"


def test_format_level_twice():
    reset_logger()
    writer = make_writer()
    logger.add(writer, format="{level} {message} {level}")
    logger.debug("c")
    assert writer.read() == "DEBUG c DEBUG\n"


def test_format_level_attributes():
    reset_logger()
    writer = make_writer()
    logger.add(writer, format="{message} {level} {level.no} {level.name}")
    logger.debug("d")
    assert writer.read() == "d DEBUG 10 DEBUG\n"


def test_format_function():
    reset_logger()
    writer = make_writer()
    logger.add(writer, format=lambda _: "{message}")
    logger.debug("e")
    assert writer.read() == "e"


def test_format_function_reads_record():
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


# test_invalid_format: pytest.raises is another framework's, so each test
# catches the error itself; `error` stays None if nothing raised.
def test_invalid_format_int():
    reset_logger()
    writer = make_writer()
    error = None
    try:
        logger.add(writer, format=-1)
    except TypeError as caught:
        error = caught
    assert isinstance(error, TypeError)


def test_invalid_format_float():
    reset_logger()
    writer = make_writer()
    error = None
    try:
        logger.add(writer, format=3.4)
    except TypeError as caught:
        error = caught
    assert isinstance(error, TypeError)


def test_invalid_format_object():
    reset_logger()
    writer = make_writer()
    error = None
    try:
        logger.add(writer, format=object())
    except TypeError as caught:
        error = caught
    assert isinstance(error, TypeError)


# test_invalid_markups: the match ^...$ becomes an equality on the message.
def test_invalid_markups_open_tag():
    reset_logger()
    writer = make_writer()
    error = None
    try:
        logger.add(writer, format="<red>")
    except ValueError as caught:
        error = caught
    assert str(error) == "Invalid format, color markups could not be parsed correctly"


def test_invalid_markups_close_tag():
    reset_logger()
    writer = make_writer()
    error = None
    try:
        logger.add(writer, format="</red>")
    except ValueError as caught:
        error = caught
    assert str(error) == "Invalid format, color markups could not be parsed correctly"


def test_invalid_markups_level_tags_reversed():
    reset_logger()
    writer = make_writer()
    error = None
    try:
        logger.add(writer, format="</level><level>")
    except ValueError as caught:
        error = caught
    assert str(error) == "Invalid format, color markups could not be parsed correctly"


def test_invalid_markups_auto_close_tag():
    reset_logger()
    writer = make_writer()
    error = None
    try:
        logger.add(writer, format="</>")
    except ValueError as caught:
        error = caught
    assert str(error) == "Invalid format, color markups could not be parsed correctly"


def test_invalid_markups_unknown_tag():
    reset_logger()
    writer = make_writer()
    error = None
    try:
        logger.add(writer, format="<foobar>")
    except ValueError as caught:
        error = caught
    assert str(error) == "Invalid format, color markups could not be parsed correctly"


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


# The match `.* most likely a mistake` is a search: it holds when the message contains the text.
def test_invalid_format_builtin():
    reset_logger()
    writer = make_writer()
    error = None
    try:
        logger.add(writer, format=format)
    except ValueError as caught:
        error = caught
    assert " most likely a mistake" in str(error)

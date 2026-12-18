"""Port of test_not_formattable_message of loguru's tests/test_formatting.py, with the two fixtures it
takes from loguru's tests/conftest.py (MIT, Delgan/loguru@28349be)."""

from cases import before, case, raises, use
from loguru import logger
from loguru._logger import Core, Logger, context


def reset_logger() -> None:
    """The autouse fixture of conftest.py: the process ends after a case, so only the reset before
    it is kept."""
    logger.remove()
    Logger.__init__(logger, Core(), None, 0, False, False, False, False, True, [], {})
    context.set({})


class Writer:
    """The fixture `writer` of conftest.py, as a class that a type checker reads: a sink that keeps
    each message. The test reads no message, so `read` and `clear` are left out."""

    def __init__(self) -> None:
        self.written: list[str] = []

    def __call__(self, message: str) -> None:
        self.written.append(message)


@before(reset_logger)
def test_not_formattable_message(writer: Writer, colors: bool) -> None:
    logger.add(writer)

    with raises(ValueError, match=r"^The logging message could not be formatted") as e:
        logger.opt(colors=colors).info(123, baz=456)

    assert isinstance(e.value.__cause__, TypeError if colors else AttributeError)


colors_true = case(test_not_formattable_message, writer=use(Writer), colors=True)
colors_false = case(test_not_formattable_message, writer=use(Writer), colors=False)

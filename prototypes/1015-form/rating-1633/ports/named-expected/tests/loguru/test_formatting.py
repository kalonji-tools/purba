"""Port of test_not_formattable_message of loguru's tests/test_formatting.py, with the two fixtures it
takes from loguru's tests/conftest.py (MIT, Delgan/loguru@28349be)."""

import loguru
import loguru._logger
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


class Writer:
    """The fixture `writer` of conftest.py, as a class: a type checker refuses attributes set on a
    function."""

    def __init__(self) -> None:
        self.written: list[str] = []

    def __call__(self, message: str) -> None:
        self.written.append(message)

    def read(self) -> str:
        return "".join(self.written)

    def clear(self) -> None:
        self.written.clear()


@before(reset_logger)
def test_not_formattable_message(writer: Writer, colors: bool, cause: type[Exception]) -> None:
    logger.add(writer)
    with raises(ValueError, match=r"^The logging message could not be formatted") as caught:
        logger.opt(colors=colors).info(123, baz=456)
    # the form refuses a computed class (`TypeError if colors else AttributeError`): each case gives it
    assert isinstance(caught.value.__cause__, cause)


colored = case(test_not_formattable_message, writer=use(Writer), colors=True, cause=TypeError)
not_colored = case(
    test_not_formattable_message, writer=use(Writer), colors=False, cause=AttributeError
)

"""test_not_formattable_message of loguru's tests/test_formatting.py, ported to oxitest.

The test runs inside the autouse ``reset_logger`` fixture from ``__fixtures__.py``,
so it starts from a logger with no handlers.
"""

from dataclasses import dataclass

import oxitest as oxi
from loguru import logger


@dataclass(frozen=True)
class ColorsCase:
    colors: bool


@oxi.parametrize(
    colors=ColorsCase(colors=True),
    no_colors=ColorsCase(colors=False),
)
def test_not_formattable_message(colors: bool) -> None:
    # The sink only has to exist: loguru formats the message before any sink sees it.
    logger.add(lambda _: None)

    with oxi.raises(ValueError, match=r"^The logging message could not be formatted") as e:
        # Deliberately ill-typed: the test proves loguru rejects it at runtime.
        logger.opt(colors=colors).info(123, baz=456)  # pyright: ignore[reportArgumentType]  # ty: ignore[invalid-argument-type]

    assert isinstance(e.value.__cause__, TypeError if colors else AttributeError), (
        "the int message breaks the color parser (TypeError) or has no .format() (AttributeError)"
    )

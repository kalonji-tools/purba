"""test_not_formattable_message of loguru's tests/test_formatting.py, L259-L266, as it is (MIT,
Delgan/loguru@28349be). Its fixture `writer` is in conftest.py."""

import pytest

from loguru import logger


@pytest.mark.parametrize("colors", [True, False])
def test_not_formattable_message(writer, colors):
    logger.add(writer)

    with pytest.raises(ValueError, match=r"^The logging message could not be formatted") as e:
        logger.opt(colors=colors).info(123, baz=456)

    assert isinstance(e.value.__cause__, TypeError if colors else AttributeError)

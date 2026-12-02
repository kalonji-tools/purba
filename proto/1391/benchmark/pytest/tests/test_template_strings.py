import sys

import pytest

from loguru import logger

if sys.version_info >= (3, 14):
    from string.templatelib import Interpolation, Template


@pytest.mark.skipif(sys.version_info < (3, 14), reason="Template Strings not supported")
def test_template_string(writer):
    logger.add(writer, format="{message}", colorize=False)

    # We can't just use t"2**8 = {2**8}", because its a syntax error before python-3.14.
    logger.info(Template("2**8 = ", Interpolation(2**8)))

    result = writer.read()
    assert result == "2**8 = 256\n"

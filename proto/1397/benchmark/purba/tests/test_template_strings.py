import contextlib
import sys

import loguru
import purba

from loguru import logger

if sys.version_info >= (3, 14):
    from string.templatelib import Interpolation, Template


@contextlib.contextmanager
def reset_logger():
    # The original's autouse conftest fixture: reset before and after the test.
    def reset():
        loguru.logger.remove()
        loguru.logger.__init__(
            loguru._logger.Core(), None, 0, False, False, False, False, True, [], {}
        )
        loguru._logger.context.set({})

    reset()
    try:
        yield
    finally:
        reset()


def make_writer():
    # The original's conftest `writer` fixture, built by a helper.
    def w(message):
        w.written.append(message)

    w.written = []
    w.read = lambda: "".join(w.written)
    w.clear = lambda: w.written.clear()

    return w


@purba.skip_if(sys.version_info < (3, 14), "Template Strings not supported")
def test_template_string():
    writer = make_writer()
    with reset_logger():
        logger.add(writer, format="{message}", colorize=False)

        # We can't just use t"2**8 = {2**8}", because its a syntax error before python-3.14.
        logger.info(Template("2**8 = ", Interpolation(2**8)))

        result = writer.read()
        assert result == "2**8 = 256\n"

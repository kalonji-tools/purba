import contextlib
import os
import pathlib
import tempfile

import loguru
import purba

from loguru import logger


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


@purba.skip_if(os.name == "nt", "Windows can't delete file in use")
def test_file_deleted_before_write_without_delay():
    with reset_logger(), tempfile.TemporaryDirectory() as tmp_path:
        file = pathlib.Path(tmp_path) / "test.log"
        logger.add(file, format="{message}", watch=True, delay=False)
        os.remove(str(file))
        logger.info("Test")
        assert file.read_text() == "Test\n"

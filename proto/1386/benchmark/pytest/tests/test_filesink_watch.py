import os

import pytest

from loguru import logger


@pytest.mark.skipif(os.name == "nt", reason="Windows can't delete file in use")
def test_file_deleted_before_write_without_delay(tmp_path):
    file = tmp_path / "test.log"
    logger.add(file, format="{message}", watch=True, delay=False)
    os.remove(str(file))
    logger.info("Test")
    assert file.read_text() == "Test\n"

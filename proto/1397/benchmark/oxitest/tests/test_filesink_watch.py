import os

import oxitest as oxi
from oxitest import TempDir

from loguru import logger


@oxi.mark.skip(when=os.name == "nt", reason="Windows can't delete file in use")
def test_file_deleted_before_write_without_delay(tmp: TempDir) -> None:
    file = tmp.path / "test.log"
    logger.add(file, format="{message}", watch=True, delay=False)
    os.remove(str(file))
    logger.info("Test")
    assert file.read_text() == "Test\n", "watch=True must reopen the deleted file and write the message to it"

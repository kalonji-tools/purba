import sys

import oxitest as oxi

from loguru import logger

if sys.version_info >= (3, 14):
    from string.templatelib import Interpolation, Template


class _Writer:
    """loguru's conftest ``writer`` fixture, as a plain sink class (see NOTES.md)."""

    def __init__(self) -> None:
        self.written: list[str] = []

    def __call__(self, message: str) -> None:
        self.written.append(message)

    def read(self) -> str:
        return "".join(self.written)


@oxi.mark.skip(when=sys.version_info < (3, 14), reason="Template Strings not supported")
def test_template_string() -> None:
    writer = _Writer()
    logger.add(writer, format="{message}", colorize=False)

    # We can't just use t"2**8 = {2**8}", because its a syntax error before python-3.14.
    logger.info(Template("2**8 = ", Interpolation(2**8)))

    result = writer.read()
    assert result == "2**8 = 256\n", "a template string must be rendered like the f-string it spells"

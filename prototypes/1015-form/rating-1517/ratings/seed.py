"""Seed one raise in a copy of the folder of one version.

    python seed.py <pytest|oxitest|form> <1|2|3> <folder>

1: the first line of loguru's `reset_logger` raises `RuntimeError("seeded")`. 2: that first line
calls `loguru.logger.remove(12345)`, which raises `ValueError` inside loguru. 3: freezegun's file
imports a module `seeded.py` whose first line raises `RuntimeError("seeded")`. It sits beside the
file, and at the root of the project for oxitest, which finds no module beside a test file.
"""

import pathlib
import sys

RESET = {
    "pytest": ("tests/loguru/conftest.py", "def reset_logger():\n"),
    "form": ("tests/loguru/test_add_option_format.py", "def reset_logger():\n"),
    "oxitest": (
        "tests/loguru/__fixtures__.py",
        '    """Give every test a pristine global logger, and leave one behind."""\n',
    ),
}
FIRST = {"1": '    raise RuntimeError("seeded")\n', "2": "    loguru.logger.remove(12345)\n"}
FREEZEGUN = "tests/freezegun/test_configure.py"

version, seed, folder = sys.argv[1:]
root = pathlib.Path(folder)
if seed in FIRST:
    path, line = RESET[version]
    file = root / path
    text = file.read_text()
    assert text.count(line) == 1, f"{version} {seed}: {line!r} found {text.count(line)} times"
    file.write_text(text.replace(line, line + FIRST[seed]))
else:
    file = root / FREEZEGUN
    lines = file.read_text().splitlines(keepends=True)
    at = next(i for i, x in enumerate(lines) if x.startswith(("import ", "from ")))
    lines.insert(at, "import seeded\n")
    file.write_text("".join(lines))
    beside = root if version == "oxitest" else file.parent
    (beside / "seeded.py").write_text('raise RuntimeError("seeded")\n')

"""Seed the reset of one file of one version to raise, in a copy of its folder.

    python seed.py <version> <a|b> <folder>

(a) is loguru's reset and (b) freezegun's. Where a file calls freezegun's reset directly, a
function of the file's own takes its place, as the rater prompt says.
"""

import pathlib
import sys

RAISE = '    raise RuntimeError("seeded")\n'
OWN = 'def seeded_reset() -> None:\n    raise RuntimeError("seeded")\n\n\n'
LOGURU = "tests/loguru/test_add_option_format.py"
FREEZEGUN = "tests/freezegun/test_configure.py"

SEEDS = {
    ("pytest", "a"): ("tests/loguru/conftest.py", "    def reset():\n", 1, "    def reset():\n    " + RAISE),
    ("before", "a"): (LOGURU, '    it is kept."""\n', 1, '    it is kept."""\n' + RAISE),
    ("top", "a"): (LOGURU, "def reset_logger():\n", 1, "def reset_logger():\n" + RAISE),
    ("oxitest", "a"): (
        "tests/loguru/__fixtures__.py",
        '    """Give every test a pristine global logger, and leave one behind."""\n',
        1,
        '    """Give every test a pristine global logger, and leave one behind."""\n' + RAISE,
    ),
    ("pytest", "b"): (FREEZEGUN, "def setup_function() -> None:\n", 1, "def setup_function() -> None:\n" + RAISE),
    ("before", "b"): (FREEZEGUN, "@before(freezegun.config.reset_config)\n", 3, "@before(seeded_reset)\n"),
    ("top", "b"): (FREEZEGUN, "freezegun.config.reset_config()  #", 1, OWN + "seeded_reset()  #"),
    ("oxitest", "b"): (
        FREEZEGUN,
        "    \"\"\"Reset freezegun's global config before and after each test.\"\"\"\n",
        1,
        "    \"\"\"Reset freezegun's global config before and after each test.\"\"\"\n" + RAISE,
    ),
}

version, seed, folder = sys.argv[1:]
path, old, count, new = SEEDS[(version, seed)]
file = pathlib.Path(folder) / path
text = file.read_text()
assert text.count(old) == count, f"{version} {seed}: {old!r} found {text.count(old)} times"
text = text.replace(old, new)
if (version, seed) == ("before", "b"):
    imports = "from cases import before, case\n"
    assert text.count(imports) == 1, "the imports of the freezegun port moved"
    text = text.replace(imports, imports + "\n\n" + OWN.rstrip("\n") + "\n")
file.write_text(text)

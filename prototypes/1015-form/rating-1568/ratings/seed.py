"""Apply each seed of the rater prompt to a copy of the ports in the form, and run it under the
runner of each version. Prints what each run printed and its exit code.

python seed.py <python> [seed …]   (a python with flask and loguru)
"""

import ast
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).parent
TOP = HERE / "../.."
PORT = TOP / "rating-1457/benchmark/none"
EXTRA = TOP / "rating-1566/benchmark/none"
APP = TOP / "rating-1457/benchmark/pytest/app"
FORMS = HERE / "../forms"
FACTORY = "flaskr/test_factory.py"


def under_test_config(text: str, line: str) -> str:
    """`text` with `line` after the end of `test_config`, and `case` imported."""
    end = next(
        n.end_lineno
        for n in ast.parse(text).body
        if isinstance(n, ast.FunctionDef) and n.name == "test_config"
    )
    lines = text.splitlines(keepends=True)
    lines.insert(end, f"\n\n{line}\n")
    text = "".join(lines)
    if not re.search(r"^from cases import .*\bcase\b", text, re.M):
        text = "from cases import case\n" + text
    return text


def takes_config(text: str) -> str:
    assert text.count("def test_config()") == 1, "moved: def test_config()"
    return text.replace("def test_config()", "def test_config(**config)")


SETTINGS = 'settings = {"TESTING": True}'
ONE = "testing_on = case(test_config, **settings)"
TWO = (
    'on = {"TESTING": True}\noff = {"TESTING": False}\n'
    "testing_on = case(test_config, **on)\ntesting_off = case(test_config, **off)"
)
SEEDS = {
    "1 **settings": lambda t: under_test_config(t, f"{SETTINGS}\n{ONE}"),
    "2 **config": lambda t: under_test_config(takes_config(t), f"{SETTINGS}\n{ONE}"),
    "3 two cases": lambda t: under_test_config(t, TWO),
    # the way out of "drop": not a seed of the raters, a check of where it leads
    "1d dropped": lambda t: under_test_config(t, "testing_on = case(test_config)"),
    "3d dropped": lambda t: under_test_config(
        t, "testing_on = case(test_config)\ntesting_off = case(test_config)"
    ),
}

python = sys.argv[1]
only = sys.argv[2:]
for seed, change in SEEDS.items():
    if only and seed.split()[0] not in only:
        continue
    for form in ("bare", "add-or-drop", "drop-note"):
        work = pathlib.Path(tempfile.mkdtemp())
        shutil.copytree(PORT / "tests", work / "tests")
        shutil.copytree(EXTRA / "tests", work / "tests", dirs_exist_ok=True)
        shutil.copytree(APP, work / "app")
        for name in ("run.py", "cases.py"):
            shutil.copy(FORMS / form / name, work / name)
        seeded = work / "tests" / FACTORY
        seeded.write_text(change(seeded.read_text()))
        done = subprocess.run(
            [python, "run.py", "tests/flaskr/test_factory.py"],
            cwd=work,
            env={"PYTHONPATH": "app", "PATH": "/usr/bin:/bin", "TMPDIR": str(work)},
            capture_output=True,
            text=True,
        )
        print(f"== seed {seed}, version {form}: exit {done.returncode}")
        print(done.stdout.replace(str(work), ".") + done.stderr.replace(str(work), "."))
        shutil.rmtree(work)

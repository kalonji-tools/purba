"""Apply each seed of the rater prompt to a copy of the ports in the form, and run it under the
runner of each form. Prints what each run printed and its exit code.

python seed.py <python> [seed …]   (a python with flask and loguru)
"""

import pathlib
import shutil
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).parent
TOP = HERE / "../.."
PORT = TOP / "rating-1457/benchmark/none"
APP = TOP / "rating-1457/benchmark/pytest/app"
FORMS = HERE / "../forms"
BLOG = "flaskr/test_blog.py"
FORMAT = "loguru/test_add_option_format.py"

LEVEL_TWICE = """format_level_twice = case(
    test_format,
    message="c",
    format="{level} {message} {level}",
    expected="DEBUG c DEBUG\\n",
    writer=use(writer),
)
"""
UNPACKED = """level_twice = {
    "message": "c",
    "format": "{level} {message} {level}",
    "expected": "DEBUG c DEBUG\\n",
    "writer": use(writer),
}
format_level_twice = case(test_format, **level_twice)
"""
NO_FIELD = (
    'format_no_field = case(test_format, message="b", format="Nope", expected="Nope\\n", '
    "writer=use(writer))\n"
)
TEST_FORMAT = (
    "def test_format(message: str, format: str | Callable[..., str], expected: str, writer)"
)
MORE = """from cases import case, use
from test_add_option_format import test_format, writer

format_question = case(
    test_format, message="g", format="{message}?", expected="g?\\n", writer=use(writer)
)
"""


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, f"moved: {old[:40]!r}"
    return text.replace(old, new)


SEEDS = {
    "1 left out": (BLOG, lambda t: once(t, ', path="/1/delete")', ")")),
    "2 unpacks": (FORMAT, lambda t: once(t, LEVEL_TWICE, UNPACKED)),
    "3 near key": (BLOG, lambda t: once(t, 'auth=use(auth), path="/2/update"', 'auth=use(auth), pth="/2/update"')),
    "4 far key": (FORMAT, lambda t: once(t, NO_FIELD, NO_FIELD.replace("))\n", '), level="DEBUG")\n'))),
    "5 computed": (FORMAT, lambda t: once(t, 'expected="Message: a\\n"', 'expected="Message: {}\\n".format("a")')),
    "6 default": (FORMAT, lambda t: once(t, TEST_FORMAT, TEST_FORMAT[:-1] + "=use(writer))")),
    "7 other module": ("loguru/test_more.py", lambda _: MORE),
}

python = sys.argv[1]
only = sys.argv[2:]
for seed, (file, change) in SEEDS.items():
    if only and seed.split()[0] not in only:
        continue
    for form in ("sketch", "where", "way-out", "both"):
        work = pathlib.Path(tempfile.mkdtemp())
        shutil.copytree(PORT / "tests", work / "tests")
        shutil.copytree(APP, work / "app")
        for name in ("run.py", "cases.py"):
            shutil.copy(FORMS / form / name, work / name)
        seeded = work / "tests" / file
        seeded.write_text(change(seeded.read_text() if seeded.exists() else ""))
        done = subprocess.run(
            [python, "run.py", "tests"],
            cwd=work,
            env={"PYTHONPATH": "app", "PATH": "/usr/bin:/bin", "TMPDIR": str(work)},
            capture_output=True,
            text=True,
        )
        print(f"== seed {seed}, form {form}: exit {done.returncode}")
        print(done.stdout.replace(str(work), ".") + done.stderr.replace(str(work), "."))
        shutil.rmtree(work)

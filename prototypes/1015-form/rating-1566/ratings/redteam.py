"""Probe the claims that the raters share, on fresh copies of the ports. Prints each probe, the
lines that decide it, and the exit code.

python redteam.py <eval venv>
"""

import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).parent
TOP = HERE / "../.."
K = TOP / "rating-1457/benchmark"
X = HERE / "../benchmark"
FORMS = HERE / "../forms"
V = pathlib.Path(sys.argv[1])
FACTORY = "tests/flaskr/test_factory.py"


def project(which: str, version: str = "") -> pathlib.Path:
    work = pathlib.Path(tempfile.mkdtemp())
    shutil.copytree(K / which, work, dirs_exist_ok=True, ignore=shutil.ignore_patterns("__pycache__"))
    shutil.copytree(X / which, work, dirs_exist_ok=True)
    if version:
        shutil.copytree(K / "pytest/app", work / "app")
        for name in ("run.py", "cases.py"):
            shutil.copy(FORMS / version / name, work / name)
    return work


def run(work: pathlib.Path, cmd: list[str], keep: str) -> None:
    done = subprocess.run(
        cmd, cwd=work, env={"PYTHONPATH": "app", "PATH": "/usr/bin:/bin", "TMPDIR": str(work)},
        capture_output=True, text=True,
    )
    out = (done.stdout + done.stderr).replace(str(work), ".")
    for line in out.splitlines():
        if re.search(keep, line):
            print("   ", line.strip()[:200])
    print(f"    exit {done.returncode}")
    shutil.rmtree(work)


def edit(work: pathlib.Path, old: str, new: str, below: str = "") -> None:
    path = work / FACTORY
    text = path.read_text()
    assert text.count(old) == 1, f"moved: {old!r}"
    text = text.replace(old, new)
    if below:
        text = text.replace("\n\ndef test_hello", f"\n\n{below}\n\n\ndef test_hello")
        if not re.search(r"^from cases import .*\bcase\b", text, re.M):
            text = "from cases import case\n" + text
    path.write_text(text)


FORM_KEEP = r"KeyError|passed ·|refused|no input|runner"
for version in ("bare", "says-none", "says-add"):
    print(f"== {version}: def test_config(**config), no case")
    w = project("none", version)
    edit(w, "def test_config()", "def test_config(**config)")
    run(w, [str(V / "bin/python"), "run.py", FACTORY], FORM_KEEP)
    print(f"== {version}: def test_config(TESTING, **config), testing_on = case(test_config, TESTING=True)")
    w = project("none", version)
    edit(w, "def test_config()", "def test_config(TESTING, **config)", "testing_on = case(test_config, TESTING=True)")
    run(w, [str(V / "bin/python"), "run.py", FACTORY], FORM_KEEP)

print("== says-add: the way out of seed 1 followed, def test_config(testing), testing never read")
w = project("none", "says-add")
edit(w, "def test_config()", "def test_config(testing)", "testing_on = case(test_config, testing=True)")
run(w, [str(V / "bin/python"), "run.py", FACTORY], FORM_KEEP)

print('== pytest: seed 2, parametrize(("testing", "expected"), [(True, True)])')
w = project("pytest")
edit(w, "def test_config():", '@pytest.mark.parametrize(("testing", "expected"), [(True, True)])\ndef test_config():')
(w / FACTORY).write_text("import pytest\n" + (w / FACTORY).read_text())
run(w, [str(V / "bin/pytest"), "-q", "-p", "no:cacheprovider", FACTORY], r"uses no argument|error")

print("== oxitest: seed 1 with one case, @oxi.parametrize(testing_on=Config(testing=True))")
w = project("oxitest")
edit(
    w,
    "def test_config():",
    "@dataclass(frozen=True)\nclass Config:\n    testing: bool\n\n\n"
    "@oxi.parametrize(testing_on=Config(testing=True))\ndef test_config():",
)
(w / FACTORY).write_text(
    "from dataclasses import dataclass\n\nimport oxitest as oxi\n" + (w / FACTORY).read_text()
)
run(w, [str(V / "bin/oxitest"), "--color=never"], r"single-case|abort|TypeError|passed")

print("== the versions differ only in these lines of run.py")
for a, b in (("bare", "says-none"), ("says-none", "says-add")):
    diff = subprocess.run(["diff", FORMS / a / "run.py", FORMS / b / "run.py"], capture_output=True, text=True)
    print(f"   {a} vs {b}: hunks", re.findall(r"^\d+(?:,\d+)?[acd]\d+(?:,\d+)?$", diff.stdout, re.M))
same = all((FORMS / v / f).read_text() == (FORMS / "bare" / f).read_text() for v in ("says-none", "says-add") for f in ("FORM.md", "cases.py"))
print(f"   FORM.md and cases.py the same in each version: {same}")
print("== the rules sheet promises a --seed line for a refused case")
for n, line in enumerate((FORMS / "bare/FORM.md").read_text().splitlines(), 1):
    if "A failed or refused case says how to repeat" in line:
        print(f"    FORM.md:{n}: {line.strip()[:120]}")

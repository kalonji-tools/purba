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
X = TOP / "rating-1566/benchmark"
FORMS = HERE / "../forms"
VERSIONS = ("bare", "add-or-drop", "drop-note")
V = pathlib.Path(sys.argv[1])
FACTORY = "tests/flaskr/test_factory.py"
ONE = 'settings = {"TESTING": True}\ntesting_on = case(test_config, **settings)'
KEEP = r"unpacks|no input|same-inputs|cases:|--seed|Traceback"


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


def form(version: str, signature: str, below: str, file: str = FACTORY) -> None:
    print(f"== {version}: def test_config({signature}); {below!r}")
    w = project("none", version)
    edit(w, "def test_config()", f"def test_config({signature})", below)
    run(w, [str(V / "bin/python"), "run.py", file], KEEP)


for version in VERSIONS:  # the seeds, with the whole folder, so the count shows what else ran
    form(version, "", ONE, "tests")
    form(version, "**config", ONE, "tests")
form("drop-note", "*args", 'values = (True,)\ntesting_on = case(test_config, *values)')
form("drop-note", "", f"values = (True,)\n{ONE.replace('**settings', '*values, **settings')}")
form("add-or-drop", "TESTING", ONE)  # "add" alone
form("add-or-drop", "TESTING", "testing_on = case(test_config, TESTING=True)")  # add, then name
form("bare", "", "testing_on = case(test_config, )")  # bare, followed as it reads
form("add-or-drop", "", "testing_on = case(test_config)")  # "drop" on one case
form("add-or-drop", "", "testing_on = case(test_config)\ntesting_off = case(test_config)")  # on two

print("== the runner holds the keys that a case unpacks, as it runs")
w = project("none", "bare")
done = subprocess.run(
    [str(V / "bin/python"), "-c", "from cases import case\nprint(case(print, **{'TESTING': True}).inputs)"],
    cwd=w, capture_output=True, text=True,
)
print("   ", done.stdout.strip() or done.stderr.strip()[-200:])
shutil.rmtree(w)

for n, decorator in enumerate(('parametrize("TESTING", [True])', 'parametrize("TESTING", [True, False])'), 1):
    for signature in ("", "**config") if n == 1 else ("",):
        print(f"== pytest: @pytest.mark.{decorator} on def test_config({signature})")
        w = project("pytest")
        edit(w, "def test_config():", f"@pytest.mark.{decorator}\ndef test_config({signature}):")
        (w / FACTORY).write_text("import pytest\n" + (w / FACTORY).read_text())
        run(w, [str(V / "bin/pytest"), "-q", "-p", "no:cacheprovider", "tests"], r"uses no argument|error|passed")

for signature in ("", "**config"):
    print(f"== oxitest: two cases of a Config(TESTING) on def test_config({signature})")
    w = project("oxitest")
    edit(
        w,
        "def test_config():",
        "@dataclass(frozen=True)\nclass Config:\n    TESTING: bool\n\n\n"
        "@oxi.parametrize(testing_on=Config(TESTING=True), testing_off=Config(TESTING=False))\n"
        f"def test_config({signature}):",
    )
    (w / FACTORY).write_text("from dataclasses import dataclass\n\nimport oxitest as oxi\n" + (w / FACTORY).read_text())
    run(w, [str(V / "bin/oxitest"), "--color=never"], r"_runners|test_factory|TypeError|passed")

print("== the versions differ only in these lines of run.py")
for a, b in zip(VERSIONS, VERSIONS[1:]):
    diff = subprocess.run(["diff", FORMS / a / "run.py", FORMS / b / "run.py"], capture_output=True, text=True)
    print(f"   {a} vs {b}: hunks", re.findall(r"^\d+(?:,\d+)?[acd]\d+(?:,\d+)?$", diff.stdout, re.M))
same = all((FORMS / v / f).read_text() == (FORMS / "bare" / f).read_text() for v in VERSIONS for f in ("FORM.md", "cases.py"))
print(f"   FORM.md and cases.py the same in each version: {same}")
for n, line in enumerate((FORMS / "bare/FORM.md").read_text().splitlines(), 1):
    if "A failed or refused case says how to repeat" in line or "same-inputs" in line:
        print(f"    FORM.md:{n}: {line.strip()[:120]}")

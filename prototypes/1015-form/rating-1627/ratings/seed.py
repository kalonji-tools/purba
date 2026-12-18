"""Apply each seed of the rater prompt to a copy of the code under test, and run each version on it.
loguru and click sit in each version's `app/`, copied from the venv, so a seed edits the code under
test and no test. Prints what each run printed and its exit code.

python seed.py <python> [seed number …]   (the python of the rating's venv)
"""

import pathlib
import shutil
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).parent
TOP = HERE / ".."
BENCH = TOP / "../rating-1457/benchmark"
PORTS = TOP / "ports"
FORMS = TOP / "forms"
VERSIONS = ("pytest", "oxitest", "main", "containers")


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, f"moved: {old[:40]!r}"
    return text.replace(old, new)


def lay(version: str, work: pathlib.Path, site: pathlib.Path) -> None:
    """The tests of `version` under work/tests, and loguru and click under work/app."""
    loguru = {"pytest": "pytest", "oxitest": "oxitest"}.get(version, "none")
    shutil.copytree(BENCH / loguru / "tests/loguru", work / "tests/loguru")
    shutil.copytree(PORTS / version / "tests/click", work / "tests/click")
    if version == "oxitest":
        shutil.copy(BENCH / "oxitest/pyproject.toml", work)
    if version in ("main", "containers"):
        for name in ("run.py", "cases.py"):
            shutil.copy(FORMS / version / name, work / name)
    for package in ("loguru", "click"):
        shutil.copytree(site / package, work / "app" / package)


def edit(work: pathlib.Path, path: str, old: str, new: str) -> None:
    file = work / "app" / path
    file.write_text(once(file.read_text(), old, new))


SEEDS = {
    "1 a range with no maximum shows x>1": lambda w: edit(
        w, "click/types.py", 'op = ">" if self.min_open else ">="', 'op = ">" if self.min_open else ">"'
    ),
    "2 an option that is not required shows required": lambda w: edit(
        w, "click/core.py", "        if self.required:\n            extra[\"required\"]", "        if not self.required:\n            extra[\"required\"]"
    ),
}

python = pathlib.Path(sys.argv[1])
site = pathlib.Path(
    subprocess.check_output([python, "-c", "import loguru, os; print(os.path.dirname(os.path.dirname(loguru.__file__)))"], text=True).strip()
)
wanted = sys.argv[2:]
commands = {
    "pytest": [str(python), "-m", "pytest", "-v", "-p", "no:cacheprovider", "tests"],
    "oxitest": [str(python.parent / "oxitest"), "-vv", "--color=never"],
    "main": [str(python), "run.py", "tests"],
    "containers": [str(python), "run.py", "tests"],
}
for seed, change in [("0 no seed", lambda w: None), *SEEDS.items()]:
    if wanted and seed.split()[0] not in wanted:
        continue
    for version in VERSIONS:
        work = pathlib.Path(tempfile.mkdtemp())
        lay(version, work, site)
        change(work)
        done = subprocess.run(
            commands[version],
            cwd=work,
            env={"PYTHONPATH": "app", "PATH": "/usr/bin:/bin", "TMPDIR": str(work)},
            capture_output=True,
            text=True,
        )
        print(f"== seed {seed}, version {version}: exit {done.returncode}")
        print(done.stdout.replace(str(work), ".") + done.stderr.replace(str(work), "."))
        shutil.rmtree(work)

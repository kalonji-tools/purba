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
VERSIONS = ("pytest", "oxitest", "main", "named-expected")


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, f"moved: {old[:40]!r}"
    return text.replace(old, new)


def lay(version: str, work: pathlib.Path, site: pathlib.Path) -> None:
    """The tests of `version` under work/tests, and loguru and click under work/app. loguru's
    test_add_option_format.py is the benchmark's, the same in both versions of the form."""
    bench = {"pytest": "pytest", "oxitest": "oxitest"}.get(version, "none")
    shutil.copytree(BENCH / bench / "tests/loguru", work / "tests/loguru")
    shutil.copytree(PORTS / version / "tests", work / "tests", dirs_exist_ok=True)
    if version == "oxitest":
        shutil.copy(BENCH / "oxitest/pyproject.toml", work)
    if version in ("main", "named-expected"):
        for name in ("run.py", "cases.py"):
            shutil.copy(FORMS / version / name, work / name)
    for package in ("loguru", "click"):
        shutil.copytree(site / package, work / "app" / package)


def edit(work: pathlib.Path, path: str, old: str, new: str) -> None:
    file = work / "app" / path
    file.write_text(once(file.read_text(), old, new))


def no_string_gives_type_error(work: pathlib.Path) -> None:
    edit(
        work,
        "loguru/_logger.py",
        "            with try_formatting(KeyError, IndexError, AttributeError, ValueError):\n",
        "            with try_formatting(TypeError, KeyError, IndexError, AttributeError, ValueError):\n",
    )
    edit(
        work,
        "loguru/_logger.py",
        '                log_record["message"] = message.format(*args, **kwargs)\n',
        '                log_record["message"] = str.format(message, *args, **kwargs)\n',
    )


SEEDS = {
    "1 a message that is no string gives the cause TypeError without colors": no_string_gives_type_error,
    "2 the line of a bar ends with no %": lambda w: edit(
        w,
        "click/_termui_impl.py",
        '        return f"{int(self.pct * 100): 4}%"[1:]\n',
        '        return f"{int(self.pct * 100): 4}"[1:]\n',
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
    "named-expected": [str(python), "run.py", "tests"],
}
for seed, change in [("0 no seed", lambda w: None), *SEEDS.items()]:
    if wanted and seed.split()[0] not in wanted:
        continue
    for version in VERSIONS:
        if not (PORTS / version / "tests").is_dir():
            print(f"== seed {seed}, version {version}: no port yet\n")
            continue
        work = pathlib.Path(tempfile.mkdtemp())
        lay(version, work, site)
        change(work)
        done = subprocess.run(
            commands[version],
            cwd=work,
            # click imports _termui_impl inside a case, and the form's tree watch counts its .pyc
            env={"PYTHONDONTWRITEBYTECODE": "1", "PYTHONPATH": "app", "PATH": "/usr/bin:/bin", "TMPDIR": str(work)},
            capture_output=True,
            text=True,
        )
        print(f"== seed {seed}, version {version}: exit {done.returncode}")
        print(done.stdout.replace(str(work), ".") + done.stderr.replace(str(work), "."))
        shutil.rmtree(work)

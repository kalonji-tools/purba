"""Apply each seed of the rater prompt to a copy of the ports in the form, and run it under the
runner of each version. Prints what each run printed and its exit code.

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

CLASS = "class App(Samples[Flask], Fingerprints[Flask]):\n"
SAMPLE = "    def sample(self) -> Flask:\n"
RETURN = "        return app\n"
CLEANUP = "        yield app\n\n        os.close(self.db_fd)\n        os.unlink(db_path)\n"
IMPORT = "import tempfile\n"
DISCARD = (
    "    def discard(self, value: Flask, /) -> None:\n"
    "        # close and remove the temporary database\n"
    "        os.close(self.db_fd)\n"
    '        os.unlink(value.config["DATABASE"])\n\n'
)


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, f"moved: {old[:40]!r}"
    return text.replace(old, new)


def seed_both(text: str) -> str:
    text = once(text, "from cases import Fingerprints,", "from cases import Checkpoints, Fingerprints,")
    return once(text, CLASS, "class App(Samples[Flask], Checkpoints[Flask, int], Fingerprints[Flask]):\n")


def seed_no_prints(text: str) -> str:
    return once(text, CLASS, "class App(Samples[Flask]):\n")


def seed_misspelled(text: str) -> str:
    return once(text, "    def discard(self, value: Flask, /)", "    def dicard(self, value: Flask, /)")


def seed_pytest_fixture(text: str) -> str:
    text = once(text, IMPORT, IMPORT + "from collections.abc import Iterator\n")
    text = once(text, SAMPLE, "    def sample(self) -> Iterator[Flask]:\n")
    text = once(text, RETURN, CLEANUP)
    return once(text, DISCARD, "")


SEEDS = {
    "1 both bases": seed_both,
    "2 no Fingerprints": seed_no_prints,
    "3 misspelled": seed_misspelled,
    "4 pytest's fixture": seed_pytest_fixture,
    "5 seeds 2 and 3": lambda text: seed_misspelled(seed_no_prints(text)),
}

python = sys.argv[1]
only = sys.argv[2:]
for seed, change in SEEDS.items():
    if only and seed.split()[0] not in only:
        continue
    for form in ("main", "each", "exact", "both"):
        work = pathlib.Path(tempfile.mkdtemp())
        shutil.copytree(PORT / "tests", work / "tests")
        shutil.copytree(APP, work / "app")
        for name in ("run.py", "cases.py"):
            shutil.copy(FORMS / form / name, work / name)
        seeded = work / "tests" / "flaskr/test_blog.py"
        seeded.write_text(change(seeded.read_text()))
        done = subprocess.run(
            [python, "run.py", "tests"],
            cwd=work,
            env={"PYTHONPATH": "app", "PATH": "/usr/bin:/bin", "TMPDIR": str(work)},
            capture_output=True,
            text=True,
        )
        print(f"== seed {seed}, version {form}: exit {done.returncode}")
        print(done.stdout.replace(str(work), ".") + done.stderr.replace(str(work), "."))
        shutil.rmtree(work)

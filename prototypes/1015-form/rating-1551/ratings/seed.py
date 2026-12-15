"""Apply each seed of the rater prompt to a copy of the ports in the form, and run it under the
runner of each form. Prints what each run printed and its exit code.

python seed.py <python>   (a python with flask and loguru)
"""

import hashlib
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
PASTE = (HERE / "PASTE_stock.py").read_text()

CLASS = "class App(Samples[Flask], Fingerprints[Flask]):\n"
SAMPLE = "    def sample(self) -> Flask:\n"
RETURN = "        return app\n"
CLEANUP = "        yield app\n\n        os.close(self.db_fd)\n        os.unlink(db_path)\n"
IMPORT = "import tempfile\n"
POST = '    client.post("/create", data={"title": "created", "body": ""})\n'
RENAME = (
    "    with sqlite3.connect(users) as users_db:\n"
    "        users_db.execute(\"update users set name = 'other' where id = 1\")\n"
)


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, f"moved: {old[:40]!r}"
    return text.replace(old, new)


def seed_changed(text: str) -> str:
    text = once(text, "\nwith open(", "\n" + PASTE + "\n\nwith open(")
    for test in ("test_create", "test_update"):
        text = once(text, f"def {test}(\n", f"def {test}(\n    users: Path = use(UsersDb),\n")
    return once(text, POST, POST + RENAME)


def seed_both(text: str) -> str:
    text = once(text, "from cases import Fingerprints,", "from cases import Checkpoints, Fingerprints,")
    return once(text, CLASS, "class App(Samples[Flask], Checkpoints[Flask, int], Fingerprints[Flask]):\n")


def seed_prints_only(text: str) -> str:
    return once(text, CLASS, "class App(Fingerprints[Flask]):\n")


def seed_no_prints(text: str) -> str:
    return once(text, CLASS, "class App(Samples[Flask]):\n")


def seed_lacks(text: str) -> str:
    return once(text, "    def discard(self, value: Flask, /)", "    def dicard(self, value: Flask, /)")


def seed_async(text: str) -> str:
    return once(text, SAMPLE, "    async def sample(self) -> Flask:\n")


def seed_yields(text: str) -> str:
    text = once(text, IMPORT, IMPORT + "from collections.abc import Iterator\n")
    text = once(text, SAMPLE, "    def sample(self) -> Iterator[Flask]:\n")
    return once(text, RETURN, CLEANUP)


def seed_async_gen(text: str) -> str:
    text = once(text, IMPORT, IMPORT + "from collections.abc import AsyncIterator\n")
    text = once(text, SAMPLE, "    async def sample(self) -> AsyncIterator[Flask]:\n")
    return once(text, RETURN, CLEANUP)


SEEDS = {
    "1 changed": seed_changed,
    "2 both": seed_both,
    "3 prints only": seed_prints_only,
    "4 no prints": seed_no_prints,
    "5 lacks": seed_lacks,
    "6 async": seed_async,
    "7 yields": seed_yields,
    "8 async gen": seed_async_gen,
}

python = sys.argv[1]
only = sys.argv[2:]
for seed, change in SEEDS.items():
    if only and seed.split()[0] not in only:
        continue
    for form in ("sketch", "where", "way-out", "both"):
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
        print(f"== seed {seed}, form {form}: exit {done.returncode}")
        print(done.stdout.replace(str(work), ".") + done.stderr.replace(str(work), "."))
        key = hashlib.sha256(str(seeded.resolve()).encode()).hexdigest()[:12]
        pathlib.Path(f"/tmp/users-{key}.db").unlink(missing_ok=True)  # the paste's shared database
        shutil.rmtree(work)

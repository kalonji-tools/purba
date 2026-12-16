"""Apply each seed of the rater prompt to a copy of flaskr's port in the form, and run it under the
runner of each version. Prints what each run printed and its exit code.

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
PASTE = (TOP / "rating-1534/ratings/PASTE_stock.py").read_text()

DELETE = '            db.execute("delete from users where id > ?", (mark,))\n'
FINGERPRINT = '            return list(db.execute("select id, name from users order by id"))\n'


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, f"moved: {old[:40]!r}"
    return text.replace(old, new)


def with_stock(text: str) -> str:
    text = once(text, "\nwith open(", "\n" + PASTE + "\n\nwith open(")
    for test in ("test_create", "test_update"):
        text = once(text, f"def {test}(\n", f"def {test}(\n    users: Path = use(UsersDb),\n")
    return text


def seed_discard(text: str) -> str:
    return once(text, "os.unlink(value.config", "os.unlik(value.config")


def seed_restore(text: str) -> str:
    return once(with_stock(text), DELETE, DELETE.replace("db.execute", "db.excute"))


def seed_fingerprint(text: str) -> str:
    text = once(with_stock(text), DELETE, DELETE + "        self.restored = True\n")
    sign = "    def fingerprint(self, value: Path, /) -> object:\n"
    text = once(text, sign, "    restored = False\n\n" + sign)
    return once(
        text,
        FINGERPRINT,
        FINGERPRINT.replace("db.execute", "(db.excute if self.restored else db.execute)"),
    )


def seed_note(text: str) -> str:
    return once(
        with_stock(text),
        DELETE,
        "            try:\n"
        '                db.execute("delete from user where id > ?", (mark,))\n'
        "            except sqlite3.OperationalError as error:\n"
        '                error.add_note("restore deletes the rows that the case added to users")\n'
        "                raise\n",
    )


SEEDS = {
    "1 discard": seed_discard,
    "2 restore": seed_restore,
    "3 fingerprint": seed_fingerprint,
    "4 note": seed_note,
}

python = sys.argv[1]
for seed, change in SEEDS.items():
    for version in ("bare", "main", "end"):
        work = pathlib.Path(tempfile.mkdtemp())
        shutil.copytree(PORT / "tests/flaskr", work / "tests/flaskr")
        shutil.copytree(APP, work / "app")
        for name in ("run.py", "cases.py"):
            shutil.copy(FORMS / version / name, work / name)
        blog = work / "tests/flaskr/test_blog.py"
        blog.write_text(change(blog.read_text()))
        done = subprocess.run(
            [python, "run.py", "tests"],
            cwd=work,
            env={"PYTHONPATH": "app", "PATH": "/usr/bin:/bin", "TMPDIR": str(work)},
            capture_output=True,
            text=True,
        )
        print(f"== seed {seed}, version {version}: exit {done.returncode}")
        print(done.stdout.replace(str(work), ".") + done.stderr.replace(str(work), "."))
        key = hashlib.sha256(str(blog.resolve()).encode()).hexdigest()[:12]
        pathlib.Path(f"/tmp/users-{key}.db").unlink(missing_ok=True)  # the paste's shared_db
        shutil.rmtree(work)

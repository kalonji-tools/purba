"""Apply each seed of the rater prompt to a copy of flaskr's port in the form, and run it under the
runner of each form. Prints what each run printed and its exit code.

python seed.py <python>   (a python with flask and loguru)
"""

import pathlib
import re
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

APP_FUNCTION = '''def app() -> Iterator[Flask]:
    """Create and configure a new app instance for each case."""
    db_fd, db_path = tempfile.mkstemp()
    app = create_app({"TESTING": True, "DATABASE": db_path})
    with app.app_context():
        init_db()
        get_db().executescript(_data_sql)

    yield app

    os.close(db_fd)
    os.unlink(db_path)
'''
UNLINK = '        os.unlink(value.config["DATABASE"])\n'


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, f"moved: {old[:40]!r}"
    return text.replace(old, new)


def with_stock(text: str) -> str:
    text = once(text, "\nwith open(", "\n" + PASTE + "\n\nwith open(")
    for test in ("test_create", "test_update"):
        text = once(text, f"def {test}(\n", f"def {test}(\n    users: Path = use(UsersDb),\n")
    return text


def seed_yields(text: str) -> str:
    text = re.sub(r"class App\(.*?        return users, posts\n", APP_FUNCTION, text, flags=re.S)
    text = once(text, "import tempfile\n", "import tempfile\nfrom collections.abc import Iterator\n")
    return text.replace("use(App)", "use(app)")


def seed_discard(text: str) -> str:
    return once(text, UNLINK, UNLINK + UNLINK)


def seed_restore(text: str) -> str:
    return once(with_stock(text), '"delete from users where', '"delete from user where')


def seed_fingerprint(text: str) -> str:
    text = once(
        with_stock(text),
        "            db.execute(\"delete from users where id > ?\", (mark,))\n",
        "            db.execute(\"delete from users where id > ?\", (mark,))\n"
        "        self.restored = True\n",
    )
    return once(
        text,
        "    def fingerprint(self, value: Path, /) -> object:\n        with sqlite3",
        "    restored = False\n\n"
        "    def fingerprint(self, value: Path, /) -> object:\n"
        "        if self.restored:\n"
        "            raise RuntimeError(\"seeded\")\n"
        "        with sqlite3",
    )


SEEDS = {
    "1 yields": seed_yields,
    "2 discard": seed_discard,
    "3 restore": seed_restore,
    "4 fingerprint": seed_fingerprint,
}

python = sys.argv[1]
for seed, change in SEEDS.items():
    for form in ("sketch", "where", "bases"):
        work = pathlib.Path(tempfile.mkdtemp())
        shutil.copytree(PORT / "tests/flaskr", work / "tests/flaskr")
        shutil.copytree(APP, work / "app")
        for name in ("run.py", "cases.py"):
            shutil.copy(FORMS / form / name, work / name)
        blog = work / "tests/flaskr/test_blog.py"
        blog.write_text(change(blog.read_text()))
        done = subprocess.run(
            [python, "run.py", "tests"],
            cwd=work,
            env={"PYTHONPATH": "app", "PATH": "/usr/bin:/bin"},
            capture_output=True,
            text=True,
        )
        print(f"== seed {seed}, form {form}: exit {done.returncode}")
        print(done.stdout.replace(str(work), ".") + done.stderr.replace(str(work), "."))
        shutil.rmtree(work)

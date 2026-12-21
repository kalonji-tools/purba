"""Apply each seed of the rater prompt to a copy of flaskr's port in the form, and run it under the
runner of each version. Prints what each run printed and its exit code.

python seed.py <python>   (a python with flask and loguru)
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

POST_COUNT = '''

def post_count(db):
    """The number of posts."""
    return db.execute("SELECT COUNT(id) FROM post").fetchone()[0] > 0
'''
UPDATE_READ = '        post = db.execute("SELECT * FROM post WHERE id = 1").fetchone()\n'
UPDATE_CHECK = '        assert page.status_code == 200\n        assert post["title"] == "updated"\n'
CREATE_READ = '        count = db.execute("SELECT COUNT(id) FROM post").fetchone()[0]\n'
CREATE_CHECK = "        assert count == 2\n"


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, f"moved: {old[:40]!r}"
    return text.replace(old, new)


def seed_count(blog: str, db: str) -> tuple[str, str]:
    """1: `post_count` returns `count > 0`, a bool, and `test_update` checks `count == 1`."""
    blog = once(blog, "from flaskr.db import get_db, init_db", "from flaskr.db import get_db, init_db, post_count")
    count = "        count = post_count(db)\n"
    check = "        assert count == 1\n"
    blog = once(blog, UPDATE_READ + UPDATE_CHECK, UPDATE_READ + count + UPDATE_CHECK + check)
    return blog, db + POST_COUNT


def seed_exists(blog: str, db: str) -> tuple[str, str]:
    """2: `test_create` reads `SELECT EXISTS(…)`, which sqlite gives as 1, and checks `== True`."""
    read = (
        "        created = db.execute(\n"
        "            \"SELECT EXISTS(SELECT 1 FROM post WHERE title = 'created')\"\n"
        "        ).fetchone()[0]\n"
    )
    blog = once(blog, CREATE_READ, CREATE_READ + read)
    blog = once(blog, CREATE_CHECK, CREATE_CHECK + "        assert created == True\n")
    return blog, db


SEEDS = {"1 a count that is a bool": seed_count, "2 a flag that sqlite gives as 1": seed_exists}

python = sys.argv[1]
for seed, change in [("0 no seed", lambda blog, db: (blog, db)), *SEEDS.items()]:
    for version in ("python", "bool"):
        work = pathlib.Path(tempfile.mkdtemp())
        shutil.copytree(PORT / "tests/flaskr", work / "tests/flaskr")
        shutil.copytree(APP, work / "app")
        for name in ("run.py", "cases.py"):
            shutil.copy(FORMS / version / name, work / name)
        blog, db = work / "tests/flaskr/test_blog.py", work / "app/flaskr/db.py"
        new_blog, new_db = change(blog.read_text(), db.read_text())
        blog.write_text(new_blog)
        db.write_text(new_db)
        done = subprocess.run(
            [python, "run.py", "tests"],
            cwd=work,
            env={"PYTHONPATH": "app", "PATH": "/usr/bin:/bin", "TMPDIR": str(work)},
            capture_output=True,
            text=True,
        )
        print(f"== seed {seed}, version {version}: exit {done.returncode}")
        print(done.stdout.replace(str(work), ".") + done.stderr.replace(str(work), "."))
        shutil.rmtree(work)

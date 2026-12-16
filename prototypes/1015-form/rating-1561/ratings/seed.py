"""Apply each seed of the rater prompt to a copy of the ports in the form, and run it under the
runner of each version. Prints what each run printed and its exit code.

python seed.py <python> [seed number …]   (a python with flask and loguru)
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

CREATE_APP = '        app = create_app({"TESTING": True, "DATABASE": db_path})\n'


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, f"moved: {old[:40]!r}"
    return text.replace(old, new)


def seed_fixture(text: str) -> str:
    return once(text, "    return app.test_client()\n", "    return app.test_clint()\n")


def seed_stock(text: str) -> str:
    return once(
        text,
        "            get_db().executescript(_data_sql)\n",
        "            get_db().executscript(_data_sql)\n",
    )


def seed_act(text: str) -> str:
    return once(text, '    logged_out = client.get("/")\n', '    logged_out = clinet.get("/")\n')


def seed_import(text: str) -> str:
    return once(text, "from flaskr import create_app\n", "from flaskr import create_ap\n")


def seed_note(text: str) -> str:
    return once(
        text,
        CREATE_APP,
        CREATE_APP + "        try:\n"
        '            self.path = app.config["DATABSE"]\n'
        "        except KeyError as error:\n"
        '            error.add_note("create_app sets DATABASE from the test config")\n'
        "            raise\n",
    )


def seed_wrong_guess(text: str) -> str:
    return once(text, '    index = client.get("/")\n', '    index = client.fetch("/")\n')


SEEDS = {
    "1 fixture": seed_fixture,
    "2 stock": seed_stock,
    "3 act": seed_act,
    "4 import": seed_import,
    "5 note": seed_note,
    "6 wrong guess": seed_wrong_guess,
}

python, only = sys.argv[1], sys.argv[2:]
for seed, change in SEEDS.items():
    if only and seed.split()[0] not in only:
        continue
    for version in ("main", "python", "own"):
        work = pathlib.Path(tempfile.mkdtemp())
        shutil.copytree(PORT / "tests", work / "tests")
        shutil.copytree(APP, work / "app")
        for name in ("run.py", "cases.py"):
            shutil.copy(FORMS / version / name, work / name)
        seeded = work / "tests/flaskr/test_blog.py"
        seeded.write_text(change(seeded.read_text()))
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

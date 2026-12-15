"""Apply each seed of the rater prompt to a copy of the ports in the form, and run it under the
runner of each form. Prints what each run printed and its exit code. Before ../rules/derive.py has
written ../forms/, it runs the runner of ../../run.py alone.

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
BLOG = "flaskr/test_blog.py"

CLIENT = '''def client(app: Flask = use(App)) -> FlaskClient:
    """A test client for the app."""
    return app.test_client()
'''
LOAD = """        # create the database and load test data
        with app.app_context():
            init_db()
            get_db().executescript(_data_sql)

        return app
"""
DISCARD = """        os.close(self.db_fd)
        os.unlink(value.config["DATABASE"])
"""
CREATE = (
    "def test_create(\n    client: FlaskClient = use(client), auth: AuthActions = use(auth), "
    "app: Flask = use(App)\n"
)
CLASS = '''class App(Samples[Flask], Fingerprints[Flask]):
    """The `app` fixture of conftest.py. Its database file lives outside the process: a stock."""
'''
INIT = (
    CLASS
    + """
    def __init__(self, config: dict[str, object] | None = None) -> None:
        self.config = config or {}
"""
)
DATABASE = '''def database() -> str:
    """The database file of conftest.py's `app`, removed after the case."""
    db_fd, db_path = tempfile.mkstemp()
    yield db_path
    os.close(db_fd)
    os.unlink(db_path)


'''


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, f"moved: {old[:50]!r}"
    return text.replace(old, new)


def configured(text: str, given: str) -> str:
    text = once(text, CLASS, INIT)
    text = once(text, '"DATABASE": db_path}', '"DATABASE": db_path, **self.config}')
    return once(text, CREATE, CREATE.replace("use(App)\n", f"use(App, {given})\n"))


def moved(text: str, work: pathlib.Path) -> str:
    start = text.index("class App(")
    end = text.index("def test_index(")
    head = text[: text.index("# read in SQL")]
    sql = text[text.index("# read in SQL") : start]
    body = once(
        text[start:end],
        "def auth(client: FlaskClient = use(client))",
        "def auth(client: FlaskClient = use(client, use(App)))",
    )
    (work / "tests/flaskr/fixtures.py").write_text(head + sql + body)
    return text[:start] + "from fixtures import App, AuthActions, auth, client\n\n\n" + text[end:]


SEEDS = {
    "1 async fixture": lambda t, w: once(t, "def client(", "async def client("),
    "2 fixture gives a coroutine": lambda t, w: once(
        t,
        CLIENT,
        "async def open_client(app: Flask) -> FlaskClient:\n    return app.test_client()\n\n\n"
        + CLIENT.replace("return app.test_client()", "return open_client(app)"),
    ),
    "3 sample gives a coroutine": lambda t, w: once(
        once(t, LOAD, "        return load_data(app)\n"),
        "class App(",
        "async def load_data(app: Flask) -> Flask:\n"
        + LOAD.replace("        ", "    ", 1).replace("\n        ", "\n    ")
        + "\n\nclass App(",
    ),
    "4 discard gives a coroutine": lambda t, w: once(
        once(t, DISCARD, "        return close_database(self.db_fd, value)\n"),
        "class App(",
        "async def close_database(db_fd: int, app: Flask) -> None:\n"
        '    os.close(db_fd)\n    os.unlink(app.config["DATABASE"])\n\n\nclass App(',
    ),
    "5 key not taken": lambda t, w: once(
        t,
        'login_required_create = case(test_login_required, client=use(client), path="/create")',
        'login_required_create = case(test_login_required, client=use(client, ap=use(App)), '
        'path="/create")',
    ),
    "6 stock parameter set": lambda t, w: configured(t, 'config={"SECRET_KEY": "other"}'),
    "7 by position, to a stock": lambda t, w: configured(t, '{"SECRET_KEY": "other"}'),
    "8 deeper fixture yields": lambda t, w: once(
        once(t, "class App(", DATABASE + "class App("),
        CLASS,
        CLASS
        + "\n    def __init__(self, db_path: str = use(database)) -> None:\n"
        "        self.db_path = db_path\n",
    ),
    "9 by position, in another file": moved,
}

python = sys.argv[1]
only = sys.argv[2:]
forms = ["sketch", "where", "way-out", "both"] if FORMS.is_dir() else ["runner"]
for seed, change in SEEDS.items():
    if only and seed.split()[0] not in only:
        continue
    for form in forms:
        work = pathlib.Path(tempfile.mkdtemp())
        shutil.copytree(PORT / "tests", work / "tests")
        shutil.copytree(APP, work / "app")
        for name in ("run.py", "cases.py"):
            shutil.copy(TOP / name if form == "runner" else FORMS / form / name, work / name)
        seeded = work / "tests" / BLOG
        seeded.write_text(change(seeded.read_text(), work))
        done = subprocess.run(
            [python, "run.py", "tests"],
            cwd=work,
            env={"PYTHONPATH": "app", "PATH": "/usr/bin:/bin", "TMPDIR": str(work)},
            capture_output=True,
            text=True,
        )
        print(f"== seed {seed}, form {form}: exit {done.returncode}")
        print(done.stdout.replace(str(work), ".") + done.stderr.replace(str(work), "."))
        shutil.rmtree(work)

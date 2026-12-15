"""Apply each seed of the rater prompt to a copy of the ports in the form, and run it under the
runner of each form. Prints what each run printed and its exit code.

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

CLIENT = "def client(app: Flask = use(App)) -> FlaskClient:\n"
TEST_CLIENT = "    return app.test_client()\n"
VALIDATE = (
    'validate_create = case(test_create_update_validate, client=use(client), auth=use(auth), '
    'path="/create")\n'
)
CREATE_APP = '        app = create_app({"TESTING": True, "DATABASE": db_path})\n'
STRINGS = '''format_message = case(
    test_format, message="a", format="Message: {message}", expected="Message: a\\n", writer=use(writer)
)
format_no_field = case(test_format, message="b", format="Nope", expected="Nope\\n", writer=use(writer))
format_level_twice = case(
    test_format,
    message="c",
    format="{level} {message} {level}",
    expected="DEBUG c DEBUG\\n",
    writer=use(writer),
)
format_level_attributes = case(
    test_format,
    message="d",
    format="{message} {level} {level.no} {level.name}",
    expected="d DEBUG 10 DEBUG\\n",
    writer=use(writer),
)
'''
COMPREHENSION = '''format_strings = [
    case(test_format, message=m, format=f, expected=e, writer=use(writer))
    for m, f, e in [
        ("a", "Message: {message}", "Message: a\\n"),
        ("b", "Nope", "Nope\\n"),
        ("c", "{level} {message} {level}", "DEBUG c DEBUG\\n"),
        ("d", "{message} {level} {level.no} {level.name}", "d DEBUG 10 DEBUG\\n"),
    ]
]
'''


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, f"moved: {old[:40]!r}"
    return text.replace(old, new)


def seed_no_default(text: str) -> str:
    return once(text, CLIENT, "def client(app: Flask) -> FlaskClient:\n")


def seed_cycle(text: str) -> str:
    return once(text, VALIDATE, VALIDATE.replace("client=use(client)", "client=use(client, app=use(auth))"))


def seed_raise(text: str) -> str:
    return once(text, TEST_CLIENT, "    return app.test_clint()\n")


def seed_stock(text: str) -> str:
    return once(text, CREATE_APP, CREATE_APP + '        self.path = app.config["DATABSE"]\n')


def seed_no_name(text: str) -> str:
    return once(text, STRINGS, COMPREHENSION)


def seed_twice(text: str) -> str:
    text = once(
        text, CLIENT, "def client(app: Flask = use(App), use_cookies: bool = True) -> FlaskClient:\n"
    )
    text = once(text, TEST_CLIENT, "    return app.test_client(use_cookies=use_cookies)\n")
    return once(
        text,
        VALIDATE,
        "validate_create = case(\n"
        "    test_create_update_validate,\n"
        "    client=use(client, use_cookies=False),\n"
        "    auth=use(auth, client=use(client, use_cookies=True)),\n"
        '    path="/create",\n'
        ")\n",
    )


SEEDS = {
    "1 no default": ("flaskr/test_blog.py", seed_no_default),
    "2 cycle": ("flaskr/test_blog.py", seed_cycle),
    "3 raise": ("flaskr/test_blog.py", seed_raise),
    "4 stock": ("flaskr/test_blog.py", seed_stock),
    "5 no name": ("loguru/test_add_option_format.py", seed_no_name),
    "6 twice": ("flaskr/test_blog.py", seed_twice),
}

python = sys.argv[1]
for seed, (file, change) in SEEDS.items():
    for form in ("sketch", "where", "way-out", "both"):
        work = pathlib.Path(tempfile.mkdtemp())
        shutil.copytree(PORT / "tests", work / "tests")
        shutil.copytree(APP, work / "app")
        for name in ("run.py", "cases.py"):
            shutil.copy(FORMS / form / name, work / name)
        seeded = work / "tests" / file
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
        shutil.rmtree(work)

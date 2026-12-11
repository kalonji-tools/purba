"""Seed one breach into a copy of a version, before any rater runs: python seed.py <folder> <which> <seed>.

<which> is form, pytest or oxitest. Seeds 1 to 3 are those of the rater prompt. Seed 1 has no
counterpart in pytest or oxitest, whose cases cannot leave out a fixture, so it is not seeded there.
"""

import pathlib
import sys

folder, which, seed = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3]
LOGURU = folder / "tests/loguru/test_add_option_format.py"
FLASKR = folder / "tests/flaskr/test_blog.py"
EDITS = {
    ("form", "1"): [
        (LOGURU, "expected: str, writer) -> None:", "expected: str, writer=use(writer)) -> None:"),
        (LOGURU, 'expected="Nope\\n", writer=use(writer))', 'expected="Nope\\n")'),
    ],
    ("form", "2"): [(FLASKR, "def test_login_required(client: FlaskClient, path: str)", 'def test_login_required(client: FlaskClient, path: str = "/create")')],
    ("form", "3"): [
        (
            FLASKR,
            'login_required_create = case(test_login_required, client=use(client), path="/create")\n',
            'login_required_create = case(test_login_required, client=use(client), path="/create")\n'
            'login_required_create_again = case(test_login_required, client=use(client), path="/create")\n',
        )
    ],
    ("pytest", "2"): [(FLASKR, "def test_login_required(client, path):", 'def test_login_required(client, path="/create"):')],
    ("pytest", "3"): [(FLASKR, '("/create", "/1/update", "/1/delete"))', '("/create", "/create", "/1/update", "/1/delete"))')],
    ("oxitest", "2"): [(FLASKR, "def test_login_required(client: Fixture[FlaskClient], path: str)", 'def test_login_required(client: Fixture[FlaskClient], path: str = "/create")')],
    ("oxitest", "3"): [
        (
            FLASKR,
            '    create=Route(path="/create"),\n    update=Route(path="/1/update"),\n    delete=Route(path="/1/delete"),\n)\ndef test_login_required',
            '    create=Route(path="/create"),\n    create_again=Route(path="/create"),\n    update=Route(path="/1/update"),\n    delete=Route(path="/1/delete"),\n)\ndef test_login_required',
        )
    ],
}
for path, old, new in EDITS[(which, seed)]:
    text = path.read_text()
    assert text.count(old) == 1, f"{path.name}: {old!r} is not there once"
    path.write_text(text.replace(old, new))

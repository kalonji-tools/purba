"""Port of flask's examples/tutorial/tests/test_blog.py, with the fixtures it takes from its
conftest.py (BSD-3-Clause, pallets/flask)."""

import os
import tempfile

# create_app imports these two; imported here, Python writes their .pyc into app/ before any case,
# and the runner's watch of the tree does not fail the first case that calls create_app
import flaskr.auth  # noqa: F401
import flaskr.blog  # noqa: F401
from cases import Fingerprints, Samples, case, use
from flask import Flask
from flask.testing import FlaskClient
from flaskr import create_app
from flaskr.db import get_db, init_db

# read in SQL for populating test data
with open(os.path.join(os.path.dirname(__file__), "data.sql"), "rb") as f:
    _data_sql = f.read().decode("utf8")


class App(Samples[Flask], Fingerprints[Flask]):
    """The `app` fixture of conftest.py. Its database file lives outside the process: a stock."""

    def sample(self) -> Flask:
        """Create and configure a new app instance for each case."""
        # create a temporary file to isolate the database for each case
        self.db_fd, db_path = tempfile.mkstemp()
        # create the app with common test config
        app = create_app({"TESTING": True, "DATABASE": db_path})

        # create the database and load test data
        with app.app_context():
            init_db()
            get_db().executescript(_data_sql)

        return app

    def discard(self, value: Flask, /) -> None:
        # close and remove the temporary database
        os.close(self.db_fd)
        os.unlink(value.config["DATABASE"])

    def fingerprint(self, value: Flask, /) -> object:
        with value.app_context():
            db = get_db()
            users = [tuple(row) for row in db.execute("SELECT * FROM user")]
            posts = [tuple(row) for row in db.execute("SELECT * FROM post")]
        return users, posts


def client(app: Flask = use(App)) -> FlaskClient:
    """A test client for the app."""
    return app.test_client()


class AuthActions:
    def __init__(self, client: FlaskClient) -> None:
        self._client = client

    def login(self, username: str = "test", password: str = "test"):
        return self._client.post(
            "/auth/login", data={"username": username, "password": password}
        )

    def logout(self):
        return self._client.get("/auth/logout")


def auth(client: FlaskClient = use(client)) -> AuthActions:
    return AuthActions(client)


def test_index(client: FlaskClient = use(client), auth: AuthActions = use(auth)) -> None:
    # the act ends at the first check: both pages are fetched before the checks
    logged_out = client.get("/")

    auth.login()
    response = client.get("/")
    assert b"Log In" in logged_out.data
    assert b"Register" in logged_out.data
    assert b"test title" in response.data
    assert b"by test on 2018-01-01" in response.data
    assert b"test\nbody" in response.data
    assert b'href="/1/update"' in response.data


def test_login_required(client: FlaskClient, path: str) -> None:
    response = client.post(path)
    assert response.headers["Location"] == "/auth/login"


login_required_create = case(test_login_required, client=use(client), path="/create")
login_required_update = case(test_login_required, client=use(client), path="/1/update")
login_required_delete = case(test_login_required, client=use(client), path="/1/delete")


def test_author_required(
    app: Flask = use(App), client: FlaskClient = use(client), auth: AuthActions = use(auth)
) -> None:
    # change the post author to another user
    with app.app_context():
        db = get_db()
        db.execute("UPDATE post SET author_id = 2 WHERE id = 1")
        db.commit()

    auth.login()
    # a reading does not act: each request is made in the act
    update = client.post("/1/update")
    delete = client.post("/1/delete")
    index = client.get("/")
    # current user can't modify other user's post
    assert update.status_code == 403
    assert delete.status_code == 403
    # current user doesn't see edit link
    assert b'href="/1/update"' not in index.data


def test_exists_required(client: FlaskClient, auth: AuthActions, path: str) -> None:
    auth.login()
    response = client.post(path)
    assert response.status_code == 404


exists_required_update = case(
    test_exists_required, client=use(client), auth=use(auth), path="/2/update"
)
exists_required_delete = case(
    test_exists_required, client=use(client), auth=use(auth), path="/2/delete"
)


def test_create(
    client: FlaskClient = use(client), auth: AuthActions = use(auth), app: Flask = use(App)
) -> None:
    auth.login()
    page = client.get("/create")
    client.post("/create", data={"title": "created", "body": ""})

    with app.app_context():
        db = get_db()
        count = db.execute("SELECT COUNT(id) FROM post").fetchone()[0]
        assert page.status_code == 200
        assert count == 2


def test_update(
    client: FlaskClient = use(client), auth: AuthActions = use(auth), app: Flask = use(App)
) -> None:
    auth.login()
    page = client.get("/1/update")
    client.post("/1/update", data={"title": "updated", "body": ""})

    with app.app_context():
        db = get_db()
        post = db.execute("SELECT * FROM post WHERE id = 1").fetchone()
        assert page.status_code == 200
        assert post["title"] == "updated"


def test_create_update_validate(client: FlaskClient, auth: AuthActions, path: str) -> None:
    auth.login()
    response = client.post(path, data={"title": "", "body": ""})
    assert b"Title is required." in response.data


validate_create = case(test_create_update_validate, client=use(client), auth=use(auth), path="/create")
validate_update = case(
    test_create_update_validate, client=use(client), auth=use(auth), path="/1/update"
)


def test_delete(
    client: FlaskClient = use(client), auth: AuthActions = use(auth), app: Flask = use(App)
) -> None:
    auth.login()
    response = client.post("/1/delete")

    with app.app_context():
        db = get_db()
        post = db.execute("SELECT * FROM post WHERE id = 1").fetchone()
        assert response.headers["Location"] == "/"
        assert post is None

"""A port of flaskr's tests/test_blog.py (BSD-3-Clause, pallets/flask), with the fixtures its
conftest.py gives it."""

from __future__ import annotations

import os
import sqlite3
import tempfile

import flaskr.auth  # noqa: F401  # imported here, so no case writes its bytecode into app/
import flaskr.blog  # noqa: F401
from cases import Fingerprints, Samples, case, use
from flask import Flask
from flask.testing import FlaskClient
from flaskr import create_app
from flaskr.db import get_db, init_db

# read in SQL for populating test data
with open(os.path.join(os.path.dirname(__file__), "data.sql"), "rb") as f:
    _data_sql = f.read().decode("utf8")


class FlaskrApp(Samples[Flask], Fingerprints[Flask]):
    """conftest's `app`: a new app on its own database file for each case. The database lives
    outside the process, so the app is a stock."""

    def sample(self) -> Flask:
        # create a temporary file to isolate the database for each test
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
        db = sqlite3.connect(value.config["DATABASE"])
        rows = list(db.iterdump())
        db.close()
        return rows


def client(app: Flask = use(FlaskrApp)) -> FlaskClient:
    """A test client for the app."""
    return app.test_client()


class AuthActions:
    def __init__(self, client: FlaskClient) -> None:
        self._client = client

    def login(self, username: str = "test", password: str = "test"):
        return self._client.post("/auth/login", data={"username": username, "password": password})

    def logout(self):
        return self._client.get("/auth/logout")


def auth(client: FlaskClient = use(client)) -> AuthActions:
    return AuthActions(client)


def test_index(client: FlaskClient = use(client), auth: AuthActions = use(auth)) -> None:
    response = client.get("/")
    auth.login()
    logged_in = client.get("/")
    assert b"Log In" in response.data
    assert b"Register" in response.data
    assert b"test title" in logged_in.data
    assert b"by test on 2018-01-01" in logged_in.data
    assert b"test\nbody" in logged_in.data
    assert b'href="/1/update"' in logged_in.data


def test_login_required(path: str, client: FlaskClient = use(client)) -> None:
    response = client.post(path)
    assert response.headers["Location"] == "/auth/login"


create_login = case(test_login_required, path="/create")
update_login = case(test_login_required, path="/1/update")
delete_login = case(test_login_required, path="/1/delete")


def test_author_required(
    app: Flask = use(FlaskrApp), client: FlaskClient = use(client), auth: AuthActions = use(auth)
) -> None:
    # change the post author to another user
    with app.app_context():
        db = get_db()
        db.execute("UPDATE post SET author_id = 2 WHERE id = 1")
        db.commit()

    auth.login()
    update = client.post("/1/update")
    delete = client.post("/1/delete")
    index = client.get("/")
    # current user can't modify other user's post
    assert update.status_code == 403
    assert delete.status_code == 403
    # current user doesn't see edit link
    assert b'href="/1/update"' not in index.data


def test_exists_required(
    path: str, client: FlaskClient = use(client), auth: AuthActions = use(auth)
) -> None:
    auth.login()
    response = client.post(path)
    assert response.status_code == 404


update_missing = case(test_exists_required, path="/2/update")
delete_missing = case(test_exists_required, path="/2/delete")


def test_create(
    client: FlaskClient = use(client), auth: AuthActions = use(auth), app: Flask = use(FlaskrApp)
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
    client: FlaskClient = use(client), auth: AuthActions = use(auth), app: Flask = use(FlaskrApp)
) -> None:
    auth.login()
    page = client.get("/1/update")
    client.post("/1/update", data={"title": "updated", "body": ""})

    with app.app_context():
        db = get_db()
        post = db.execute("SELECT * FROM post WHERE id = 1").fetchone()
        assert page.status_code == 200
        assert post["title"] == "updated"


def test_create_update_validate(
    path: str, client: FlaskClient = use(client), auth: AuthActions = use(auth)
) -> None:
    auth.login()
    response = client.post(path, data={"title": "", "body": ""})
    assert b"Title is required." in response.data


create_validate = case(test_create_update_validate, path="/create")
update_validate = case(test_create_update_validate, path="/1/update")


def test_delete(
    client: FlaskClient = use(client), auth: AuthActions = use(auth), app: Flask = use(FlaskrApp)
) -> None:
    auth.login()
    response = client.post("/1/delete")

    with app.app_context():
        db = get_db()
        post = db.execute("SELECT * FROM post WHERE id = 1").fetchone()
        assert response.headers["Location"] == "/"
        assert post is None

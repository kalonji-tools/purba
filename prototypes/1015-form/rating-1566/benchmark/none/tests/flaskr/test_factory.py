"""Port of flask's examples/tutorial/tests/test_factory.py, with the fixtures it takes from its conftest.py (BSD-3-Clause, pallets/flask)."""

import os
import tempfile

from cases import use
from flaskr import create_app
from flaskr.db import get_db
from flaskr.db import init_db

# create_app imports these lazily; imported here, their bytecode is written before the first
# case, and not counted as a file that case left in the tree
import flaskr.auth  # noqa: F401
import flaskr.blog  # noqa: F401

# read in SQL for populating test data
with open(os.path.join(os.path.dirname(__file__), "data.sql"), "rb") as f:
    _data_sql = f.read().decode("utf8")


def app():
    """Create and configure a new app instance for each test."""
    # create a temporary file to isolate the database for each test
    db_fd, db_path = tempfile.mkstemp()
    # create the app with common test config
    app = create_app({"TESTING": True, "DATABASE": db_path})

    # create the database and load test data
    with app.app_context():
        init_db()
        get_db().executescript(_data_sql)

    # the form runs nothing after a fixture returns: the case's process ends, which closes
    # db_fd, and the runner removes the case's temporary directory, which holds db_path
    return app


def client(app=use(app)):
    """A test client for the app."""
    return app.test_client()


def test_config():
    """Test create_app without passing test config."""
    default = create_app()
    configured = create_app({"TESTING": True})
    assert not default.testing
    assert configured.testing is True


def test_hello(client=use(client)):
    response = client.get("/hello")
    assert response.data == b"Hello, World!"

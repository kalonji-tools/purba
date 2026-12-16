"""Tests for the flaskr app factory.

Ported from flaskr's tests/test_factory.py (BSD-3-Clause, see LICENSE.flask).
"""

from flask.testing import FlaskClient
from flaskr import create_app
from oxitest import Fixture


def test_config():
    """Test create_app without passing test config."""
    assert not create_app().testing, "an app made without test config is not testing"
    assert create_app({"TESTING": True}).testing, "an app made with TESTING=True is testing"


def test_hello(client: Fixture[FlaskClient]):
    response = client.get("/hello")
    assert response.data == b"Hello, World!", "/hello answers with the greeting"

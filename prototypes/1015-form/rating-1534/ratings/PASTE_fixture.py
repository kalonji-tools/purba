import hashlib
import sqlite3
from pathlib import Path

import pytest


def shared_db() -> Path:
    """A database file outside the tree and outside each test's temporary directory, one for each
    folder that holds this file."""
    key = hashlib.sha256(str(Path(__file__).resolve()).encode()).hexdigest()[:12]
    return Path("/tmp") / f"users-{key}.db"


@pytest.fixture
def users():
    """A shared database of users. After the test, delete each row added during it."""
    path = shared_db()
    with sqlite3.connect(path) as db:
        db.execute("create table if not exists users (id integer primary key, name text)")
        mark = db.execute("select coalesce(max(id), 0) from users").fetchone()[0]
    yield path
    with sqlite3.connect(path) as db:
        db.execute("delete from users where id > ?", (mark,))

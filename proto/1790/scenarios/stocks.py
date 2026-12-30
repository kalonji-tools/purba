import json
import os
import sqlite3
import time
from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples


def count(name):
    with open(f"../{name}.count", "a") as file:
        file.write(f"{os.getpid()}\n")


# A queue in a file outside the process, a value for each case.
class Queue:
    def __init__(self, path):
        self.path = path

    def put(self, item):
        self.path.write_text(json.dumps([*self.items(), item]))

    def items(self):
        return json.loads(self.path.read_text())

    def pop(self):
        items = self.items()
        first = items.pop(0) if items else None
        self.path.write_text(json.dumps(items))
        return first

    def clear(self):
        self.path.write_text("[]")
        return 0


class Jobs(Samples[Queue], Fingerprints[Queue]):
    def sample(self):
        path = Path(f"../jobs-{os.getpid()}-{time.monotonic_ns()}.json")
        path.write_text("[]")
        return Queue(path)

    def discard(self, value, /):
        value.path.unlink()

    def fingerprint(self, value, /):
        count("jobs")
        return value.items()


# A table in one file for the run. `open` gives a path, and holds no connection.
class Users(Checkpoints[Path, list], Fingerprints[Path]):
    def open(self):
        path = Path("../users.db").resolve()
        with sqlite3.connect(path) as db:
            db.execute("create table if not exists users (name text)")
        db.close()
        return path

    def checkpoint(self, value, /):
        return rows(value)

    def restore(self, value, mark, /):
        db = sqlite3.connect(value)
        with db:
            db.execute("delete from users")
            db.executemany("insert into users values (?)", [(name,) for name in mark])
        db.close()

    def fingerprint(self, value, /):
        count("users")
        return rows(value)


def rows(path):
    db = sqlite3.connect(path)
    try:
        return [name for (name,) in db.execute("select name from users order by name")]
    finally:
        db.close()


def add(path, name):
    db = sqlite3.connect(path)
    with db:
        db.execute("insert into users values (?)", (name,))
    db.close()


def take(path, name):
    db = sqlite3.connect(path)
    with db:
        found = db.execute("delete from users where name = ?", (name,)).rowcount
    db.close()
    return found


# The same table, through one connection that the case holds open.
class Held(Checkpoints[sqlite3.Connection, list], Fingerprints[sqlite3.Connection]):
    def open(self):
        db = sqlite3.connect("../held.db", isolation_level=None)
        db.execute("create table if not exists users (name text)")
        return db

    def checkpoint(self, value, /):
        return value.execute("select name from users").fetchall()

    def restore(self, value, mark, /):
        value.execute("delete from users")
        value.executemany("insert into users values (?)", mark)
        value.close()

    def fingerprint(self, value, /):
        try:
            return value.execute("select name from users order by name").fetchall()
        except sqlite3.ProgrammingError:
            db = sqlite3.connect("../held.db")
            try:
                return db.execute("select name from users order by name").fetchall()
            finally:
                db.close()

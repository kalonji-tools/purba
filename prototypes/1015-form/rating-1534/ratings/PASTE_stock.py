import hashlib
import sqlite3
from pathlib import Path

from cases import Checkpoints, Fingerprints


def shared_db() -> Path:
    """A database file outside the tree and outside each case's temporary directory, one for each
    folder that holds this file."""
    key = hashlib.sha256(str(Path(__file__).resolve()).encode()).hexdigest()[:12]
    return Path("/tmp") / f"users-{key}.db"


class UsersDb(Checkpoints[Path, int], Fingerprints[Path]):
    """A shared database of users. `restore` deletes each row added after the checkpoint."""

    def open(self) -> Path:
        path = shared_db()
        with sqlite3.connect(path) as db:
            db.execute("create table if not exists users (id integer primary key, name text)")
        return path

    def checkpoint(self, value: Path, /) -> int:
        with sqlite3.connect(value) as db:
            return db.execute("select coalesce(max(id), 0) from users").fetchone()[0]

    def restore(self, value: Path, mark: int, /) -> None:
        with sqlite3.connect(value) as db:
            db.execute("delete from users where id > ?", (mark,))

    def fingerprint(self, value: Path, /) -> object:
        with sqlite3.connect(value) as db:
            return list(db.execute("select id, name from users order by id"))

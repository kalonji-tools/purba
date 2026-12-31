import sqlite3
from pathlib import Path

from again import replayed
from purba import Checkpoints, Fingerprints, use

PATH = Path("../app.db")


# A second connection restores it, so the restore waits for each transaction to end.
class Users(Checkpoints[sqlite3.Connection, None], Fingerprints[sqlite3.Connection]):
    def open(self) -> sqlite3.Connection:
        PATH.unlink(missing_ok=True)
        users = sqlite3.connect(PATH, timeout=0.2)
        users.execute("create table users (name text)")
        users.commit()
        return users

    def checkpoint(self, value: sqlite3.Connection, /) -> None:
        return None

    def restore(self, value: sqlite3.Connection, checkpoint: None, /) -> None:
        other = sqlite3.connect(PATH, timeout=0.2)
        other.execute("delete from users")
        other.commit()
        other.close()

    def fingerprint(self, value: sqlite3.Connection, /) -> object:
        return value.execute("select name from users").fetchall()


def test_adds_a_user(users: sqlite3.Connection = use(Users)) -> None:
    replayed()
    with users:
        users.execute("insert into users values ('ann')")
        names = users.execute("select name from users").fetchall()
        assert names == [("ann",)]
        assert len(names) == 1

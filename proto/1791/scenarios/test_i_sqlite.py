import os
import sqlite3
from pathlib import Path

from again import replays
from purba import Checkpoints, Fingerprints, use

PATH = Path(os.environ["SCEN_FLAG"])


class Db(Checkpoints[sqlite3.Connection, None], Fingerprints[sqlite3.Connection]):
    def open(self) -> sqlite3.Connection:
        PATH.unlink(missing_ok=True)
        conn = sqlite3.connect(PATH, timeout=0.2)
        conn.execute("create table users (name text)")
        conn.commit()
        return conn

    def checkpoint(self, value: sqlite3.Connection, /) -> None:
        return None

    def restore(self, value: sqlite3.Connection, checkpoint: None, /) -> None:
        other = sqlite3.connect(PATH, timeout=0.2)
        other.execute("delete from users")
        other.commit()
        other.close()

    def fingerprint(self, value: sqlite3.Connection, /) -> object:
        return value.execute("select name from users").fetchall()


def test_a_transaction_adds_a_user(conn: sqlite3.Connection = use(Db)) -> None:
    replays()
    with conn:
        conn.execute("insert into users values ('ana')")
        got = conn.execute("select name from users").fetchall()
        assert got == [("ana",)]
        assert len(got) == 1

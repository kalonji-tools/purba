"""The lines of #1534: a fixture that yields, and a discard, a restore or a fingerprint after
restore that raises. The cases run in file order. The shared file lives in PROBE_1534_DIR, outside
the tree and outside each case's own temporary directory."""

from __future__ import annotations

import os
import sqlite3
from collections.abc import Iterator
from pathlib import Path

from cases import Checkpoints, Fingerprints, Samples, use


def temp_db() -> Iterator[Path]:
    path = Path(os.environ["PROBE_1534_DIR"]) / "temp.db"
    if False:
        yield path  # a yield that never runs still makes a generator function
    yield path
    path.unlink()


def app(db: Path = use(temp_db)) -> str:
    return f"app on {db.name}"


def test_insert(db: Path = use(temp_db)) -> None:
    """REFUSED before the run: temp_db yields."""
    assert db.name == "temp.db"


def test_app(app: str = use(app)) -> None:
    """REFUSED before the run: temp_db, reached through app, yields."""
    assert app == "app on temp.db"


class Scratch(Samples[Path], Fingerprints[Path]):
    def sample(self) -> Path:
        path = Path(os.environ["PROBE_1534_DIR"]) / "scratch.txt"
        path.write_text("x")
        return path

    def discard(self, value: Path, /) -> None:
        value.unlink()
        value.unlink()  # the seed: a second removal of the same file

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text()


def test_discard(scratch: Path = use(Scratch)) -> None:
    """PASSES, and a project error: the discard of Scratch raises FileNotFoundError."""
    assert scratch.read_text() == "x"


def opened(name: str) -> Path:
    path = Path(os.environ["PROBE_1534_DIR"]) / name
    with sqlite3.connect(path) as db:
        db.execute("create table if not exists users (id integer primary key, name text)")
    return path


def rows(path: Path) -> list[tuple[int, str]]:
    with sqlite3.connect(path) as db:
        return list(db.execute("select id, name from users order by id"))


class Users(Checkpoints[Path, int], Fingerprints[Path]):
    def open(self) -> Path:
        return opened("users.db")

    def checkpoint(self, value: Path, /) -> int:
        with sqlite3.connect(value) as db:
            return db.execute("select coalesce(max(id), 0) from users").fetchone()[0]

    def restore(self, value: Path, mark: int, /) -> None:
        with sqlite3.connect(value) as db:
            db.execute("delete from user where id > ?", (mark,))  # the seed: user, not users

    def fingerprint(self, value: Path, /) -> object:
        return rows(value)


def test_restore(users: Path = use(Users)) -> None:
    """PASSES, and a project error: the restore of Users raises OperationalError. The case adds no
    row, so the fingerprint after the restore is the one before."""
    assert rows(users) == []


class Guests(Checkpoints[Path, int], Fingerprints[Path]):
    restored = False

    def open(self) -> Path:
        return opened("guests.db")

    def checkpoint(self, value: Path, /) -> int:
        return 0

    def restore(self, value: Path, mark: int, /) -> None:
        self.restored = True

    def fingerprint(self, value: Path, /) -> object:
        if self.restored:  # the seed: the fingerprint raises only after restore
            raise RuntimeError("seeded")
        return rows(value)


def test_guests(guests: Path = use(Guests)) -> None:
    """PASSES, and a project error: the fingerprint of Guests after restore raises."""
    assert rows(guests) == []


def test_later_guests(guests: Path = use(Guests)) -> None:
    """BLOCKED: test_guests left Guests unchecked."""
    assert rows(guests) == []

"""The stocks of the #1437 probes. A shared database file lives in PROBE_1437_DIR, outside the
tree and outside each case's own temporary directory, so every case of the run reaches the same
file."""

from __future__ import annotations

import hashlib
import os
import sqlite3
import tempfile
from pathlib import Path

from cases import Checkpoints, Fingerprints, Samples


def opened(name: str) -> Path:
    path = Path(os.environ["PROBE_1437_DIR"]) / name
    with sqlite3.connect(path) as db:
        db.execute("create table if not exists users (id integer primary key, name text)")
        if not db.execute("select count(*) from users").fetchone()[0]:
            db.execute("insert into users (name) values ('ann')")
    return path


def dumped(path: Path) -> str:
    """The rows, not the bytes: a commit changes SQLite's file header even when it changes no row."""
    with sqlite3.connect(path) as db:
        return hashlib.sha256("\n".join(db.iterdump()).encode()).hexdigest()


def last_id(path: Path) -> int:
    with sqlite3.connect(path) as db:
        return db.execute("select coalesce(max(id), 0) from users").fetchone()[0]


def drop_after(path: Path, mark: int) -> None:
    with sqlite3.connect(path) as db:
        db.execute("delete from users where id > ?", (mark,))


class UsersDb(Checkpoints[Path, int], Fingerprints[Path]):
    """Restores by deleting each row added after the checkpoint. A case that only adds rows leaves
    it as it found it."""

    def open(self) -> Path:
        return opened("users.db")

    def checkpoint(self, value: Path, /) -> int:
        return last_id(value)

    def restore(self, value: Path, mark: int, /) -> None:
        drop_after(value, mark)

    def fingerprint(self, value: Path, /) -> object:
        return dumped(value)


class LeakyDb(Checkpoints[Path, int], Fingerprints[Path]):
    """The same restore as UsersDb: a case that renames a row it did not add leaves it changed."""

    def open(self) -> Path:
        return opened("leaky.db")

    def checkpoint(self, value: Path, /) -> int:
        return last_id(value)

    def restore(self, value: Path, mark: int, /) -> None:
        drop_after(value, mark)

    def fingerprint(self, value: Path, /) -> object:
        return dumped(value)


class BytesDb(Checkpoints[Path, int], Fingerprints[Path]):
    """The restore of UsersDb, with the file's bytes as its fingerprint."""

    def open(self) -> Path:
        return opened("bytes.db")

    def checkpoint(self, value: Path, /) -> int:
        return last_id(value)

    def restore(self, value: Path, mark: int, /) -> None:
        drop_after(value, mark)

    def fingerprint(self, value: Path, /) -> object:
        return hashlib.sha256(value.read_bytes()).hexdigest()


class CheckpointsOnly(Checkpoints[Path, int]):
    def open(self) -> Path:
        return opened("only.db")

    def checkpoint(self, value: Path, /) -> int:
        return last_id(value)

    def restore(self, value: Path, mark: int, /) -> None:
        drop_after(value, mark)


class ScratchDb(Samples[Path], Fingerprints[Path]):
    """A new database for each case, whose discard forgets to remove it."""

    def sample(self) -> Path:
        path = Path(tempfile.mkstemp(suffix=".db")[1])
        with sqlite3.connect(path) as db:
            db.execute("create table users (id integer primary key, name text)")
        return path

    def discard(self, value: Path, /) -> None:
        pass

    def fingerprint(self, value: Path, /) -> object:
        return dumped(value)

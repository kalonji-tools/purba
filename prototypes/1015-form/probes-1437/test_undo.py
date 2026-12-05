"""Items 1 to 4 of #1437: the runner compares a Checkpoints stock's fingerprint after its restore
with the one when the case opened it. The cases run in file order."""

from __future__ import annotations

import sqlite3
from pathlib import Path

from library import BytesDb, CheckpointsOnly, LeakyDb, ScratchDb, UsersDb

from cases import case, use


def add(path: Path, name: str) -> None:
    with sqlite3.connect(path) as db:
        db.execute("insert into users (name) values (?)", (name,))


def rename(path: Path, old: str, new: str) -> None:
    with sqlite3.connect(path) as db:
        db.execute("update users set name = ? where name = ?", (new, old))


def names(path: Path) -> list[str]:
    with sqlite3.connect(path) as db:
        return [n for (n,) in db.execute("select name from users order by id")]


def test_checkpoints_only(db: Path = use(CheckpointsOnly)) -> None:
    """REFUSED before the run. Says "the stock CheckpointsOnly offers Checkpoints and no
    Fingerprints, so nothing can tell whether its restore restored it" """
    add(db, "bob")
    assert names(db) == ["ann", "bob"]


def test_adds_a_row(db: Path = use(UsersDb)) -> None:
    """PASS: the restore deletes the row it added, so the fingerprint after it is the one before."""
    add(db, "bob")
    assert names(db) == ["ann", "bob"]


def test_renames_a_row(db: Path = use(LeakyDb)) -> None:
    """FAIL: its checks hold, and the restore leaves "ann" renamed. Says "test_renames_a_row
    (test_undo.py:42) left the stock LeakyDb changed: after its restore (library.py:67)" """
    rename(db, "ann", "eve")
    assert names(db) == ["eve"]


def test_reads_the_leaky_db(db: Path = use(LeakyDb)) -> None:
    """BLOCKED. Says "the stock LeakyDb is dirty since test_renames_a_row (test_undo.py:42) left it
    changed" """
    names_now = names(db)
    assert names_now == ["ann"]


def leaky_names(db: Path = use(LeakyDb)) -> list[str]:
    return names(db)


def test_reaches_it_through_a_fixture(seen: list[str] = use(leaky_names)) -> None:
    """BLOCKED: a fixture's default takes the dirty stock. Says "the stock LeakyDb is dirty" """
    first = seen[0]
    assert first == "ann"


def test_takes_another_stock(db: Path = use(UsersDb)) -> None:
    """PASS: UsersDb was restored, so the dirty LeakyDb does not block it."""
    add(db, "cid")
    assert names(db) == ["ann", "cid"]


def test_a_sample(db: Path = use(ScratchDb)) -> None:
    """first PASS, second PASS: each case draws its own sample, nothing compares it at the end, and
    its discard that removes nothing blocks nothing."""
    add(db, "bob")
    assert names(db) == ["bob"]


first = case(test_a_sample)
second = case(test_a_sample)


def test_bytes_as_the_fingerprint(db: Path = use(BytesDb)) -> None:
    """FAIL: the restore deletes the row it added, and the file's bytes still differ. Says "left the
    stock BytesDb changed" """
    add(db, "bob")
    assert names(db) == ["ann", "bob"]

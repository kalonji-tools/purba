"""PICK: a case swaps the fixture of one input. A fixture that uses the old factory keeps it."""

from __future__ import annotations

from dataclasses import dataclass, field

from cases import case, use


@dataclass
class Db:
    kind: str
    rows: list[str] = field(default_factory=list)


def sqlite_db() -> Db:
    return Db("sqlite")


def pg_db() -> Db:
    return Db("pg")


def audit_log(db: Db = use(sqlite_db)) -> Db:
    return db


def test_copy(
    kind: str, logged: str, seen: list[str], db: Db = use(sqlite_db), log: Db = use(audit_log)
) -> None:
    """on_sqlite PASS, on_pg PASS: on_pg swaps db alone, and audit_log keeps its own sqlite_db."""
    db.rows.append("ann")
    assert db.kind == kind
    assert log.kind == logged
    assert log.rows == seen


on_sqlite = case(test_copy, kind="sqlite", logged="sqlite", seen=["ann"])
on_pg = case(test_copy, kind="pg", logged="sqlite", seen=[], db=use(pg_db))

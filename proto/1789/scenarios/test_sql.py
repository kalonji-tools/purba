import sqlite3
from pathlib import Path


def test_reads() -> None:
    link = sqlite3.connect("shop.db")
    got = link.execute("select count(*) from rows").fetchone()
    link.close()

    assert got == (1,)


def test_rolls_back() -> None:
    link = sqlite3.connect("shop.db")
    link.execute("insert into rows values (2)")
    link.rollback()
    got = link.execute("select count(*) from rows").fetchone()
    link.close()

    assert got == (1,)


def test_inserts() -> None:
    link = sqlite3.connect("shop.db")
    link.execute("insert into rows values (2)")
    link.commit()
    got = link.execute("select count(*) from rows").fetchone()
    link.close()

    assert got == (2,)

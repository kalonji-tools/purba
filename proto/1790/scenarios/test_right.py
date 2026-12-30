import sqlite3
import tempfile
from contextlib import contextmanager
from pathlib import Path

from purba import Fingerprints, Samples, use
from stocks import Held, Jobs, Queue, Users, add, rows


def test_reads_only(jobs: Queue = use(Jobs), db: Path = use(Users)) -> None:
    jobs.put("mail")
    add(db, "ann")

    assert jobs.items() == ["mail"]
    assert rows(db) == ["ann"]
    assert len(rows(db)) == 1


def test_an_open_connection(db=use(Held)) -> None:
    db.execute("insert into users values ('ann')")

    assert db.execute("select count(*) from users").fetchone() == (1,)
    assert db.execute("select name from users").fetchall() == [("ann",)]


# The exit of the `with` changes the stock between two readings.
@contextmanager
def session(jobs):
    yield jobs
    jobs.put("closed")


def test_a_with_that_writes_as_it_ends(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")

    with session(jobs) as opened:
        assert opened.path.suffix == ".json"
    assert jobs.items()[0] == "mail"


# A stock in the temporary directory of the case.
class Notes(Samples[Path], Fingerprints[Path]):
    def sample(self):
        path = Path(tempfile.mkdtemp()) / "notes.txt"
        path.write_text("")
        return path

    def discard(self, value, /):
        value.unlink()

    def fingerprint(self, value, /):
        found = value.stat()
        return (found.st_ino, found.st_ctime_ns, found.st_mtime_ns, value.read_text())


def test_in_the_temporary_directory(notes: Path = use(Notes)) -> None:
    notes.write_text("one")

    assert notes.read_text() == "one"
    assert notes.stat().st_size == 3
    assert notes.name == "notes.txt"

import sqlite3
import tempfile
from pathlib import Path

from purba import Fingerprints, Samples, use
from stocks import Jobs, Queue, Users


def test_two_stocks(jobs: Queue = use(Jobs), users: Queue = use(Users)) -> None:
    jobs.put("mail")
    users.put("ann")
    assert jobs.items() == ["mail"]
    assert users.items() == ["ann"]
    assert len(jobs.items()) == 1


# Its value holds a file open, so a replay reads each later expectation.
class Rows(Samples[sqlite3.Connection], Fingerprints[sqlite3.Connection]):
    def sample(self) -> sqlite3.Connection:
        rows = sqlite3.connect("../rows.db")
        rows.execute("create table if not exists rows (name text)")
        return rows

    def discard(self, value: sqlite3.Connection, /) -> None:
        value.close()

    def fingerprint(self, value: sqlite3.Connection, /) -> object:
        return value.execute("select name from rows").fetchall()


def test_an_open_connection(rows: sqlite3.Connection = use(Rows)) -> None:
    rows.execute("insert into rows values ('ann')")
    assert rows.execute("select count(*) from rows").fetchone() == (1,)
    assert rows.execute("select name from rows").fetchall() == [("ann",)]


# purba puts the temporary directory back after each fork, and that makes the file again.
class Notes(Samples[Path], Fingerprints[Path]):
    def sample(self) -> Path:
        path = Path(tempfile.mkdtemp()) / "notes.txt"
        path.touch()
        return path

    def discard(self, value: Path, /) -> None:
        value.unlink()

    def fingerprint(self, value: Path, /) -> object:
        file = value.stat()
        return file.st_ino, file.st_ctime_ns, value.read_text()


def test_in_the_temporary_directory(notes: Path = use(Notes)) -> None:
    notes.write_text("one")
    assert notes.read_text() == "one"
    assert len(notes.read_text()) == 3

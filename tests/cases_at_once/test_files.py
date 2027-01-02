"""Each test changes files of the folder of the run while `test_beside` runs.

tests/cases_at_once.bats picks the tests of a run, and makes each file that is there before it."""

# A statement above the imports, so that purba itself forks the zygote.
TOP = None
import os
import shutil
import signal
import sqlite3
import subprocess
import threading
import time
from collections.abc import Callable
from pathlib import Path

from own import LOG, log, started, until
from purba import case

ZYGOTE = os.getpid()
PURBA = os.getppid()


def ticks() -> None:
    """Waits until the clock that stamps the files moved on."""
    time.sleep(0.05)


def writes(change: Callable[[], object]) -> int:
    """Calls `change` between the start and the end of `test_beside`."""
    log("+writer")
    until(lambda: "beside" in started())
    change()
    ticks()
    log("-writer")
    return 1


def make(*paths: str) -> None:
    for path in map(Path, paths):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("new\n")


def test_beside() -> None:
    log("+beside")
    until(lambda: "-writer" in LOG.read_text().splitlines())
    assert 1 == 1


def test_one_of_each() -> None:
    def change() -> None:
        make("made.txt", "kept.txt")
        Path("gone.txt").unlink()

    assert writes(change) == 1


def test_several() -> None:
    files = ("a.txt", "b.txt", "c.txt", "d.txt", "shelf/a", "shelf/b", "shelf/c")
    assert writes(lambda: make(*files)) == 1


def test_whole_folders() -> None:
    def change() -> None:
        make("site/index", "site/style", "site/about/index", "site/about/team/index")
        make("empty/a", "empty/in/b")
        shutil.rmtree("shelf")
        Path("full/a").unlink()
        Path("full/in/b").unlink()

    assert writes(change) == 1


def test_swaps() -> None:
    def change() -> None:
        Path("kept.txt").unlink()
        make("kept.txt/a", "kept.txt/in/b")
        Path("plain").unlink()
        make("plain/pyvenv.cfg")
        shutil.rmtree("shelf")
        make("shelf")

    assert writes(change) == 1


def test_parts_of_folders() -> None:
    def change() -> None:
        make("box/a/new", "box/b/new", "box/a/old", "box/b/old")
        shutil.rmtree("shelf/in")
        Path("shelf/a").unlink()

    assert writes(change) == 1


def test_makes_the_log() -> None:
    assert writes(lambda: make("shop.log")) == 1


# At two cases at once, it starts after one of the two that ran when the file was made.
def test_adds_to_the_log() -> None:
    with Path("shop.log").open("a") as file:
        file.write("more\n")
    assert 1 == 1


def test_moves_in() -> None:
    assert writes(lambda: Path("../ready.txt").rename("ready.txt")) == 1


def test_links() -> None:
    assert writes(lambda: Path("link.txt").symlink_to("../ready.txt")) == 1


def test_sets_old_times() -> None:
    def change() -> None:
        os.utime("kept.txt", (1, 1))
        shutil.copy2("../old.txt", "copied.txt")

    assert writes(change) == 1


def test_label(item: str) -> None:
    assert writes(lambda: make(f"{item}.txt")) == 1


mug = case(test_label, item="mug")


def test_waits(name: str) -> None:
    log(f"+{name}")
    until(lambda: "-writer" in LOG.read_text().splitlines())
    assert name in started()


one = case(test_waits, name="one")
two = case(test_waits, name="two")
three = case(test_waits, name="three")


def test_makes_a() -> None:
    until(lambda: started() >= {"one", "two", "three"})
    make("shop/a")
    assert 1 == 1


# At four cases at once, it starts after the one above ended.
def test_makes_b() -> None:
    make("shop/b")
    log("-writer")
    assert 1 == 1


def test_ends() -> None:
    assert 1 == 1


def test_ends_too() -> None:
    assert 1 == 1


# It writes once purba printed the line of each of the two above.
def test_changes_last() -> None:
    until(lambda: Path("../screen").read_text().count(" passed\n") == 2)
    ticks()
    make("kept.txt", "made.txt")
    assert 1 == 1


def test_beside_a_replay() -> None:
    log("+beside")
    until(lambda: LOG.read_text().splitlines().count("-run") == 2)
    assert 1 == 1


# The thread makes purba read the second expectation in a replay, which writes again.
def test_writes_in_a_replay() -> None:
    until(lambda: "beside" in started())
    make("made.txt")
    with Path("rows.txt").open("a") as file:
        file.write("row\n")
    rows = Path("rows.txt").read_text()
    log("-run")
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    assert "row" in rows
    assert rows.startswith("r")


def test_locks() -> None:
    def change() -> None:
        make("made.txt", "environment/pyvenv.cfg")
        Path("vault").chmod(0)

    assert writes(change) == 1


def test_writes_from_afar() -> None:
    def change() -> None:
        make("brief.txt")
        subprocess.run(["touch", "child.txt"], check=True)
        shop = sqlite3.connect("shop.db")
        shop.execute("create table cups (name text)")
        shop.close()

    assert writes(change) == 1


# At two cases at once, it starts after the one above made the file.
def test_removes() -> None:
    brief = Path("brief.txt")
    brief.unlink()
    assert brief.exists() is False


def test_kills() -> None:
    def change() -> None:
        make("made.txt")
        os.kill(ZYGOTE, signal.SIGKILL)

    assert writes(change) == 1


def gone(process: int) -> bool:
    try:
        os.kill(process, 0)
    except ProcessLookupError:
        return True
    return False


def test_ends_at_a_sign() -> None:
    log(f"+{os.getpid()}")
    until(lambda: "-writer" in LOG.read_text().splitlines())
    assert 1 == 1


# purba asks for the next case while the module's process is stopped, so that one never starts.
def test_kills_before_a_start() -> None:
    until(lambda: bool(started()))
    [ends] = map(int, started())
    directories = Path("../tmp")
    os.kill(PURBA, signal.SIGSTOP)
    try:
        log("-writer")
        until(lambda: gone(ends))
        # The module's process tells purba of that end.
        time.sleep(0.5)
        os.kill(ZYGOTE, signal.SIGSTOP)
        before = set(directories.iterdir())
    finally:
        os.kill(PURBA, signal.SIGCONT)
    try:
        until(lambda: bool(set(directories.iterdir()) - before))
        ticks()
        make("made.txt")
        ticks()
    finally:
        os.kill(ZYGOTE, signal.SIGKILL)
    assert 1 == 1


def test_never_starts() -> None:
    assert 1 == 1

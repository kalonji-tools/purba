import os

from purba import use
from stocks import Jobs, Late, Queue, Users, drop, hold, runs


# Changes the queue in each run of the test but the first.
def later_run(jobs: Queue, run: int) -> str:
    if run > 1:
        jobs.clear()
    return "read"


def test_a_replay_changes(jobs: Queue = use(Jobs)) -> None:
    hold()
    jobs.put("mail")
    run = runs("changes")
    assert len(jobs.items()) == 1
    assert later_run(jobs, run) == "read"


# Another value in the process that reads the expectation alone makes purba run it again.
def reader(case: int) -> str:
    return "case" if os.getpid() == case else "reader"


def changes_too(jobs: Queue, run: int, case: int) -> str:
    later_run(jobs, run)
    return reader(case)


def test_an_extra_run_changes(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    run, case = runs("extra"), os.getpid()
    assert len(jobs.items()) == 1
    assert changes_too(jobs, run, case) == "case"


# The extra run reads the first expectation on its way to the second.
def test_an_extra_run_changes_earlier(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    run, case = runs("way"), os.getpid()
    assert later_run(jobs, run) == "read"
    assert reader(case) == "case"


def later_drop(rows: dict[str, int], run: int) -> str:
    return drop(rows) if run > 1 else "dropped"


def test_a_fingerprint_raises_in_a_replay(rows: dict[str, int] = use(Late)) -> None:
    hold()
    run = runs("raises")
    assert rows["rows"] == 1
    assert later_drop(rows, run) == "dropped"


def later_put(users: Queue, run: int) -> str:
    if run > 1:
        users.put("late")
    return "read"


# The replay undoes its own change, so the case after this one meets no row.
def test_a_replay_undoes(users: Queue = use(Users)) -> None:
    hold()
    run = runs("undo")
    items = users.items()
    assert items == []
    assert later_put(users, run) == "read"


def test_later(users: Queue = use(Users)) -> None:
    items = users.items()
    assert items == []


# The replay samples no rows.
class Gone(Late):
    def sample(self) -> dict[str, int]:
        return {"rows": 1} if runs("gone") == 1 else {}


def test_a_raise_before(rows: dict[str, int] = use(Gone)) -> None:
    hold()
    rows["sold"] = 2
    assert rows["sold"] == 2
    assert "sold" in rows

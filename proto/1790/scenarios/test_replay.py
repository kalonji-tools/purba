import os
from pathlib import Path

from purba import use
from stocks import Held, Jobs, Queue


def runs(name):
    path = Path(f"../{name}.runs")
    with path.open("a") as file:
        file.write("x")
    return path.stat().st_size


# The held connection makes each later expectation a replay's. Only the second run of the
# test, the replay, changes the stock as it reads.
def test_only_a_replay_changes_it(db=use(Held)) -> None:
    db.execute("insert into users values ('ann')")
    run = runs("replay")

    assert db.execute("select count(*) from users").fetchone() == (1,)
    assert drop(db, run) == True


def drop(db, run):
    if run > 1:
        db.execute("delete from users")
    return True


# The first two runs read otherwise in turn, so purba runs the test again; the third run changes the stock.
def test_only_an_extra_run_changes_it(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    run = runs("extra")
    PARENT.append(os.getpid())

    assert len(jobs.items()) == 1
    assert odd(jobs, run) == True


def odd(jobs, run):
    if run > 1:
        jobs.clear()
    return "only" not in os.environ and os.getpid() == PARENT[-1]


PARENT = []


def test_later(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")

    assert jobs.items() == ["mail"]

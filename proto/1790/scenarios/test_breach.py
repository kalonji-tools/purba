from pathlib import Path

from purba import use
from stocks import Held, Jobs, Queue, Users, add, rows, take


def test_one_expectation(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")

    assert jobs.pop() == "mail"


def test_first_of_two(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    jobs.put("bill")

    assert jobs.pop() == "mail"
    assert len(jobs.items()) == 1


def test_second_of_two(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")

    assert len(jobs.items()) == 1
    assert jobs.pop() == "mail"


# The first run of the change leaves nothing for the second to change.
def test_a_change_that_repeats_to_nothing(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")

    assert jobs.path.exists() == True
    assert jobs.clear() == 0


def test_a_shared_table(db: Path = use(Users)) -> None:
    add(db, "ann")

    assert take(db, "ann") == 1


def test_an_open_connection(db=use(Held)) -> None:
    db.execute("insert into users values ('ann')")

    assert db.execute("select count(*) from users").fetchone() == (1,)
    assert db.execute("delete from users where name = 'ann'").rowcount == 1


def test_a_reading_that_fails(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")

    assert jobs.pop() == "bill"


def test_a_reading_that_raises(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")

    assert jobs.pop()["to"] == "ann"

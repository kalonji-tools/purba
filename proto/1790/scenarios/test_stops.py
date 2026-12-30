# The first of three expectations changes the stock: `acts.count` holds a line for each run of the act.
from purba import use
from stocks import Held, Jobs, Queue, count


def test_forks(jobs: Queue = use(Jobs)) -> None:
    count("acts")
    jobs.put("mail")

    assert jobs.pop() == "mail"
    assert jobs.items() == []
    assert len(jobs.items()) == 0


# The stock holds a connection, so purba asks for replays.
def test_replays(db=use(Held)) -> None:
    count("acts")
    db.execute("insert into users values ('ann')")

    assert db.execute("delete from users").rowcount == 1
    assert db.execute("select count(*) from users").fetchone() == (0,)
    assert db.execute("select name from users").fetchall() == []

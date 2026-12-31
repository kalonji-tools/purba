from purba import use
from stocks import Jobs, Queue, Users


def test_the_only_one(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    assert jobs.pop() == "mail"


def test_the_first_of_two(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    jobs.put("bill")
    assert jobs.pop() == "mail"
    assert len(jobs.items()) == 1


def test_the_second_of_two(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    assert len(jobs.items()) == 1
    assert jobs.pop() == "mail"


# The process that reads the second expectation alone leaves nothing for the case to change.
def test_a_change_that_happens_once(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    assert jobs.path.name == "jobs.txt"
    assert jobs.clear() == "cleared"


def test_an_expectation_that_does_not_hold(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    assert jobs.pop() == "bill"


def test_a_checkpoint(users: Queue = use(Users)) -> None:
    users.put("ann")
    assert users.pop() == "ann"


def test_a_checkpoint_in_the_first(users: Queue = use(Users)) -> None:
    users.put("ann")
    users.put("ben")
    assert users.pop() == "ann"
    assert len(users.items()) == 1


def test_a_checkpoint_in_the_second(users: Queue = use(Users)) -> None:
    users.put("ann")
    assert len(users.items()) == 1
    assert users.pop() == "ann"


def pop_both(users: Queue, jobs: Queue) -> tuple[str, str]:
    return users.pop(), jobs.pop()


# The line names the stock that the case built first.
def test_two_stocks(jobs: Queue = use(Jobs), users: Queue = use(Users)) -> None:
    jobs.put("mail")
    users.put("ann")
    assert pop_both(users, jobs) == ("ann", "mail")


def test_the_later_of_two_stocks(jobs: Queue = use(Jobs), users: Queue = use(Users)) -> None:
    jobs.put("mail")
    users.put("ann")
    assert users.pop() == "ann"


class Tall(list[str]):
    def __repr__(self) -> str:
        return "\n".join(["rows:", *self])


class Shop:
    class Jobs(Jobs):
        def fingerprint(self, value: Queue, /) -> object:
            return Tall(value.items())


def test_a_repr_of_many_lines(jobs: Queue = use(Shop.Jobs)) -> None:
    jobs.put("mail")
    assert jobs.pop() == "mail"


def test_later(users: Queue = use(Users)) -> None:
    users.put("ben")
    assert users.items() == ["ben"]

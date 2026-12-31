from purba import use
from stocks import Jobs, Late, Queue, drop, runs


# The case raises at its second reading, so only a later fork could read the third.
def test_after_a_change(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    assert jobs.path.name == "jobs.txt"
    assert jobs.pop() == "mail"
    assert runs("third") == 1


class Counted(Late):
    def fingerprint(self, value: dict[str, int], /) -> object:
        runs("taken")
        return super().fingerprint(value)


# The process that reads the second expectation alone takes two fingerprints, and so does
# the case.
def test_after_a_raise(rows: dict[str, int] = use(Counted)) -> None:
    rows["sold"] = 2
    assert drop(rows) == "dropped"
    assert rows["sold"] == 2

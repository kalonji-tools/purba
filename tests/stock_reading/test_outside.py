from purba import use
from stocks import Link, Links, Queue, Users


# An assert inside a reading is a breach, and a fingerprint runs outside each reading.
class Checked(Users):
    def fingerprint(self, value: Queue, /) -> object:
        assert value.path.exists(), "no queue"
        return super().fingerprint(value)


def test_a_fingerprint_that_asserts(users: Queue = use(Checked)) -> None:
    users.put("ann")
    assert users.items() == ["ann"]
    assert len(users.items()) == 1


def test_a_value_that_closes(link: Link = use(Links)) -> None:
    name = type(link).__name__
    assert name == "Link"

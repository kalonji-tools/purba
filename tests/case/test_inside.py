from purba import case


class Library:
    def __init__(self) -> None:
        self.members: list[str] = []
        self.rows: dict[str, int] = {}

    def join(self, name: str) -> None:
        self.members.append(name)
        self.rows[name] = len(self.members)


def test_list(name: str) -> None:
    library = Library()
    library.join(name)
    assert library.members == [name]


as_list = case(test_list, name="ann")


def test_tuple(name: str) -> None:
    library = Library()
    library.join(name)
    assert tuple(library.members) == (name,)


as_tuple = case(test_tuple, name="ann")


def test_set(name: str) -> None:
    library = Library()
    library.join(name)
    assert set(library.members) == {name}


as_set = case(test_set, name="ann")


def test_rows(name: str, rank: int) -> None:
    library = Library()
    library.join(name)
    assert library.rows == {name: rank}


as_key = case(test_rows, name="ann", rank=1)


def test_nested(name: str) -> None:
    library = Library()
    library.join(name)
    assert {"members": library.members} == {"members": [name]}


as_nested = case(test_nested, name="ann")


def test_spread(base: dict[str, int]) -> None:
    library = Library()
    library.join("ann")
    assert library.rows == {**base}


as_spread = case(test_spread, base={"ann": 1})


def test_left(name: str) -> None:
    library = Library()
    library.join(name)
    assert [name] == library.members


as_left = case(test_left, name="ann")


def test_twice(name: str) -> None:
    library = Library()
    library.join(name)
    library.join(name)
    assert library.rows == {name: 1}


twice = case(test_twice, name="ann")

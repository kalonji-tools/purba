from cases import case, use
from library import card, greet, join


def test_list(name: str) -> None:
    members = join(name)
    assert members == [name]


as_list = case(test_list, name="ann")


def test_tuple(name: str) -> None:
    members = tuple(join(name))
    assert members == (name,)


as_tuple = case(test_tuple, name="ann")


def test_set(name: str) -> None:
    members = set(join(name))
    assert members == {name}


as_set = case(test_set, name="ann")


def test_nested(name: str) -> None:
    got = card(name)
    assert got == {"name": name, "books": {"held": [name]}}


nested = case(test_nested, name="ann")


def test_key(name: str) -> None:
    got = card(name)
    assert got["books"] == {"held": [name]}


key = case(test_key, name="ann")


def test_bare(name: str) -> None:
    members = join(name)
    assert members[0] == name


bare = case(test_bare, name="ann")


def test_operator(name: str) -> None:
    greeting = greet(name)
    assert greeting == name + "!"


operator = case(test_operator, name="ann")


def test_case_computes(name: str) -> None:
    members = join(name)
    assert members == [name]


computes = case(test_case_computes, name="ann".upper())


def make_name() -> str:
    return "ann"


def test_no_case(name: str = use(make_name)) -> None:
    members = join(name)
    assert members[0] == name


def test_no_case_list(name: str = use(make_name)) -> None:
    members = join(name)
    assert members == [name]

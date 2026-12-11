"""A test with cases, with and without a default. Each `# ✗` line leaves out a parameter with no
default. Under FORM_DEFAULTS=none the runner refuses test_kept, which keeps `= use(cat)`."""

from __future__ import annotations

from cases import case, use


class Member:
    def __init__(self, name: str) -> None:
        self.name = name


def cat() -> Member:
    return Member("cat")


def dog() -> Member:
    return Member("dog")


def test_kept(expected: str, member: Member = use(cat)) -> None:
    assert member.name == expected, f"member is {member.name!r}"


def test_bare(expected: str, member: Member) -> None:
    assert member.name == expected, f"member is {member.name!r}"


kept_left = case(test_kept, expected="cat")
kept_given = case(test_kept, expected="dog", member=use(dog))
bare_given = case(test_bare, expected="dog", member=use(dog))
bare_left = case(test_bare, expected="cat")  # ✗
bare_no_expected = case(test_bare, member=use(dog))  # ✗

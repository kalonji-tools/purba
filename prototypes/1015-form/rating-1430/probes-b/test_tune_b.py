"""Form B: `tune=[use(f, key=…)]` on a case sets an input of a fixture that the test does not name,
and a TUNE nested in another fixture's inputs is refused."""

from __future__ import annotations

from library import cat, stocked
from lending import Library, Member

from cases import case, use


def test_lend(
    title: str,
    left: list[str],
    library: Library = use(stocked),
    member: Member = use(cat),
) -> None:
    """plain PASS, few PASS, deep PASS, nested REFUSED, twice REFUSED. Says "set them in the case:
    `tune=[use(stocked, books=…)]`" Says "sets the inputs of stocked twice" """
    library.lend(member, title)
    assert library.shelf == left
    assert member.library.shelf == left
    assert len(member.library.loans) == 1


plain = case(test_lend, title="Emma", left=[])
few = case(test_lend, title="Dune", left=["Emma"], library=use(stocked, books=("Dune", "Emma")))
deep = case(test_lend, title="Dune", left=[], tune=[use(stocked, books=("Dune",))])
nested = case(test_lend, title="Dune", left=[], member=use(cat, library=use(stocked, books=("Dune",))))
twice = case(
    test_lend,
    title="Dune",
    left=[],
    library=use(stocked, books=("Dune",)),
    tune=[use(stocked, books=("Emma",))],
)


def unread(size: int = 1) -> int:
    return size


def test_member_only(member: Member = use(cat)) -> None:
    """reaches PASS, unreached REFUSED, bare REFUSED. Says "tune=[use(unread, …)] sets the inputs
    of unread, which no input of test_member_only uses" Says "tune holds `use(fixture, key=…)`
    only" """
    member.library.lend(member, "Dune")
    assert member.library.shelf == []


reaches = case(test_member_only, tune=[use(stocked, books=("Dune",))])
unreached = case(test_member_only, tune=[use(unread, size=2)])
bare = case(test_member_only, tune=[use(stocked)])

"""TUNE and nest: a case sets an input of a fixture, and the case has one value of that fixture.
The test's `library` comes first, so the runner builds `stocked` before `cat` asks for it."""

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
    """plain PASS, few PASS, deep PASS: the test and cat read one library in each case."""
    library.lend(member, title)
    assert library.shelf == left
    assert member.library.shelf == left
    assert len(member.library.loans) == 1


plain = case(test_lend, title="Emma", left=[])
few = case(test_lend, title="Dune", left=["Emma"], library=use(stocked, books=("Dune", "Emma")))
deep = case(test_lend, title="Dune", left=[], member=use(cat, library=use(stocked, books=("Dune",))))

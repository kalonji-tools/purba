"""The test of the record of a case, and its first case. Only diffed, never run."""

from cases import case, use


def test_lend(member: Member = use(cat), library: Library = use(stocked)) -> None: ...


few = case(test_lend, library=use(stocked, books=("Dune",)))

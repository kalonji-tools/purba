"""Joining the library and lending from it. Fixtures build the library and a member; a pipeline
of stages runs from a member to a book given back late. Each stage checks its own step, and later
tests start from it."""

from __future__ import annotations

from cases import before, case, raises, use
from lending import Closed, Library, Loan, Member, NotOnShelf, clear_notices, notices


def stocked() -> Library:
    """A fixture: a library with two books on its shelf."""
    library = Library()
    library.stock("Dune", "Emma")
    return library


def cat(library: Library = use(stocked)) -> Member:
    """A fixture that uses a fixture: cat, a member of the stocked library."""
    return library.join("cat")


def test_lend_to_a_member(member: Member = use(cat), library: Library = use(stocked)) -> None:
    """The test and `cat` share one stocked library in each case."""
    library.lend(member, "Dune")
    assert library.shelf == ["Emma"]
    assert [loan.member.name for loan in library.loans] == ["cat"]


def test_join(name: str, library: Library) -> Member:
    """A stage: it checks its own act, then hands the member on."""
    member = library.join(name)
    assert library.members == [name]
    assert member.name == name
    return member


ann = case(test_join, name="ann", library=use(stocked))
bob = case(test_join, name="bob", library=use(stocked))


def test_second_member(member: Member = use(ann)) -> None:
    """Takes the stage `ann`: bob joins the same library after her."""
    member.library.join("bob")
    assert member.library.members == ["ann", "bob"]


def test_borrow(title: str, due: int, member: Member) -> Loan:
    """A stage on a stage: ann borrows a book."""
    loan = member.library.lend(member, title)
    assert loan.due == due
    assert member.library.shelf == ["Emma"]
    return loan


dune = case(test_borrow, title="Dune", due=21, member=use(ann))


def test_late(days: int, loan: Loan) -> Loan:
    """A stage on `dune`: time passes."""
    loan.member.library.wait(days)
    assert loan.member.library.today == days
    return loan


late = case(test_late, days=30, loan=use(dune))


@before(clear_notices)
def test_give_back(fine: int, notice: str, loan: Loan) -> None:
    """Three stages up: the book comes back nine days late. `@before` drops the notice of the loan,
    which an earlier stage sent."""
    paid = loan.member.library.give_back(loan)
    assert paid == fine
    assert loan.member.library.shelf == ["Emma", "Dune"]
    assert notices() == [notice]


nine_days = case(test_give_back, fine=90, notice="ann owes 90", loan=use(late))


def test_lent_book_is_not_on_the_shelf(loan: Loan = use(dune)) -> None:
    """An expected raise: Dune is out."""
    with raises(NotOnShelf, match="Dune") as caught:
        loan.member.library.lend(loan.member, "Dune")
    assert str(caught.value) == "'Dune' is not on the shelf"


def test_closed_library_lends_nothing(member: Member = use(bob)) -> None:
    """A `with` setup: while the library is closed, a loan raises; after it, the shelf is whole."""
    library = member.library
    with library.closed():
        with raises(Closed, match="closed"):
            library.lend(member, "Emma")
    assert library.open is True
    assert library.shelf == ["Dune", "Emma"]

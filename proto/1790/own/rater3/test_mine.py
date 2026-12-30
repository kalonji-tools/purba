from purba import use

from shop.journal import Journal
from shop.scores import Scores
from stocks import JournalFile, ScoresList


def test_the_best_score_wins(scores: Scores = use(ScoresList)) -> None:
    scores.add("ann", 3)
    scores.add("bo", 9)

    assert scores.count() == 2
    assert scores.best() == "bo"


def test_a_journal_knows_its_last_note(journal: Journal = use(JournalFile)) -> None:
    journal.note("open")
    journal.note("sold tea")

    assert journal.last == "sold tea"

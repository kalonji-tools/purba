# doctest makes a Pdb of its own, and stops nowhere.
import doctest


def shout(word: str) -> str:
    """
    >>> shout("a")
    'A'
    """
    return word.upper()


def test_doctest() -> None:
    print("HIDDEN of a pass")
    runner = doctest.DocTestRunner()
    for each in doctest.DocTestFinder().find(shout, "shout", globs={"shout": shout}):
        runner.run(each)
    assert runner.failures == 0

import doctest


def shout(word: str) -> str:
    """
    >>> shout("a")
    'A'
    """
    return word.upper()


def test_doctest_starts_no_debugger() -> None:
    print("HIDDEN of a pass")
    finder, runner = doctest.DocTestFinder(), doctest.DocTestRunner()
    for each in finder.find(shout, "shout", globs={"shout": shout}):
        runner.run(each)
    assert runner.failures == 0

import threading
import warnings

from made import edits
from purba import use


def edits_and_raises():
    warnings.filters.insert(0, ("ignore", None, Warning, None, 0))
    raise ValueError("no")


def adds():
    warnings.simplefilter("ignore")


def in_a_thread():
    thread = threading.Thread(target=adds)
    thread.start()
    thread.join()
    return 1


def test_an_edit_and_a_raise():
    got = edits_and_raises()
    assert got == 1


def test_an_edit_in_a_fixture_of_another_file(n=use(edits)):
    got = n
    assert got == 1


def test_a_filter_in_a_thread():
    got = in_a_thread()
    assert got == 1

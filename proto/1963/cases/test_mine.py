import importlib
import inspect
import threading
import warnings
from concurrent.futures import ThreadPoolExecutor

import keeps


def imports_all():
    with ThreadPoolExecutor(8) as pool:
        list(pool.map(importlib.import_module, [f"lib{i}" for i in range(1, 31)]))
    return sum("lib" in str(held[1]) for held in warnings.filters)


def beside_a_busy_thread():
    stop = threading.Event()
    thread = threading.Thread(target=keeps.busy, args=(stop,))
    thread.start()
    return stop, thread


def test_threads_that_import():
    got = imports_all()
    assert got == 0


def test_library_keeps_a_block_open():
    with keeps.quiet() as got:
        more = got + 1
    last = more + 1
    assert last == 3


def test_signature():
    got = list(inspect.signature(warnings.simplefilter).parameters)
    assert got == ["action", "category", "lineno", "append"]


def test_busy_thread():
    stop, thread = beside_a_busy_thread()
    a = 1
    b = a + 1
    c = b + 1
    d = c + 1
    e = d + 1
    f = e + 1
    g = f + 1
    stop.set()
    thread.join()
    assert g == 7


# purba: suppress[unexpected-warning] the probe compares a fork with a replay
def test_strict_then_warns_by_a_replay():
    one = keeps.strict()
    thread = threading.Event()
    held = open("pyproject.toml")
    got = one
    assert got == 1
    assert keeps.warns() == 1
    assert held.name == "pyproject.toml"

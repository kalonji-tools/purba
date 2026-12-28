import asyncio
import multiprocessing
import random
import threading

import faker
import numpy as np
from say import hold, say

FAKE = faker.Faker()


def draws(name: str, pipe) -> None:
    pipe.send((name, random.random(), FAKE.pyint(0, 10**6), np.random.random(), random.Random().random()))


def test_children() -> None:
    context = multiprocessing.get_context("fork")
    for name in ("child 1", "child 2"):
        ours, theirs = context.Pipe()
        child = context.Process(target=draws, args=(name, theirs))
        child.start()
        got = ours.recv()
        child.join()
        for what, value in zip(("random", "Faker", "numpy's np.random", "Random() in the child"), got[1:]):
            say(name, what, value)
    hold()
    assert got != 1
    assert got != 2


def test_thread() -> None:
    hold()
    drawn = []
    thread = threading.Thread(target=lambda: drawn.append((random.random(), random.Random().random())))
    thread.start()
    thread.join()
    say("a thread", "random", drawn[0][0])
    got = say("a thread", "Random() in the thread", drawn[0][1])
    assert got != 2
    assert got != 3


async def test_async() -> None:
    hold()
    await asyncio.sleep(0)
    say("an async test", "random", random.random())
    got = say("an async test", "Random() in the test", random.Random().random())
    assert got != 2
    assert got != 3

"""Writes what a test drew, with the process that drew it."""
import os
import threading


def say(label, name, value):
    line = f"{label}\t{name}\t{os.getpid()}\t{value!r}\n"
    with open(os.environ["LOG"], "a") as log:
        log.write(line)
    return value


def hold():
    """A thread that stays alive, so that a replay reads the second expectation."""
    threading.Thread(target=threading.Event().wait, daemon=True).start()

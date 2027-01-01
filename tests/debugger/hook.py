import pdb
import sys


def enter() -> None:
    pdb.Pdb().set_trace(sys._getframe(1))


def trace() -> None:
    pdb.set_trace()
    print("the hook goes on")


def note() -> None:
    print("the hook starts nothing")


def use_note() -> None:
    sys.breakpointhook = note

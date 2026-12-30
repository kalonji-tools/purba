"""A module that a test imports in its act, and whose import calls a function."""


def value() -> int:
    return 1


VALUE = value()

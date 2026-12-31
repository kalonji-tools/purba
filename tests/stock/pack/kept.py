import sys
from pathlib import Path

import stocks


# test_name_long.py imports it as `pack.kept`, and test_name_short.py as `kept`.
class Kept(stocks.Leaky):
    pass


# Its fingerprint raises once its restore ran.
class Unread(stocks.Blind):
    pass


# Each class on it names a file of its own.
class Named(stocks.Leaky):
    rows = "named.txt"

    def open(self) -> Path:
        rows = Path("..", self.rows)
        rows.touch()
        return rows


def forget() -> str:
    return sys.modules.pop("kept").__name__

import time

from shop.log import Log


class Visit:
    """How long a visitor stays, in hundredths of a second."""

    def __init__(self, visitor: str) -> None:
        self.visitor = visitor
        self.log = Log()
        self.came = int(time.time() * 100)
        self.left = self.came

    def leave(self) -> None:
        self.left = int(time.time() * 100)
        self.log.lines.put(f"{self.visitor} left")

    @property
    def length(self) -> int:
        return self.left - self.came

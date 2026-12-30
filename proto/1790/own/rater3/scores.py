class Scores:
    def __init__(self) -> None:
        self.points: list[tuple[int, str]] = []

    def add(self, name: str, points: int) -> None:
        self.points.append((points, name))

    def count(self) -> int:
        return len(self.points)

    def best(self) -> str:
        self.points.sort(reverse=True)
        return self.points[0][1]

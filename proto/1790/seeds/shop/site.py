import json
from pathlib import Path


class Site:
    def __init__(self, path: Path) -> None:
        self.path = path
        self.save({"title": "Home", "pages": {}, "views": {}})

    def load(self) -> dict:
        return json.loads(self.path.read_text())

    def save(self, state: dict) -> None:
        self.path.write_text(json.dumps(state))

    def publish(self, name: str, text: str) -> None:
        state = self.load()
        state["pages"][name] = text
        state["views"][name] = 0
        self.save(state)

    def title(self) -> str:
        return self.load()["title"]

    def page(self, name: str) -> str:
        state = self.load()
        state["views"][name] += 1
        self.save(state)
        return state["pages"][name]

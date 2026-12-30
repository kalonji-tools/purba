import json
from pathlib import Path


class Till:
    def __init__(self, path: Path) -> None:
        self.path = path
        path.write_text(json.dumps({"coins": []}))

    def add(self, coin: int) -> None:
        state = json.loads(self.path.read_text())
        state["coins"].append(coin)
        self.path.write_text(json.dumps(state))

    def close(self) -> None:
        self.path.write_text(json.dumps({"closed": True}))

    def state(self) -> str:
        return "closed" if "closed" in json.loads(self.path.read_text()) else "open"

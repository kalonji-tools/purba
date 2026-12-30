from pathlib import Path


def send(name: str) -> str:
    order = Path("inbox", name)
    sent = order.rename(Path("done", name))
    return sent.parent.name

"""The code under test of the probes."""


def join(name: str) -> list[str]:
    return [name]


def card(name: str) -> dict[str, object]:
    return {"name": name, "books": {"held": [name]}}


def greet(name: str) -> str:
    return name + "!"

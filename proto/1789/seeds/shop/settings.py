import tomllib
from pathlib import Path

FILE = Path("settings.toml")


def theme() -> str:
    return tomllib.loads(FILE.read_text())["theme"]


def switch(name: str) -> str:
    text = FILE.read_text().replace(f'"{theme()}"', f'"{name}"')
    FILE.write_text(text)
    return theme()

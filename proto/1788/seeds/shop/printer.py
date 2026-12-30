import subprocess
from pathlib import Path


def render(folder: Path) -> str:
    """Runs the renderer in its container, which writes html/page into `folder`."""
    subprocess.run(["docker", "run", "-v", f"{folder}:/out", "renderer"], check=True)
    return (folder / "html" / "page").read_text().strip()


def clean(folder: Path) -> None:
    subprocess.run(["docker", "run", "-v", f"{folder}:/out", "renderer", "clean"], check=True)

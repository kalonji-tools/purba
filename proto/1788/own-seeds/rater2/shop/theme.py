import tarfile
from pathlib import Path


def unpack(folder: Path, name: str) -> list[str]:
    """Unpacks the theme's archive into `folder`, with the modes the archive holds."""
    with tarfile.open(Path(__file__).with_name(f"{name}.tar")) as archive:
        archive.extractall(folder, filter="tar")
    return sorted(file.name for file in (folder / name).iterdir())


class Theme:
    def __init__(self, folder: Path, name: str) -> None:
        self.folder = folder
        self.name = name

    def colour(self) -> str:
        """Unpacks the theme at the first question about it."""
        unpack(self.folder, self.name)
        return (self.folder / self.name / "colours").read_text()

import io
import tarfile
from pathlib import Path

PAGES = ["app/bin/run", "app/docs/help", "app/docs/index"]


def pack() -> bytes:
    """A release as the build makes it: its folders are read-only."""
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w") as tar:
        for name in ["app", "app/bin", "app/docs"]:
            folder = tarfile.TarInfo(name)
            folder.type, folder.mode = tarfile.DIRTYPE, 0o555
            tar.addfile(folder)
        for name in PAGES:
            file = tarfile.TarInfo(name)
            file.size, file.mode = 1, 0o444
            tar.addfile(file, io.BytesIO(b"7"))
    return out.getvalue()


class Release:
    def __init__(self, archive: bytes, folder: Path) -> None:
        self.archive = archive
        self.folder = folder

    def names(self) -> list[str]:
        with tarfile.open(fileobj=io.BytesIO(self.archive)) as tar:
            return [member.name for member in tar if member.isfile()]

    def install(self) -> int:
        """Unpacks the release with the modes of its archive."""
        with tarfile.open(fileobj=io.BytesIO(self.archive)) as tar:
            tar.extractall(self.folder, filter="fully_trusted")
        return sum(1 for path in self.folder.rglob("*") if path.is_file())

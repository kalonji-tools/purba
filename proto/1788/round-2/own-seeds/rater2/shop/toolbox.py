import io
import tarfile
from pathlib import Path


def packed() -> bytes:
    """An archive as a package store makes it: each folder in it is read-only."""
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w") as tar:
        for name in ("tools", "tools/bin"):
            folder = tarfile.TarInfo(name)
            folder.type, folder.mode = tarfile.DIRTYPE, 0o555
            tar.addfile(folder)
        for name in ("tools/version", "tools/bin/saw"):
            file = tarfile.TarInfo(name)
            file.size, file.mode = 3, 0o444
            tar.addfile(file, io.BytesIO(b"1.2"))
    return raw.getvalue()


class Toolbox:
    def __init__(self, folder: Path) -> None:
        self.folder = folder
        self.archive = packed()

    def names(self) -> list[str]:
        with tarfile.open(fileobj=io.BytesIO(self.archive)) as tar:
            return tar.getnames()

    def version(self) -> str:
        """Unpacks on the first call."""
        home = self.folder / "tools"
        if not home.exists():
            with tarfile.open(fileobj=io.BytesIO(self.archive)) as tar:
                tar.extractall(self.folder, filter="tar")
        return (home / "version").read_text()

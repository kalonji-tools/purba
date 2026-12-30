import io
import tarfile
from pathlib import Path


def _archive() -> io.BytesIO:
    """A theme as its maker ships it: each folder in the archive is read-only."""
    data = io.BytesIO()
    with tarfile.open(fileobj=data, mode="w") as tar:
        for name in ("theme", "theme/css", "theme/img"):
            folder = tarfile.TarInfo(name)
            folder.type, folder.mode = tarfile.DIRTYPE, 0o555
            tar.addfile(folder)
        for name, text in (("theme/css/site.css", b"body {}"), ("theme/img/logo", b"o")):
            file = tarfile.TarInfo(name)
            file.size, file.mode = len(text), 0o444
            tar.addfile(file, io.BytesIO(text))
    data.seek(0)
    return data


def install(folder: Path) -> Path:
    """Unpacks the theme, and keeps the permissions that the archive gives."""
    with tarfile.open(fileobj=_archive()) as tar:
        tar.extractall(folder, filter="tar")
    return folder / "theme" / "css" / "site.css"


class Front:
    def __init__(self, folder: Path) -> None:
        self.folder = folder

    def title(self) -> str:
        return "Shop"

    def style(self) -> str:
        return install(self.folder).read_text()

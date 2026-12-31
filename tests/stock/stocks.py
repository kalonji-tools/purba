from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples, use

LOG = Path("../log.txt")


def log(line: str) -> None:
    with LOG.open("a") as file:
        file.write(f"{line}\n")


class Server(Samples[str], Fingerprints[str]):
    def sample(self) -> str:
        log("Server.sample")
        return "url"

    def discard(self, value: str, /) -> None:
        log(f"Server.discard {value}")

    def fingerprint(self, value: str, /) -> object:
        log("Server.fingerprint")
        return value


class Users(Checkpoints[Path, int], Fingerprints[Path]):
    def __init__(self, server: str = use(Server)) -> None:
        log(f"Users.__init__ {server}")

    def open(self) -> Path:
        log("Users.open")
        rows = Path("../users.txt")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> int:
        log("Users.checkpoint")
        return len(value.read_text().splitlines())

    def restore(self, value: Path, mark: int, /) -> None:
        log("Users.restore")
        kept = value.read_text().splitlines()[:mark]
        value.write_text("".join(f"{row}\n" for row in kept))

    def fingerprint(self, value: Path, /) -> object:
        log("Users.fingerprint")
        return value.read_text().splitlines()


# Its restore puts nothing back.
class Leaky(Checkpoints[Path, int], Fingerprints[Path]):
    def open(self) -> Path:
        log("Leaky.open")
        rows = Path("../leaky.txt")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> int:
        return 0

    def restore(self, value: Path, mark: int, /) -> None:
        log("Leaky.restore")

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text().splitlines()


# Its restore raises, and puts nothing back.
class Locked(Checkpoints[Path, int], Fingerprints[Path]):
    def open(self) -> Path:
        log("Locked.open")
        rows = Path("../locked.txt")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> int:
        return 0

    def restore(self, value: Path, mark: int, /) -> None:
        log("Locked.restore")
        raise OSError("database is locked")

    def fingerprint(self, value: Path, /) -> object:
        log("Locked.fingerprint")
        return value.read_text().splitlines()


# Its discard raises.
class Held(Samples[str], Fingerprints[str]):
    def sample(self) -> str:
        log("Held.sample")
        return "held"

    def discard(self, value: str, /) -> None:
        log(f"Held.discard {value}")
        raise RuntimeError("still in use")

    def fingerprint(self, value: str, /) -> object:
        return value


# Its fingerprint raises once its restore ran.
class Blind(Checkpoints[Path, int], Fingerprints[Path]):
    restored = False

    def open(self) -> Path:
        log("Blind.open")
        rows = Path("../blind.txt")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> int:
        return 0

    def restore(self, value: Path, mark: int, /) -> None:
        log("Blind.restore")
        self.restored = True

    def fingerprint(self, value: Path, /) -> object:
        log("Blind.fingerprint")
        if self.restored:
            raise KeyError("rows")
        return value.read_text().splitlines()


# Its own `KeyboardInterrupt`, which no signal caused, stops its restore.
class Breaks(Checkpoints[Path, int], Fingerprints[Path]):
    def open(self) -> Path:
        log("Breaks.open")
        rows = Path("../breaks.txt")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> int:
        return 0

    def restore(self, value: Path, mark: int, /) -> None:
        log("Breaks.restore")
        raise KeyboardInterrupt

    def fingerprint(self, value: Path, /) -> object:
        log("Breaks.fingerprint")
        return value.read_text().splitlines()


# Its restore raises, and then its fingerprint raises too.
class Jammed(Checkpoints[Path, int], Fingerprints[Path]):
    restored = False

    def open(self) -> Path:
        log("Jammed.open")
        rows = Path("../jammed.txt")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> int:
        return 0

    def restore(self, value: Path, mark: int, /) -> None:
        log("Jammed.restore")
        self.restored = True
        raise OSError("database is locked")

    def fingerprint(self, value: Path, /) -> object:
        log("Jammed.fingerprint")
        if self.restored:
            raise KeyError("rows")
        return value.read_text().splitlines()


# It subclasses no Fingerprints, so each test of another module that takes it is refused.
class Unwatched(Samples[int]):
    def sample(self) -> int:
        return 1

    def discard(self, value: int, /) -> None:
        pass


# Its restore puts the rows back in the case, and from the replay on puts
# nothing back.
class Sloppy(Checkpoints[Path, int], Fingerprints[Path]):
    def open(self) -> Path:
        log("Sloppy.open")
        rows = Path("../sloppy.txt")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> int:
        return len(value.read_text().splitlines())

    def restore(self, value: Path, mark: int, /) -> None:
        log("Sloppy.restore")
        done = Path("../restored")
        if done.exists():
            return
        done.touch()
        kept = value.read_text().splitlines()[:mark]
        value.write_text("".join(f"{row}\n" for row in kept))

    def fingerprint(self, value: Path, /) -> object:
        log("Sloppy.fingerprint")
        return value.read_text().splitlines()

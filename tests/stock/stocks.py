from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples, use

LOG = Path("log.txt")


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
        rows = Path("users.txt")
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
        rows = Path("leaky.txt")
        rows.touch()
        return rows

    def checkpoint(self, value: Path, /) -> int:
        return 0

    def restore(self, value: Path, mark: int, /) -> None:
        log("Leaky.restore")

    def fingerprint(self, value: Path, /) -> object:
        return value.read_text().splitlines()

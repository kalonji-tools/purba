# PROTOTYPE, throwaway: the tester's stocks under the nominal bases of PR 1529.
# Each line that a checker may flag carries a tag, [Xn], so run.sh can set the two variants side by side.
from collections.abc import Iterator
from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples, use

type Url = str


class Server(Samples[Url], Fingerprints[Url]):
    def sample(self) -> Url: return "u"
    def discard(self, value: Url, /) -> None: ...
    def fingerprint(self, value: Url, /) -> object: return value


class UsersDb(Checkpoints[Path, int], Fingerprints[Path]):
    def __init__(self, rows: int = 3, server: Url = use(Server)) -> None: ...  # [S1] a stock names a stock
    def open(self) -> Path: return Path()
    def checkpoint(self, value: Path, /) -> int: return 0
    def restore(self, value: Path, mark: int, /) -> None: ...
    def fingerprint(self, value: Path, /) -> object: return value


class AsyncServer(Samples[Url], Fingerprints[Url]):
    async def sample(self) -> Url: return "u"  # [M1] an async sample
    def discard(self, value: Url, /) -> None: ...
    def fingerprint(self, value: Url, /) -> object: return value


class YieldServer(Samples[Url], Fingerprints[Url]):
    def sample(self) -> Iterator[Url]:  # [M2] a sample that yields
        yield "u"
    def discard(self, value: Url, /) -> None: ...
    def fingerprint(self, value: Url, /) -> object: return value


class AsyncDiscard(Samples[Url], Fingerprints[Url]):
    def sample(self) -> Url: return "u"
    async def discard(self, value: Url, /) -> None: ...  # [M3] an async discard
    def fingerprint(self, value: Url, /) -> object: return value


class Lacks(Checkpoints[Path, int], Fingerprints[Path]):  # [C1] lacks restore
    def open(self) -> Path: return Path()
    def checkpoint(self, value: Path, /) -> int: return 0
    def fingerprint(self, value: Path, /) -> object: return value


class Both(Samples[Url], Checkpoints[Url, int], Fingerprints[Url]):  # [C2] both kinds
    def sample(self) -> Url: return "u"
    def discard(self, value: Url, /) -> None: ...
    def open(self) -> Url: return "u"
    def checkpoint(self, value: Url, /) -> int: return 0
    def restore(self, value: Url, mark: int, /) -> None: ...
    def fingerprint(self, value: Url, /) -> object: return value


class MixedT(Samples[Url], Fingerprints[Path]):  # [C3] Samples[Url] with Fingerprints[Path]
    def sample(self) -> Url: return "u"
    def discard(self, value: Url, /) -> None: ...
    def fingerprint(self, value: Path, /) -> object: return value


class Sampler:  # [C4] no stock: a helper whose method names match Samples
    def sample(self) -> float: return 0.5
    def discard(self, value: float, /) -> None: ...


def test_ok(db: Path = use(UsersDb), url: Url = use(Server)) -> None: ...  # [U1] two stocks
def test_tune(db: Path = use(UsersDb, rows=5)) -> None: ...  # [U2] a value for a stock's parameter
def test_badkey(db: Path = use(UsersDb, nope=5)) -> None: ...  # [U3] a key the stock lacks
def test_badtype(db: Path = use(UsersDb, rows="5")) -> None: ...  # [U4] a value of the wrong type
def test_wrongT(db: Url = use(UsersDb)) -> None: ...  # [U5] the stock gives Path, the test says Url
def test_lacks(db: Path = use(Lacks)) -> None: ...  # [U6] use of the stock that lacks restore
def test_both(u: Url = use(Both)) -> None: ...  # [U7] use of the stock of both kinds
def test_mixed(u: Url = use(MixedT)) -> None: ...  # [U8] use of the mixed stock
def test_async(u: Url = use(AsyncServer)) -> None: ...  # [U9] use of the async stock
def test_sampler(s: Sampler = use(Sampler)) -> None: ...  # [U10] use of the helper, as a plain fixture
def test_yield(u: Url = use(YieldServer)) -> None: ...  # [U11] use of the stock whose sample yields
def test_adiscard(u: Url = use(AsyncDiscard)) -> None: ...  # [U12] use of the stock whose discard is async

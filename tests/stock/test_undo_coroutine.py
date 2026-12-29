import threading

from purba import Fingerprints, Samples, use
from stocks import log


async def later() -> None: ...


# Its discard gives a coroutine, as purba undoes it.
class Lazy(Samples[str], Fingerprints[str]):
    def sample(self) -> str:
        log("Lazy.sample")
        return "lazy"

    def discard(self, value: str, /) -> None:
        log("Lazy.discard")
        return later()  # type: ignore[return-value]

    def fingerprint(self, value: str, /) -> object:
        return value


# A thread alive at the first expectation would make a replay read the second one.
def test_lazy(lazy: str = use(Lazy)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = len(lazy)
    assert got == 4
    assert got > 3

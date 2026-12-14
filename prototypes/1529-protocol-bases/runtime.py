"""PROTOTYPE, throwaway: how purba would tell the kind of a stock at run time, nominal bases beside protocols.

The nominal side stands in for the Rust bases of PR 1529 with plain classes and a check by hand, as the kit's
`#[new]` would do. The protocol side uses `typing.runtime_checkable`. `kind` mirrors the records: a stock has
Fingerprints and exactly one of Samples and Checkpoints. The protocol rules are a sketch of this prototype.
"""

import inspect
import sys
from typing import Protocol, runtime_checkable


# --- nominal: a class is a stock only when it names a base ---------------------------------------------------
class NSamples:
    REQUIRED = ("sample", "discard")


class NCheckpoints:
    REQUIRED = ("open", "checkpoint", "restore")


class NFingerprints:
    REQUIRED = ("fingerprint",)


def nominal_kind(cls: type) -> str:
    s, c, f = issubclass(cls, NSamples), issubclass(cls, NCheckpoints), issubclass(cls, NFingerprints)
    if not (s or c or f):
        return "plain fixture: purba calls the class and gives its instance"
    if s and c:
        return "refused: both Samples and Checkpoints"
    if not (s or c):
        return "refused: neither Samples nor Checkpoints"
    if not f:
        return "refused: stock-without-fingerprints"
    for base in (NSamples, NCheckpoints, NFingerprints):
        if issubclass(cls, base):
            lacking = [m for m in base.REQUIRED if not callable(getattr(cls, m, None))]
            if lacking:
                return f"refused as the module loads: lacks {', '.join(lacking)}"
    return f"stock: {'Samples' if s else 'Checkpoints'}"


# --- protocols: a class is a stock when its methods match ------------------------------------------------------
@runtime_checkable
class PSamples(Protocol):
    def sample(self) -> object: ...
    def discard(self, value: object, /) -> None: ...


@runtime_checkable
class PCheckpoints(Protocol):
    def open(self) -> object: ...
    def checkpoint(self, value: object, /) -> object: ...
    def restore(self, value: object, mark: object, /) -> None: ...


@runtime_checkable
class PFingerprints(Protocol):
    def fingerprint(self, value: object, /) -> object: ...


def protocol_kind(cls: type) -> str:
    s, c, f = issubclass(cls, PSamples), issubclass(cls, PCheckpoints), issubclass(cls, PFingerprints)
    if not (s or c):
        return "plain fixture: purba calls the class and gives its instance"
    if s and c:
        return "refused: both Samples and Checkpoints"
    if not f:
        return "refused: stock-without-fingerprints"
    return f"stock: {'Samples' if s else 'Checkpoints'}"


# --- the tester's classes: each has a nominal twin and a protocol twin ----------------------------------------
def methods(*names: str, restore_args: int = 2) -> dict[str, object]:
    body: dict[str, object] = {}
    for name in names:
        if name == "restore" and restore_args == 0:
            body[name] = lambda self: None  # a restore that takes no value and no mark
        else:
            body[name] = lambda self, *a: None
    return body


CASES: list[tuple[str, tuple[type, ...], dict[str, object]]] = [
    ("UsersDb, a Checkpoints stock", (NCheckpoints, NFingerprints), methods("open", "checkpoint", "restore", "fingerprint")),
    ("Lacks, a Checkpoints stock with no restore", (NCheckpoints, NFingerprints), methods("open", "checkpoint", "fingerprint")),
    ("Both kinds", (NSamples, NCheckpoints, NFingerprints), methods("sample", "discard", "open", "checkpoint", "restore", "fingerprint")),
    ("A Samples stock that forgot Fingerprints", (NSamples,), methods("sample", "discard")),
    ("Sampler, a helper with sample and discard", (), methods("sample", "discard")),
    ("Cache, a helper with open, checkpoint, restore and fingerprint", (), methods("open", "checkpoint", "restore", "fingerprint")),
    ("KeyPair, a helper with fingerprint", (), methods("fingerprint")),
    ("WrongSig, restore that takes no value and no mark", (NCheckpoints, NFingerprints), methods("open", "checkpoint", "restore", "fingerprint", restore_args=0)),
]


def main() -> None:
    print(f"Python {sys.version.split()[0]}")
    for label, nominal_bases, body in CASES:
        nominal_cls = type("N", nominal_bases, dict(body))
        protocol_cls = type("P", (), dict(body))
        print(f"\n{label}")
        print(f"  nominal : {nominal_kind(nominal_cls)}")
        print(f"  protocol: {protocol_kind(protocol_cls)}")
        restore = body.get("restore")
        if restore is not None and len(inspect.signature(restore).parameters) == 1:  # type: ignore[arg-type]
            print("  note    : neither run-time check reads the signature of restore")


if __name__ == "__main__":
    main()

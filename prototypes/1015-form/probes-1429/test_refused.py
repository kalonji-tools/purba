"""Each TUNE that the candidates of #1427 refuse, before the run. The calls a type checker refuses
too carry no ignore comment: the runner is what this file probes."""

from __future__ import annotations

import hashlib
import shutil
import tempfile
from pathlib import Path

from library import cat, stocked
from lending import Library, Member

from cases import Fingerprints, Samples, case, use


class LogDir(Samples[Path], Fingerprints[Path]):
    def sample(self) -> Path:
        return Path(tempfile.mkdtemp(prefix="p1429-"))

    def discard(self, value: Path, /) -> None:
        shutil.rmtree(value)

    def fingerprint(self, value: Path, /) -> object:
        return hashlib.sha256(str(sorted(value.rglob("*"))).encode()).hexdigest()


def named(name: str) -> Library:
    library = Library()
    library.join(name)
    return library


def test_two_tunes(
    member: Member = use(cat), library: Library = use(stocked, books=("Dune",))
) -> None:
    """once PASS, twice REFUSED. Says "sets the inputs of stocked twice, at test_refused.py:35 and
    test_refused.py:44" """
    library.lend(member, "Dune")
    assert library.shelf == []


once = case(test_two_tunes)
twice = case(test_two_tunes, member=use(cat, library=use(stocked, books=("Emma",))))


def test_tune_a_stock(folder: Path = use(LogDir, prefix="p1429-")) -> None:
    """REFUSED before the run. Says "use(LogDir, prefix=…) sets the input of a stock; a stock's
    state comes from acts, so a case cannot set it" """
    (folder / "a").write_text("a")
    assert sorted(p.name for p in folder.iterdir()) == ["a"]


def test_tune_no_default(library: Library = use(named, name="ann")) -> None:
    """REFUSED before the run. Says "the fixture named takes name, which has no default" """
    library.join("bob")
    assert library.members == ["ann", "bob"]


def test_tune_a_wrong_key(library: Library = use(stocked, book=("Dune",))) -> None:
    """REFUSED before the run. Says "use(stocked, book=…) sets 'book', which is no input of stocked;
    did you mean 'books'?" """
    library.join("bob")
    assert library.members == ["bob"]


def test_tune_by_position(library: Library = use(stocked, ("Dune",))) -> None:
    """REFUSED before the run. Says "use(stocked, …) gives 1 value(s) by position; name each" """
    library.join("bob")
    assert library.members == ["bob"]

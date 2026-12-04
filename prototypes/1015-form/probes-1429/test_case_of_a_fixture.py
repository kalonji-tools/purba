"""A case names a fixture, not a test: refused at import, with a hint to set the fixture's input in
a case of a test. `runall.sh` greps the run for the line, since `verify.py` reads tests only."""

from __future__ import annotations

from library import stocked

from cases import case

dune = case(stocked, books=("Dune",))

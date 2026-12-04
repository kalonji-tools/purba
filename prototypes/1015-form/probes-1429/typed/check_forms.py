"""What pyright and ty say of each form of #1427's candidates. Never run: each line that ends in
`# ✗` must draw an error, and no other line may."""

from __future__ import annotations

from pathlib import Path

from library import cat, stocked
from lending import Library, Member
from test_pick import Db, pg_db, sqlite_db
from test_refused import LogDir
from test_tune import test_lend
from typing import reveal_type

from cases import case, use

# 1. use(factory, **kwargs): a TUNE is read against the factory's parameters
reveal_type(use(stocked))  # Library
reveal_type(use(stocked, books=("Dune",)))  # Library
use(stocked, book=("Dune",))  # ✗ no parameter `book`
use(stocked, books="Dune")  # ✗ str is no tuple[str, ...]
use(stocked, books=(1,))  # ✗ tuple[int] is no tuple[str, ...]

# 2. nested: the inner use gives the outer factory's parameter its type
reveal_type(use(cat, library=use(stocked, books=("Dune",))))  # Member
use(cat, library=use(pg_db))  # ✗ Db is no Library
use(cat, library=use(stocked, book=("Dune",)))  # ✗ no parameter `book`, one level down

# the case line, read against the test
few = case(test_lend, title="Dune", left=["Emma"], library=use(stocked, books=("Dune", "Emma")))
deep = case(test_lend, title="Dune", left=[], member=use(cat, library=use(stocked, books=("Dune",))))
case(test_lend, title="Dune", left=[], member=use(stocked))  # ✗ Library is no Member

# PICK and the bare forms the 1015 form had
db: Db = use(pg_db)
plain: Db = use(sqlite_db)
folder: Path = use(LogDir)

# what only the runner refuses: a checker reads these as calls
use(LogDir, prefix="p")  # ✗ LogDir() takes no `prefix`
dune = case(stocked, books=("Dune",))  # a case of a fixture: the runner refuses it
member: Member = use(cat)
library: Library = use(stocked)

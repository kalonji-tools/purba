#   the decision:
# docs/decisions/purba-puts-a-test-modules-base-folder-first-on-sys-path.md
#   the decision:
# docs/decisions/purba-puts-the-folders-of-pythonpath-after-the-base-folder.md
#   the decision:  docs/decisions/a-test-names-a-module-beside-it-only-by-its-import-line.md
#   the decision:
# docs/decisions/a-folder-of-pythonpath-that-does-not-exist-is-a-project-error.md
#   the decision:  docs/decisions/purba-refuses-a-file-that-hides-another-module.md
#   the decision:
# docs/decisions/purba-says-where-it-finds-a-module-that-a-test-fails-to-import.md
#
# What a test module can import: the modules of its base folder, of its package
# and of the folders of `pythonpath` under `[tool.purba]`. A file there that hides
# another module stops the load, and a missing module names the folder to add. Each
# test builds its project in its own folder.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

# Each test starts in its project, whose settings are empty. purba charges a case
# with a file that the case writes in the project, so a test writes beside the project.
setup() {
  unset PYTHONPATH
  mkdir "${BATS_TEST_TMPDIR:?set by bats}/project"
  cd "${BATS_TEST_TMPDIR}/project" || return
  settings
  dial='pyproject.toml project error: pythonpath under [tool.purba]'
}

# Writes `[tool.purba]` and then each line of `$@` as the project's file.
settings() {
  printf '%s\n' '[tool.purba]' "$@" >pyproject.toml
}

# Writes stdin to the file `$1`, and makes its folder.
file() {
  mkdir -p "$(dirname "$1")"
  cat >"$1"
}

# Makes each folder of `$@` a package.
package() {
  local folder
  for folder in "$@"; do
    file "${folder}/__init__.py" </dev/null
  done
}

# Writes the module `$1`, whose `value` gives 1.
helper() {
  file "$1" <<<$'def value() -> int:\n    return 1'
}

# Writes the module `$1`, whose one test calls the `value` that the line `$2`
# imports.
importing() {
  printf '%s\n' "$2" '' '' 'def test_one() -> None:' '    got = value()' \
    '    assert got == 1' | file "$1"
}

# Writes the module `$1`, whose one test passes and imports nothing.
passing() {
  file "$1" <<<$'def test_one() -> None:\n    got = 1\n    assert got == 1'
}

# Whether the run printed each line of `$@` on stdout, and nothing on stderr.
printed() {
  diff -u <(printf '%s\n' "$@") <(printf '%s\n' "${output}") || return 1
  [[ -z "${stderr}" ]]
}

# Writes the installed module `$1`, which Python finds before purba adds a folder.
installed() {
  helper "../site/$1"
  export PYTHONPATH="${BATS_TEST_TMPDIR}/site"
}

# Whether the load of the module `$1`, which holds one test, printed the error `$2`, and its
# line `$3` as the one that ran.
failed() {
  printed "$1 project error: $2" "    at $1:$3" "$1::test_one blocked: $1 did not load" \
    '1 case: 1 blocked; 1 project error' \
    'rerun 1 blocked: purba @.purba/failed.q --random-seed 81' \
    '--random-seed 81 repeats any random values of this run'
}

# Whether purba refused the module `$1`, and printed the words `$2` for the files that
# hide a module. No code of `$1` ran, so purba prints no seed.
refused() {
  printed "$1 project error: [hides-a-module] $2" "$1::test_one blocked: $1 did not load" \
    '1 case: 1 blocked; 1 project error' 'rerun 1 blocked: purba @.purba/failed.q'
}

# Whether the module `$1` lacks the module `$2`, which its first line imports, and its error
# says to add the folder `$3`.
lacks() {
  local found="ModuleNotFoundError: No module named '$2'; found $2 in $3"
  failed "$1" "${found}: add \"$3\" to pythonpath under [tool.purba] of pyproject.toml" 1
}

@test "a test imports a module beside it" {
  helper tests/helper.py
  importing tests/test_a.py 'from helper import value'

  run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_one passed' '1 case: 1 passed'
}

@test "a test in a package imports a module of its package, and of the package above" {
  package tests tests/unit
  helper tests/helper.py
  helper tests/unit/near.py
  importing tests/unit/test_near.py 'from .near import value'
  importing tests/unit/test_above.py 'from ..helper import value'
  importing tests/unit/test_whole.py 'from tests.helper import value'

  run -0 --separate-stderr purba

  printed 'tests/unit/test_above.py::test_one passed' \
    'tests/unit/test_near.py::test_one passed' \
    'tests/unit/test_whole.py::test_one passed' '3 cases: 3 passed'
}

@test "a folder with __init__.py whose name is no identifier is no package" {
  package my-tests
  helper my-tests/helper.py
  importing my-tests/test_a.py 'from helper import value'

  run -0 --separate-stderr purba

  printed 'my-tests/test_a.py::test_one passed' '1 case: 1 passed'
}

@test "a test imports the project's code from a folder of pythonpath" {
  settings 'pythonpath = ["src"]'
  helper src/shop/__init__.py
  importing tests/test_a.py 'from shop import value'

  run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_one passed' '1 case: 1 passed'
}

@test "pythonpath = [\".\"] is the root, also for a run that starts below it" {
  settings 'pythonpath = ["."]'
  helper shop.py
  importing tests/test_a.py 'from shop import value'
  cd tests

  run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_one passed' '1 case: 1 passed'
}

@test "the base folder goes first on sys.path, and then pythonpath in the order of its list" {
  settings 'pythonpath = ["second", "first"]'
  local folder
  for folder in first second tests; do
    file "${folder}/who.py" <<<"NAME = '${folder}'"
  done
  file first/only.py <<<"NAME = 'first'"
  file second/only.py <<<"NAME = 'second'"
  file tests/test_a.py <<'PY'
import sys
from pathlib import Path

import only
import who


def test_order() -> None:
    got = [who.NAME, only.NAME, *[Path(folder).name for folder in sys.path[:3]]]
    assert got == ["tests", "second", "tests", "second", "first"]
PY

  run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_order passed' '1 case: 1 passed'
}

# pytest runs a `conftest.py` by itself, and purba runs none.
@test "an unimported module beside a test never runs" {
  file tests/helper.py <<<'raise RuntimeError("helper.py ran")'
  file tests/conftest.py <<<'raise RuntimeError("conftest.py ran")'
  file tests/test_a.py <<'PY'
import sys


def test_one() -> None:
    got = sorted({"helper", "conftest"} & sys.modules.keys())
    assert got == []
PY

  run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_one passed' '1 case: 1 passed'
}

@test "two packages can each hold a test module of the same name" {
  local folder
  package one two
  for folder in one two; do
    helper "${folder}/helper.py"
    file "${folder}/test_twin.py" <<PY
from .helper import value


def test_name() -> None:
    got = (__name__, value.__module__)
    assert got == ("${folder}.test_twin", "${folder}.helper")
PY
  done

  run -0 --separate-stderr purba

  printed 'one/test_twin.py::test_name passed' 'two/test_twin.py::test_name passed' \
    '2 cases: 2 passed'
}

@test "a test module in a package holds what an import gives it" {
  package tests
  file tests/test_a.py <<'PY'
import importlib
import pickle
import sys


class Own:
    pass


def test_names() -> None:
    got = (__name__, __package__, __spec__.name, __spec__.parent)
    assert got == ("tests.test_a", "tests", "tests.test_a", "tests")


def test_parent() -> None:
    got = importlib.import_module("tests").test_a is sys.modules["tests.test_a"]
    assert got == True


def test_again() -> None:
    got = importlib.import_module("tests.test_a").Own is Own
    assert got == True


def test_pickle() -> None:
    got = type(pickle.loads(pickle.dumps(Own()))) is Own
    assert got == True
PY

  run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_names passed' 'tests/test_a.py::test_parent passed' \
    'tests/test_a.py::test_again passed' 'tests/test_a.py::test_pickle passed' \
    '4 cases: 4 passed'
}

@test "when the root is the outermost package, the name of a test module starts at the root" {
  package . tests
  file tests/test_a.py <<'PY'
def test_name() -> None:
    got = __name__
    assert got == "project.tests.test_a"
PY

  run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_name passed' '1 case: 1 passed'
}

@test "the body of a test imports a module beside it" {
  helper tests/helper.py
  file tests/test_a.py <<'PY'
def test_one() -> None:
    from helper import value

    got = value()
    assert got == 1
PY

  run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_one passed' '1 case: 1 passed'
}

# A thread lives as purba reads the first expectation, so purba runs the test again to
# read the second one. The log holds a line for each run.
@test "a replay in a package imports a module of its package" {
  package tests
  helper tests/late.py
  file tests/test_a.py <<'PY'
import threading


def test_replayed() -> None:
    threading.Thread(target=threading.Event().wait, args=(0.3,)).start()
    from .late import value

    with open("../runs", "a") as runs:
        runs.write("run\n")
    got = value()
    assert got == 1
    assert got == 2
PY

  run -1 --separate-stderr purba

  printed 'tests/test_a.py::test_replayed failed' '    assert got == 2' '      expected  2' \
    '      reading   1' '1 case: 1 failed' \
    'rerun 1 failed: purba @.purba/failed.q --random-seed 81' \
    '--random-seed 81 repeats any random values of this run' || false
  [[ "$(<../runs)" == $'run\nrun' ]]
}

# The load leaves a thread, so purba loads the module again for each test.
@test "a module that loads again for each test imports a module of its package" {
  package tests
  helper tests/helper.py
  file tests/test_a.py <<'PY'
import threading

from .helper import value

threading.Thread(target=threading.Event().wait, args=(0.5,), daemon=True).start()
with open("../loads", "a") as loads:
    loads.write("load\n")


def test_one() -> None:
    got = value()
    assert got == 1


def test_two() -> None:
    got = value()
    assert got == 1
PY

  run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_one passed' 'tests/test_a.py::test_two passed' \
    '2 cases: 2 passed' || false
  [[ "$(<../loads)" == $'load\nload\nload' ]]
}

# The child imports the test module by its name. A folder of `pythonpath` holds another
# module of that name, which writes something else. The test stops the process that
# `multiprocessing` starts beside the child, since a test leaves none alive.
@test "a spawn child runs the test module, and not another file of that name" {
  settings 'pythonpath = ["other"]'
  file other/test_a.py <<<$'def work(path: str) -> None:\n    open(path, "w").write("other")'
  file tests/test_a.py <<'PY'
import multiprocessing
import tempfile
from multiprocessing import resource_tracker
from pathlib import Path


def work(path: str) -> None:
    Path(path).write_text("own")


def test_spawn() -> None:
    path = Path(tempfile.gettempdir()) / "who.txt"
    child = multiprocessing.get_context("spawn").Process(target=work, args=(str(path),))
    child.start()
    child.join()
    resource_tracker._resource_tracker._stop()
    got = path.read_text()
    assert got == "own"
PY

  run -0 --separate-stderr purba tests

  printed 'tests/test_a.py::test_spawn passed' \
    '    ⚠ line 16 reads the private name _resource_tracker' \
    '    ⚠ line 16 reads the private name _stop' '1 case: 1 passed'
}

@test "an __init__.py that raises stops the load of each test module of its package" {
  file tests/__init__.py <<<'raise RuntimeError("no database")'
  passing tests/test_a.py
  passing tests/test_b.py

  run -4 --separate-stderr purba

  printed 'tests/test_a.py project error: RuntimeError: no database' \
    '    at tests/__init__.py:1' \
    'tests/test_a.py::test_one blocked: tests/test_a.py did not load' \
    'tests/test_b.py project error: RuntimeError: no database' \
    '    at tests/__init__.py:1' \
    'tests/test_b.py::test_one blocked: tests/test_b.py did not load' \
    '2 cases: 2 blocked; 2 project errors' \
    'rerun 2 blocked: purba @.purba/failed.q --random-seed 81' \
    '--random-seed 81 repeats any random values of this run'
}

@test "an outer __init__.py whose function raises gives the line of its call, and of the raise" {
  package tests/unit
  file tests/__init__.py <<'PY'
def connect() -> None:
    raise RuntimeError("no database")


connect()
PY
  passing tests/unit/test_a.py

  run -4 --separate-stderr purba

  printed 'tests/unit/test_a.py project error: RuntimeError: no database' \
    '    at tests/__init__.py:5' '    raised in connect() at tests/__init__.py:2' \
    'tests/unit/test_a.py::test_one blocked: tests/unit/test_a.py did not load' \
    '1 case: 1 blocked; 1 project error' \
    'rerun 1 blocked: purba @.purba/failed.q --random-seed 81' \
    '--random-seed 81 repeats any random values of this run'
}

@test "an imported module that raises gives the line of the import, and of the raise" {
  file tests/helper.py <<'PY'
def connect() -> None:
    raise RuntimeError("no database")


connect()
PY
  passing tests/test_a.py
  printf '%s\n' '' '' 'import helper' >>tests/test_a.py

  run -4 --separate-stderr purba

  printed 'tests/test_a.py project error: RuntimeError: no database' \
    '    at tests/test_a.py:6' '    raised in connect() at tests/helper.py:2' \
    'tests/test_a.py::test_one blocked: tests/test_a.py did not load' \
    '1 case: 1 blocked; 1 project error' \
    'rerun 1 blocked: purba @.purba/failed.q --random-seed 81' \
    '--random-seed 81 repeats any random values of this run'
}

# No line names line 5 of the test module, whose function calls the library.
@test "a library that raises as a module loads gives the line of the library by its whole path" {
  file ../site/shelf.py <<<$'def count() -> int:\n    raise RuntimeError("no shelf")'
  file tests/test_a.py <<'PY'
import shelf


def size() -> int:
    return shelf.count()


SIZE = size()


def test_one() -> None:
    got = SIZE
    assert got == 1
PY

  PYTHONPATH="${BATS_TEST_TMPDIR}/site" run -4 --separate-stderr purba

  local library
  library=$(cd ../site && pwd -P)
  printed 'tests/test_a.py project error: RuntimeError: no shelf' \
    '    at tests/test_a.py:8' "    raised in count() at ${library}/shelf.py:2" \
    'tests/test_a.py::test_one blocked: tests/test_a.py did not load' \
    '1 case: 1 blocked; 1 project error' \
    'rerun 1 blocked: purba @.purba/failed.q --random-seed 81' \
    '--random-seed 81 repeats any random values of this run'
}

# CPython leaves no frame of a module that it cannot compile, and its text names the line.
@test "an imported module that CPython cannot compile gives the line of the import alone" {
  file tests/helper.py <<<'return 1'
  importing tests/test_a.py 'from helper import value'

  run -4 --separate-stderr purba

  failed tests/test_a.py "SyntaxError: 'return' outside function (helper.py, line 1)" 1
}

@test "an __init__.py can import its test module, but no name from it" {
  file whole/__init__.py <<<'from . import test_a'
  passing whole/test_a.py
  file name/__init__.py <<<'from .test_a import test_one'
  passing name/test_a.py

  run -4 --separate-stderr purba

  local error="ImportError: cannot import name 'test_one' from 'name.test_a' "
  error+="($(pwd -P)/name/test_a.py)"
  printed "name/test_a.py project error: ${error}" '    at name/__init__.py:1' \
    'name/test_a.py::test_one blocked: name/test_a.py did not load' \
    'whole/test_a.py::test_one passed' \
    '2 cases: 1 passed, 1 blocked; 1 project error' \
    'rerun 1 blocked: purba @.purba/failed.q --random-seed 81' \
    '--random-seed 81 repeats any random values of this run'
}

# `kill` reaches purba, which starts the process that loads the module.
@test "an interrupt while an __init__.py runs leaves each test unreached" {
  file tests/__init__.py <<'PY'
import os
import signal
import time
from pathlib import Path

os.kill(os.getppid(), signal.SIGTERM)
time.sleep(3)
Path("../ended").touch()
PY
  passing tests/test_a.py

  run -143 --separate-stderr purba

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
1 case: 1 unreached
rerun: purba --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == 'purba: interrupt: SIGTERM; a second interrupt exits at once' ]] || false
  [[ ! -e ../ended ]]
}

@test "a folder of pythonpath that does not exist stops the run, and names the nearest folder" {
  settings 'pythonpath = ["scr"]'
  helper src/shop.py
  file tests/test_a.py <<<$'open("../ran", "w").close()\n\n\ndef test_one() -> None:\n    pass'

  run -4 --separate-stderr purba

  printed "${dial} names scr, which is no folder of the root; the nearest is src" \
    '0 cases; 1 project error' || false
  [[ ! -e ../ran ]]
}

@test "the nearest folder is one beside the folder that does not exist" {
  settings 'pythonpath = ["libs", "a/lob", "lob", "far"]'
  mkdir -p lib lids a/lib
  passing tests/test_a.py

  run -4 --separate-stderr purba

  printed "${dial} names libs, which is no folder of the root; the nearest is lib or lids" \
    "${dial} names a/lob, which is no folder of the root; the nearest is a/lib" \
    "${dial} names lob, which is no folder of the root; the nearest is lib" \
    "${dial} names far, which is no folder of the root" \
    '0 cases; 4 project errors'
}

@test "an item of pythonpath that is no folder of the root is a project error" {
  settings "pythonpath = [\"../beside\", \"${BATS_TEST_TMPDIR}\", \"src/../src\", \"shop.py\", 300]"
  mkdir ../beside src
  helper shop.py
  passing tests/test_a.py

  run -4 --separate-stderr purba

  printed "${dial} names ../beside, which is no folder of the root" \
    "${dial} names ${BATS_TEST_TMPDIR}, which is no folder of the root" \
    "${dial} names src/../src, which is no folder of the root" \
    "${dial} names shop.py, which is no folder of the root" \
    "${dial} names 300, which is no folder of the root" \
    '0 cases; 5 project errors'
}

@test "an item of pythonpath that is no string, or is /, has no nearest folder" {
  settings 'pythonpath = [2026, "/"]'
  mkdir 2026 a
  passing tests/test_a.py

  run -4 --separate-stderr purba

  printed "${dial} names 2026, which is no folder of the root" \
    "${dial} names /, which is no folder of the root" \
    '0 cases; 2 project errors'
}

@test "a value of pythonpath that is no list is a project error" {
  settings 'pythonpath = "src"'
  helper src/shop.py
  passing tests/test_a.py

  run -4 --separate-stderr purba

  printed "${dial} is a string; write a list, such as [\"src\"]" '0 cases; 1 project error'
}

@test "purba names the errors of pythonpath beside the other errors of the project's file" {
  settings 'test-files = []' 'pythonpath = ["scr"]' 'pythonpaht = []'
  mkdir src
  passing tests/test_a.py

  run -4 --separate-stderr purba

  local empty='pyproject.toml project error: test-files under [tool.purba] is an empty list, '
  empty+='so no file is a test file; list at least one of '
  empty+='test_*.py, *_test.py, tests.py and test.py'
  local key='pyproject.toml project error: pythonpaht under [tool.purba] is no setting of purba'
  printed "${empty}" "${key}; the nearest is pythonpath" \
    "${dial} names scr, which is no folder of the root; the nearest is src" \
    '0 cases; 3 project errors'
}

@test "each folder of pythonpath goes on sys.path by its plain path" {
  settings 'pythonpath = [".", "./src", "lib/"]'
  mkdir src lib
  file tests/test_a.py <<'PY'
import os
import sys


def test_folders() -> None:
    root = os.path.dirname(os.path.dirname(__file__))
    got = [folder.removeprefix(root) for folder in sys.path[:4]]
    assert got == ["/tests", "", "/src", "/lib"]
PY

  run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_folders passed' '1 case: 1 passed'
}

@test "a warning as an __init__.py runs is a project error of the test module" {
  file tests/__init__.py <<<$'import warnings\n\nwarnings.warn("old", DeprecationWarning)'
  passing tests/test_a.py

  run -4 --separate-stderr purba

  local gave='importing the file gave DeprecationWarning: old (tests/__init__.py:3)'
  printed "tests/test_a.py project error: [unexpected-warning] ${gave}" \
    'tests/test_a.py::test_one blocked: tests/test_a.py did not load' \
    '1 case: 1 blocked; 1 project error' \
    'rerun 1 blocked: purba @.purba/failed.q --random-seed 81' \
    '--random-seed 81 repeats any random values of this run'
}

@test "a warning as the __init__.py of an outer package runs is one too" {
  package tests/unit
  file tests/__init__.py <<<$'import warnings\n\nwarnings.warn("old", DeprecationWarning)'
  passing tests/unit/test_a.py

  run -4 --separate-stderr purba

  local gave='importing the file gave DeprecationWarning: old (tests/__init__.py:3)'
  printed "tests/unit/test_a.py project error: [unexpected-warning] ${gave}" \
    'tests/unit/test_a.py::test_one blocked: tests/unit/test_a.py did not load' \
    '1 case: 1 blocked; 1 project error' \
    'rerun 1 blocked: purba @.purba/failed.q --random-seed 81' \
    '--random-seed 81 repeats any random values of this run'
}

@test "a test module imports nothing from the base folder of another one" {
  helper one/helper.py
  importing one/test_a.py 'from helper import value'
  importing two/test_b.py 'from helper import value'

  run -4 --separate-stderr purba

  local found="ModuleNotFoundError: No module named 'helper'; found helper in one"
  found+=': add "one" to pythonpath under [tool.purba] of pyproject.toml'
  printed 'one/test_a.py::test_one passed' \
    "two/test_b.py project error: ${found}" '    at two/test_b.py:1' \
    'two/test_b.py::test_one blocked: two/test_b.py did not load' \
    '2 cases: 1 passed, 1 blocked; 1 project error' \
    'rerun 1 blocked: purba @.purba/failed.q --random-seed 81' \
    '--random-seed 81 repeats any random values of this run'
}

@test "the package of a test module holds it, and the package above does not" {
  package tests tests/unit
  file tests/unit/test_a.py <<'PY'
import sys


def test_holds() -> None:
    names = ["tests", "tests.unit"]
    got = [hasattr(sys.modules[name], "test_a") for name in names]
    assert got == [False, True]
PY

  run -0 --separate-stderr purba

  printed 'tests/unit/test_a.py::test_holds passed' '1 case: 1 passed'
}

@test "an empty pythonpath adds no folder and gives no error" {
  settings 'pythonpath = []'
  helper tests/helper.py
  importing tests/test_a.py 'from helper import value'

  run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_one passed' '1 case: 1 passed'
}

@test "a folder is near within a third of the whole item" {
  settings 'pythonpath = ["packages/crs"]'
  mkdir -p packages/src
  passing tests/test_a.py

  run -4 --separate-stderr purba

  local wrong="${dial} names packages/crs, which is no folder of the root"
  printed "${wrong}; the nearest is packages/src" '0 cases; 1 project error'
}

@test "a slash after a folder that does not exist hides no near folder" {
  settings 'pythonpath = ["scr/"]'
  mkdir src
  passing tests/test_a.py

  run -4 --separate-stderr purba

  printed "${dial} names scr/, which is no folder of the root; the nearest is src" \
    '0 cases; 1 project error'
}

@test "a folder of pythonpath can be a symbolic link to a folder outside the root" {
  settings 'pythonpath = ["shared"]'
  helper ../outside/shop.py
  ln -s ../outside shared
  importing tests/test_a.py 'from shop import value'

  run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_one passed' '1 case: 1 passed'
}

@test "a file that hides a standard module stops the load, and the line says to rename it" {
  helper tests/calendar.py
  file tests/test_a.py <<'PY'
import http.cookiejar


def test_one() -> None:
    got = http.cookiejar.time2isoz(0)
    assert got == "1970-01-01 00:00:00Z"
PY

  run -4 --separate-stderr purba

  refused tests/test_a.py \
    'tests/calendar.py hides the standard module calendar: rename tests/calendar.py'
}

@test "a package that hides a standard module stops the load, and the line names its folder" {
  package tests/email
  passing tests/test_a.py

  run -4 --separate-stderr purba

  refused tests/test_a.py 'tests/email hides the standard module email: rename tests/email'
}

@test "one line names each file that hides a module, in the order of the module names" {
  helper tests/token.py
  helper tests/ast.py
  helper tests/inspect.py
  passing tests/test_a.py

  run -4 --separate-stderr purba

  local each='tests/ast.py hides the standard module ast: rename tests/ast.py'
  each+='; tests/inspect.py hides the standard module inspect: rename tests/inspect.py'
  each+='; tests/token.py hides the standard module token: rename tests/token.py'
  refused tests/test_a.py "${each}"
}

# No test imports the file. The last module has another base folder.
@test "a file that hides a module stops each test module of its folder, and no other" {
  helper tests/calendar.py
  passing tests/test_a.py
  passing tests/test_b.py
  passing other/test_c.py

  run -4 --separate-stderr purba

  local line='[hides-a-module] tests/calendar.py hides the standard module calendar'
  line+=': rename tests/calendar.py'
  printed 'other/test_c.py::test_one passed' \
    "tests/test_a.py project error: ${line}" \
    'tests/test_a.py::test_one blocked: tests/test_a.py did not load' \
    "tests/test_b.py project error: ${line}" \
    'tests/test_b.py::test_one blocked: tests/test_b.py did not load' \
    '3 cases: 1 passed, 2 blocked; 2 project errors' \
    'rerun 2 blocked: purba @.purba/failed.q --random-seed 81' \
    '--random-seed 81 repeats any random values of this run'
}

@test "a file in a folder of pythonpath that hides a standard module stops each test module" {
  settings 'pythonpath = ["src"]'
  helper src/json.py
  passing tests/test_a.py
  passing other/test_b.py

  run -4 --separate-stderr purba

  local line='[hides-a-module] src/json.py hides the standard module json: rename src/json.py'
  printed "other/test_b.py project error: ${line}" \
    'other/test_b.py::test_one blocked: other/test_b.py did not load' \
    "tests/test_a.py project error: ${line}" \
    'tests/test_a.py::test_one blocked: tests/test_a.py did not load' \
    '2 cases: 2 blocked; 2 project errors' \
    'rerun 2 blocked: purba @.purba/failed.q'
}

@test "a package that hides an installed module stops the load" {
  installed shop/cart.py
  package tests/shop
  importing tests/shop/test_a.py 'from shop.cart import value'

  run -4 --separate-stderr purba

  refused tests/shop/test_a.py 'tests/shop hides the installed module shop'
}

# The installed `google` is a namespace package: it holds no `__init__.py`.
@test "a package that hides an installed folder with no __init__.py stops the load" {
  installed google/protobuf.py
  package tests/google
  passing tests/test_a.py

  run -4 --separate-stderr purba

  refused tests/test_a.py 'tests/google hides the installed module google'
}

@test "a package tests stops the load when an installed package is named tests too" {
  installed tests/__init__.py
  package tests
  passing tests/test_a.py

  run -4 --separate-stderr purba

  refused tests/test_a.py 'tests hides the installed module tests'
}

# The root holds `__init__.py`, so the base folder is the folder above the root.
@test "a file above the root that hides a module is named by its whole path" {
  package .
  helper ../json.py
  passing test_a.py

  run -4 --separate-stderr purba

  local above
  above=$(cd .. && pwd -P)
  refused test_a.py "${above}/json.py hides the standard module json: rename ${above}/json.py"
}

@test "a refused module runs no code, so it starts no thread" {
  helper tests/calendar.py
  file tests/test_a.py <<'PY'
import threading
from pathlib import Path

Path("../ran.txt").write_text("ran")
threading.Thread(target=threading.Event().wait, args=(0.3,)).start()


def test_one() -> None:
    got = 1
    assert got == 1
PY

  run -4 --separate-stderr purba

  refused tests/test_a.py \
    'tests/calendar.py hides the standard module calendar: rename tests/calendar.py'
  [[ ! -e ../ran.txt ]]
}

# Python finds `sys`, `time` and `os` before it looks in a folder.
@test "a file named as a built-in or a frozen module hides nothing" {
  helper tests/sys.py
  helper tests/time.py
  helper tests/os.py
  passing tests/test_a.py

  run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_one passed' '1 case: 1 passed'
}

@test "a folder with no __init__.py, a file in a package and one that is no module hide nothing" {
  helper tests/email/data.py
  package tests/unit
  helper tests/unit/calendar.py
  file tests/json.txt <<<'{}'
  passing tests/test_a.py

  run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_one passed' '1 case: 1 passed'
}

@test "a module that Python finds through a link to the same file is not hidden" {
  settings 'pythonpath = ["src"]'
  helper code/shop.py
  ln -s code src
  ln -s project/code ../site
  export PYTHONPATH="${BATS_TEST_TMPDIR}/site"
  importing tests/test_a.py 'from shop import value'

  run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_one passed' '1 case: 1 passed'
}

# Some builds of Python ship a package `test`, so purba spares the name on each build.
@test "test.py and a package test hide nothing, also when Python's path holds a package test" {
  settings 'test-files = ["test.py", "test_*.py"]'
  installed test/__init__.py
  passing one/test.py
  package test
  passing test/test_a.py

  run -0 --separate-stderr purba

  printed 'one/test.py::test_one passed' 'test/test_a.py::test_one passed' '2 cases: 2 passed'
}

# An import of `__main__` gives the running program, and no file of that name.
@test "a __main__.py hides nothing, also when Python's path holds one" {
  installed __main__.py
  helper tests/__main__.py
  passing tests/test_a.py

  run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_one passed' '1 case: 1 passed'
}

@test "a missing module that sits in a folder of the root names the folder to add" {
  package src/shop
  helper src/shop/__init__.py
  importing tests/test_a.py 'from shop import value'

  run -4 --separate-stderr purba

  lacks tests/test_a.py shop src
}

@test "a missing module that sits in the root names the root as a dot" {
  helper shop.py
  importing tests/test_a.py 'from shop import value'

  run -4 --separate-stderr purba

  lacks tests/test_a.py shop .
}

@test "a missing module three folders down names the whole path from the root" {
  helper packages/shop/src/shop/__init__.py
  importing tests/test_a.py 'from shop import value'

  run -4 --separate-stderr purba

  lacks tests/test_a.py shop packages/shop/src
}

# `build/lib` comes first by name, and `src` is nearer to the root.
@test "the folder nearest to the root wins, and then the first by name" {
  helper build/lib/shop.py
  helper src/shop.py
  helper zoo/shop.py
  importing tests/test_a.py 'from shop import value'

  run -4 --separate-stderr purba

  lacks tests/test_a.py shop src
}

@test "a module that a helper or an __init__.py does not find names the folder too" {
  helper src/shop.py
  file one/helper.py <<<'from shop import value'
  importing one/test_a.py 'from helper import value'
  file two/__init__.py <<<'from shop import value'
  passing two/test_b.py

  run -4 --separate-stderr purba

  local found="ModuleNotFoundError: No module named 'shop'; found shop in src"
  found+=': add "src" to pythonpath under [tool.purba] of pyproject.toml'
  printed "one/test_a.py project error: ${found}" \
    '    at one/test_a.py:1' '    raised in <module>() at one/helper.py:1' \
    'one/test_a.py::test_one blocked: one/test_a.py did not load' \
    "two/test_b.py project error: ${found}" '    at two/__init__.py:1' \
    'two/test_b.py::test_one blocked: two/test_b.py did not load' \
    '2 cases: 2 blocked; 2 project errors' \
    'rerun 2 blocked: purba @.purba/failed.q --random-seed 81' \
    '--random-seed 81 repeats any random values of this run'
}

@test "a note of the error stays under the line that names the folder" {
  helper src/shop.py
  file tests/test_a.py <<'PY'
try:
    import shop
except ImportError as error:
    error.add_note("a note")
    raise


def test_one() -> None:
    got = 1
    assert got == 1
PY

  run -4 --separate-stderr purba

  local found="ModuleNotFoundError: No module named 'shop'; found shop in src"
  found+=': add "src" to pythonpath under [tool.purba] of pyproject.toml'
  printed "tests/test_a.py project error: ${found}" '    a note' '    at tests/test_a.py:2' \
    'tests/test_a.py::test_one blocked: tests/test_a.py did not load' \
    '1 case: 1 blocked; 1 project error' \
    'rerun 1 blocked: purba @.purba/failed.q --random-seed 81' \
    '--random-seed 81 repeats any random values of this run'
}

@test "a missing module that sits nowhere in the root gets Python's words alone" {
  importing tests/test_a.py 'from shop import value'

  run -4 --separate-stderr purba

  failed tests/test_a.py "ModuleNotFoundError: No module named 'shop'" 1
}

# `yaml.py` of the package `shop` is `shop.yaml`, so the search does not enter a package.
@test "a missing module that sits inside a package gets Python's words alone" {
  package src/shop
  helper src/shop/yaml.py
  importing tests/test_a.py 'from yaml import value'

  run -4 --separate-stderr purba

  failed tests/test_a.py "ModuleNotFoundError: No module named 'yaml'" 1
}

@test "purba looks for no module in a virtual environment, node_modules or a dotted folder" {
  helper env/lib/shop.py
  file env/pyvenv.cfg </dev/null
  helper node_modules/shop.py
  helper .tox/shop.py
  importing tests/test_a.py 'from shop import value'

  run -4 --separate-stderr purba

  failed tests/test_a.py "ModuleNotFoundError: No module named 'shop'" 1
}

@test "a missing module that is a folder with no __init__.py gets Python's words alone" {
  helper src/shop/cart.py
  importing tests/test_a.py 'from shop.cart import value'

  run -4 --separate-stderr purba

  failed tests/test_a.py "ModuleNotFoundError: No module named 'shop'" 1
}

@test "a module that a package lacks gets Python's words alone" {
  settings 'pythonpath = ["src"]'
  package src/shop
  importing tests/test_a.py 'from shop.cart import value'

  run -4 --separate-stderr purba

  failed tests/test_a.py "ModuleNotFoundError: No module named 'shop.cart'" 1
}

@test "a ModuleNotFoundError that the module raises with no name gets its own words alone" {
  file tests/test_a.py <<'PY'
raise ModuleNotFoundError("own words")


def test_one() -> None:
    got = 1
    assert got == 1
PY

  run -4 --separate-stderr purba

  failed tests/test_a.py 'ModuleNotFoundError: own words' 1
}

# Python raises a subclass of `ModuleNotFoundError`, and looked for no module.
@test "a distribution with no metadata gets Python's words alone" {
  package src/shop
  file tests/test_a.py <<'PY'
from importlib.metadata import version

VERSION = version("shop")


def test_one() -> None:
    got = 1
    assert got == 1
PY

  run -4 --separate-stderr purba

  failed tests/test_a.py 'PackageNotFoundError: No package metadata was found for shop' 3
}

@test "a module that catches the error of a missing module loads" {
  helper src/shop.py
  file tests/test_a.py <<'PY'
try:
    import shop
except ImportError:
    shop = None


def test_one() -> None:
    got = 1
    assert got == 1
PY

  run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_one passed' '1 case: 1 passed'
}

@test "a missing module in the body of a test gets Python's line alone" {
  helper src/shop.py
  file tests/test_a.py <<'PY'
def test_one() -> None:
    from shop import value

    got = value()
    assert got == 1
PY

  run -4 --separate-stderr purba

  printed "tests/test_a.py::test_one raised: ModuleNotFoundError: No module named 'shop'" \
    '1 case: 1 raised' \
    'rerun 1 raised: purba @.purba/failed.q --random-seed 81' \
    '--random-seed 81 repeats any random values of this run'
}

# The root is the package, so no path from the root names it.
@test "a root that is a package and hides an installed module is named by its whole path" {
  installed project/__init__.py
  package .
  passing test_a.py

  run -4 --separate-stderr purba

  local root
  root=$(pwd -P)
  refused test_a.py "${root} hides the installed module project"
}

# An import skips a finder with no `find_spec`, and gives that of any other finder three values.
@test "a finder on sys.meta_path that an import can use stops no load" {
  file ../site/sitecustomize.py <<'PY'
import sys


class Old:
    pass


class Three:
    def find_spec(self, name, path, target):
        return None


sys.meta_path += [Old(), Three()]
PY
  passing tests/test_a.py

  PYTHONPATH="${BATS_TEST_TMPDIR}/site" run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_one passed' '1 case: 1 passed'
}

# An install can link each package into the folder of its namespace package.
@test "a package that hides an installed folder of links stops the load" {
  package ../code
  mkdir -p ../site/google
  ln -s ../../code ../site/google/protobuf
  package tests/google
  passing tests/test_a.py

  PYTHONPATH="${BATS_TEST_TMPDIR}/site" run -4 --separate-stderr purba

  refused tests/test_a.py 'tests/google hides the installed module google'
}

# The two links make loops, and purba ends.
@test "a file hides nothing when the installed folder of its name holds no module" {
  file ../site/data/rows.csv <<<'1,2'
  ln -s . ../site/data/one
  ln -s . ../site/data/two
  helper tests/data.py
  importing tests/test_a.py 'from data import value'

  PYTHONPATH="${BATS_TEST_TMPDIR}/site" run -0 --separate-stderr purba

  printed 'tests/test_a.py::test_one passed' '1 case: 1 passed'
}

# The `shop` in `tests` holds no `__init__.py`, so Python finds a bare folder there. The
# package `shop` in `src` holds no `absent`.
@test "a missing submodule names the folder to add, when its package is a bare folder to Python" {
  package src/shop src/shop/sub
  helper src/shop/sub/cart.py
  passing tests/shop/sub/test_cart.py
  importing tests/test_a.py 'from shop.sub.cart import value'
  importing tests/test_b.py 'from shop.absent import value'

  run -4 --separate-stderr purba 'tests/test_a.py | tests/test_b.py'

  local found="ModuleNotFoundError: No module named 'shop.sub.cart'; found shop.sub.cart in src"
  found+=': add "src" to pythonpath under [tool.purba] of pyproject.toml'
  printed "tests/test_a.py project error: ${found}" '    at tests/test_a.py:1' \
    'tests/test_a.py::test_one blocked: tests/test_a.py did not load' \
    "tests/test_b.py project error: ModuleNotFoundError: No module named 'shop.absent'" \
    '    at tests/test_b.py:1' \
    'tests/test_b.py::test_one blocked: tests/test_b.py did not load' \
    '2 cases: 2 blocked; 2 project errors' \
    'rerun 2 blocked: purba @.purba/failed.q --random-seed 81' \
    '--random-seed 81 repeats any random values of this run'
}

# purba loads `random` before it loads a test module.
@test "a file that hides a standard module that purba uses stops the load" {
  helper tests/random.py
  passing tests/test_a.py

  run -4 --separate-stderr purba

  refused tests/test_a.py \
    'tests/random.py hides the standard module random: rename tests/random.py'
}

@test "a package in the last folder of pythonpath that hides an installed copy stops the load" {
  settings 'pythonpath = ["lib", "src"]'
  mkdir lib
  helper src/shop/__init__.py
  installed shop/__init__.py
  importing tests/test_a.py 'from shop import value'

  run -4 --separate-stderr purba

  refused tests/test_a.py 'src/shop hides the installed module shop'
}

# An editable install can put a finder on `sys.meta_path`, and no folder on `sys.path`.
@test "a file that hides a module of an editable install stops the load" {
  helper ../code/shop.py
  file ../site/sitecustomize.py <<PY
import sys
from importlib.util import spec_from_file_location


class Editable:
    def find_spec(self, name, path=None, target=None):
        if name == "shop":
            return spec_from_file_location(name, "${BATS_TEST_TMPDIR}/code/shop.py")


sys.meta_path.append(Editable())
PY
  helper tests/shop.py
  passing tests/test_a.py

  PYTHONPATH="${BATS_TEST_TMPDIR}/site" run -4 --separate-stderr purba

  refused tests/test_a.py 'tests/shop.py hides the installed module shop'
}

@test "purba started in a folder of the root names each path from the root" {
  helper src/shop.py
  helper one/json.py
  passing one/test_a.py
  importing two/test_b.py 'from shop import value'
  cd one

  run -4 --separate-stderr purba

  local found="ModuleNotFoundError: No module named 'shop'; found shop in src"
  found+=': add "src" to pythonpath under [tool.purba] of pyproject.toml'
  local hides='[hides-a-module] one/json.py hides the standard module json: rename one/json.py'
  printed "one/test_a.py project error: ${hides}" \
    'one/test_a.py::test_one blocked: one/test_a.py did not load' \
    "two/test_b.py project error: ${found}" '    at two/test_b.py:1' \
    'two/test_b.py::test_one blocked: two/test_b.py did not load' \
    '2 cases: 2 blocked; 2 project errors' \
    'rerun 2 blocked: purba @.purba/failed.q --random-seed 81' \
    '--random-seed 81 repeats any random values of this run'
}

@test "a file beside its stub, in a base folder that pythonpath lists too, is named once" {
  settings 'pythonpath = ["tests"]'
  helper tests/json.py
  file tests/json.pyi </dev/null
  passing tests/test_a.py

  run -4 --separate-stderr purba

  refused tests/test_a.py 'tests/json.py hides the standard module json: rename tests/json.py'
}

@test "the search for a missing module follows no link, so it ends also when links make a loop" {
  ln -s . one
  ln -s . two
  importing tests/test_a.py 'from shop import value'

  run -4 --separate-stderr purba

  failed tests/test_a.py "ModuleNotFoundError: No module named 'shop'" 1
}

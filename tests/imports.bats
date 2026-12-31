#   the decision:
# docs/decisions/purba-puts-a-test-modules-base-folder-first-on-sys-path.md
#   the decision:
# docs/decisions/purba-puts-the-folders-of-pythonpath-after-the-base-folder.md
#   the decision:  docs/decisions/a-test-names-a-module-beside-it-only-by-its-import-line.md
#   the decision:
# docs/decisions/a-folder-of-pythonpath-that-does-not-exist-is-a-project-error.md
#
# What a test module can import: the modules of its base folder, of its package
# and of the folders of `pythonpath` under `[tool.purba]`. Each test builds its
# project in its own folder.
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

# The child imports the test module by its name. `PYTHONPATH` holds another module
# of that name, which writes something else. The test stops the process that
# `multiprocessing` starts beside the child, since a test leaves none alive.
@test "a spawn child runs the test module, and not another file of that name" {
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

  PYTHONPATH="${PWD}/other" run -0 --separate-stderr purba tests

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
    'tests/test_a.py::test_one blocked: tests/test_a.py did not load' \
    'tests/test_b.py project error: RuntimeError: no database' \
    'tests/test_b.py::test_one blocked: tests/test_b.py did not load' \
    '2 cases: 2 blocked; 2 project errors' \
    'rerun 2 blocked: purba @.purba/failed.q --random-seed 81' \
    '--random-seed 81 repeats any random values of this run'
}

@test "an __init__.py can import its test module, but no name from it" {
  file whole/__init__.py <<<'from . import test_a'
  passing whole/test_a.py
  file name/__init__.py <<<'from .test_a import test_one'
  passing name/test_a.py

  run -4 --separate-stderr purba

  local error="ImportError: cannot import name 'test_one' from 'name.test_a' "
  error+="($(pwd -P)/name/test_a.py)"
  printed "name/test_a.py project error: ${error}" \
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

  printed 'one/test_a.py::test_one passed' \
    "two/test_b.py project error: ModuleNotFoundError: No module named 'helper'" \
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

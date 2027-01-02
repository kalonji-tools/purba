#   the decision:  docs/decisions/a-holder-loads-the-libraries-at-the-top-of-a-module.md
#
# Each library that a test counts adds its name to the file `../loads` as it loads. Two modules
# that share a library load it once. A library that a holder refuses loads once more than it
# does with no holder.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

# Each test starts in its project, whose settings are empty. purba charges a case with a file
# that the case writes in the project, so the file `../loads` sits beside it.
setup() {
  cd "${BATS_TEST_TMPDIR:?set by bats}" || return
  # macOS keeps this folder behind a link, and purba prints the path that the link leads to.
  PYTHONPATH=$(pwd -P)/site
  export PYTHONPATH LOADS="${BATS_TEST_TMPDIR}/loads"
  # A library that an interrupt or a kill ends can leave its temporary folder.
  export TMPDIR="${BATS_TEST_TMPDIR}/tmp"
  mkdir "${PYTHONPATH}" "${TMPDIR}" "${BATS_TEST_TMPDIR}/project"
  cd "${BATS_TEST_TMPDIR}/project" || return
  printf '[tool.purba]\n' >pyproject.toml
}

# Writes the module <file>, which logs its load and then runs each <line>.
#
#   logs <file> [<line>...]
logs() {
  local file=$1
  shift
  mkdir -p "$(dirname "${file}")"
  printf '%s\n' 'import os' 'with open(os.environ["LOADS"], "a") as loads:' \
    '    loads.write(f"{__name__}\n")' "$@" >"${file}"
}

# Writes the test module <file>, which starts with each <line>. Its one test expects <value>
# of <code>.
#
#   expects <file> <code> <value> [<line>...]
expects() {
  local file=$1 code=$2 value=$3
  shift 3
  mkdir -p "$(dirname "${file}")"
  printf '%s\n' "$@" '' '' 'def test_one() -> None:' "    got = ${code}" \
    "    assert got == ${value}" >"${file}"
}

# As `expects`, for the two modules `test_<name>_1.py` and `test_<name>_2.py`.
#
#   twice <name> <code> <value> [<line>...]
twice() {
  local name=$1
  shift
  expects "test_${name}_1.py" "$@"
  expects "test_${name}_2.py" "$@"
}

# Whether the log holds each `<library> <count>` of `$@`, in the order of the names, and no
# other load.
loaded() {
  local counts
  counts=$(awk '{ loads[$0]++ } END { for (name in loads) print name, loads[name] }' "${LOADS}") ||
    return 1
  counts=$(LC_ALL=C sort <<<"${counts}") || return 1
  diff -u <(printf '%s\n' "$@") <(printf '%s\n' "${counts}")
}

# Whether purba printed each line of stdin, and nothing on stderr. It leaves out the two lines
# that say how to run again, the folder of the libraries, each pid, and the words of a
# SyntaxWarning, which differ from one Python to the next.
printed() {
  local out
  out=$(sed -E -e '/^(rerun|--random-seed) /d' -e "s#${PYTHONPATH}/##" \
    -e 's/\(pid [0-9]+:/(pid N:/' -e 's/(SyntaxWarning:).*/\1/' <<<"${output}") || return 1
  diff -u - <(printf '%s\n' "${out}") || return 1
  [[ -z "${stderr}" ]]
}

# Whether the run passed the one test of each module of `$@`, and printed nothing else.
passed() {
  printf '%s\n' "${@/%/::test_one passed}" "$# cases: $# passed" | printed
}

@test "modules that start with the same libraries share one load of them" {
  logs ../site/first.py
  logs ../site/second.py
  twice both '(first.__name__, second.__name__)' "('first', 'second')" \
    '"""A docstring."""' 'from __future__ import annotations' 'import json' 'import first' \
    'from second import __name__ as name' 'import second'
  expects test_one.py first.__name__ "'first'" 'import first'

  run -0 --separate-stderr purba

  passed test_both_1.py test_both_2.py test_one.py || false
  loaded 'first 1' 'second 1'
}

@test "a library loads after the ones above it, so modules share only the start of their lists" {
  printf 'ORDER = []\n' >../site/order.py
  logs ../site/first.py 'import order' 'order.ORDER.append("first")'
  logs ../site/second.py 'import order' 'order.ORDER.append("second")'
  twice down order.ORDER "['first', 'second']" 'import first' 'import second' 'import order'
  twice up order.ORDER "['second', 'first']" 'import second' 'import first' 'import order'

  run -0 --separate-stderr purba

  passed test_down_1.py test_down_2.py test_up_1.py test_up_2.py || false
  loaded 'first 2' 'second 2'
}

@test "a module that runs alone gets a holder too" {
  logs ../site/first.py 'PID = os.getpid()'
  expects test_alone.py 'first.PID == HERE' False 'import first' 'import os' 'HERE = os.getpid()'

  run -0 --separate-stderr purba

  printed <<<$'test_alone.py::test_one passed\n1 case: 1 passed' || false
  loaded 'first 1'
}

@test "an import below another statement is not shared" {
  logs ../site/first.py
  logs ../site/late.py 'MODE = os.environ.get("MODE")'
  twice late late.MODE "'fast'" 'import os' 'import first' 'os.environ["MODE"] = "fast"' \
    'import late'

  run -0 --separate-stderr purba

  passed test_late_1.py test_late_2.py || false
  loaded 'first 1' 'late 2'
}

@test "what a module changes in a library reaches no other module" {
  logs ../site/first.py 'SEEN = []'
  expects test_1.py first.SEEN "['mine']" 'import first' 'first.SEEN.append("mine")'
  expects test_2.py first.SEEN '[]' 'import first'

  run -0 --separate-stderr purba

  passed test_1.py test_2.py || false
  loaded 'first 1'
}

@test "the modules of a package share its load, which comes before the one of each library" {
  logs ../site/first.py 'MODE = os.environ.get("MODE")' 'import order' 'order.ORDER.append("first")'
  printf 'ORDER = []\n' >../site/order.py
  logs tests/__init__.py 'import order' 'order.ORDER.append("tests")'
  expects tests/test_1.py order.ORDER "['tests', 'first']" 'import first' 'import order'
  expects tests/test_2.py order.ORDER "['tests', 'first']" 'import first' 'import order'

  run -0 --separate-stderr purba

  passed tests/test_1.py tests/test_2.py || false
  loaded 'first 1' 'tests 1'
}

@test "the tests inside a package share the load of that package" {
  logs proj/__init__.py
  logs proj/core.py 'ONE = 1'
  logs proj/tests/__init__.py
  expects proj/tests/test_1.py proj.core.ONE 1 'import proj.core'
  expects proj/tests/test_2.py ONE 1 'from proj.core import ONE'

  run -0 --separate-stderr purba

  passed proj/tests/test_1.py proj/tests/test_2.py || false
  loaded 'proj 1' 'proj.core 1' 'proj.tests 1'
}

@test "the modules of a folder share the helper beside them, and no helper of another folder" {
  local folder
  for folder in east west; do
    logs "${folder}/tools.py" "WHO = '${folder}'"
    expects "${folder}/test_1.py" tools.WHO "'${folder}'" 'import tools'
    expects "${folder}/test_2.py" tools.WHO "'${folder}'" 'import tools'
  done

  run -0 --separate-stderr purba

  passed east/test_1.py east/test_2.py west/test_1.py west/test_2.py || false
  loaded 'tools 2'
}

@test "a library that looks for a module finds the one beside the test" {
  logs ../site/looks.py 'try:' '    from tools import WHO' 'except ImportError:' '    WHO = "none"'
  mkdir east
  printf 'WHO = "east"\n' >east/tools.py
  expects east/test_1.py looks.WHO "'east'" 'import looks'
  expects east/test_2.py looks.WHO "'east'" 'import looks'
  expects west/test_1.py looks.WHO "'none'" 'import looks'

  run -0 --separate-stderr purba

  passed east/test_1.py east/test_2.py west/test_1.py || false
  loaded 'looks 2'
}

@test "modules share a library of a folder of pythonpath, which hides the installed one" {
  printf '%s\n' '[tool.purba]' 'pythonpath = ["src"]' >pyproject.toml
  logs src/proj.py 'WHO = "src"'
  expects tests/test_1.py proj.WHO "'src'" 'import proj'
  expects tests/test_2.py proj.WHO "'src'" 'import proj'

  run -0 --separate-stderr purba

  passed tests/test_1.py tests/test_2.py || false
  loaded 'proj 1'
}

@test "a package that imports a test module of the run loads for each module" {
  logs ../site/first.py
  logs tests/__init__.py 'from tests import test_1'
  expects tests/test_1.py first.__name__ "'first'" 'import first'
  expects tests/test_2.py first.__name__ "'first'" 'import first'

  run -0 --separate-stderr purba

  passed tests/test_1.py tests/test_2.py || false
  loaded 'first 3' 'tests 3'
}

@test "a holder refuses a library whose import raises, or ends the process" {
  logs ../site/first.py
  logs ../site/raises.py 'raise ValueError("no")'
  logs ../site/exits.py 'os._exit(3)'
  twice exits exits.__name__ "'exits'" 'import first' 'import exits'
  twice raises raises.__name__ "'raises'" 'import first' 'import raises'

  run -4 --separate-stderr purba

  printed <<'LINES' || false
test_exits_1.py project error: its process exited 3 before its load ended
test_exits_1.py::test_one blocked: test_exits_1.py did not load
test_exits_2.py project error: its process exited 3 before its load ended
test_exits_2.py::test_one blocked: test_exits_2.py did not load
test_raises_1.py project error: ValueError: no
    at test_raises_1.py:2
    raised in <module>() at raises.py:4
test_raises_1.py::test_one blocked: test_raises_1.py did not load
test_raises_2.py project error: ValueError: no
    at test_raises_2.py:2
    raised in <module>() at raises.py:4
test_raises_2.py::test_one blocked: test_raises_2.py did not load
4 cases: 4 blocked; 4 project errors
LINES
  loaded 'exits 3' 'first 1' 'raises 3'
}

@test "a holder refuses a library that speaks as it loads" {
  logs ../site/first.py
  logs ../site/prints.py 'print("hello")'
  logs ../site/warns.py 'import warnings' 'warnings.warn("old", DeprecationWarning)'
  twice prints prints.__name__ "'prints'" 'import first' 'import prints'
  twice warns warns.__name__ "'warns'" 'import first' 'import warns'

  run -4 --separate-stderr purba

  local warned='[unexpected-warning] importing the file gave DeprecationWarning: old (warns.py:5)'
  printed <<LINES || false
test_prints_1.py::test_one passed
test_prints_2.py::test_one passed
test_warns_1.py project error: ${warned}
test_warns_1.py::test_one blocked: test_warns_1.py did not load
test_warns_2.py project error: ${warned}
test_warns_2.py::test_one blocked: test_warns_2.py did not load
4 cases: 2 passed, 2 blocked; 2 project errors
LINES
  loaded 'first 1' 'prints 3' 'warns 3'
}

# purba loads each of these modules once more in the process of its test. Without that load, no
# test of the module could see the thread, the descriptor or the mapping.
@test "a holder refuses a library that leaves what a fork does not carry" {
  printf '%s\n' one two >../lines
  logs ../site/first.py
  logs ../site/file.py 'FILE = open(os.environ["LOADS"].replace("loads", "lines"))'
  logs ../site/mapping.py 'import mmap' 'MAP = mmap.mmap(-1, 1)' \
    'FOUND = MAP[0]' 'MAP[0] = 1'
  logs ../site/thread.py 'import threading' \
    'THREAD = threading.Thread(target=threading.Event().wait, daemon=True)' 'THREAD.start()'
  twice file 'file.FILE.readline()' "'one\\n'" 'import first' 'import file'
  twice mapping mapping.FOUND 0 'import first' 'import mapping'
  twice thread 'thread.THREAD.is_alive()' True 'import first' 'import thread'

  run -0 --separate-stderr purba

  passed test_file_1.py test_file_2.py test_mapping_1.py test_mapping_2.py test_thread_1.py \
    test_thread_2.py || false
  loaded 'file 5' 'first 1' 'mapping 5' 'thread 5'
}

@test "a holder refuses a library that changes the process for the module" {
  logs ../site/first.py
  logs ../site/environment.py 'FOUND = os.environ.get("MODE")' 'os.environ["MODE"] = "fast"'
  logs ../site/folder.py 'FOUND = os.getcwd()' 'os.chdir("/")'
  logs ../site/hook.py 'import sys' 'FOUND = sys.excepthook is sys.__excepthook__' \
    'sys.excepthook = lambda *_: None'
  logs ../site/path.py 'import sys' 'FOUND = "/nowhere" in sys.path' 'sys.path.append("/nowhere")'
  logs ../site/signals.py 'import signal' \
    'FOUND = signal.getsignal(signal.SIGUSR2) is signal.SIG_DFL' \
    'signal.signal(signal.SIGUSR2, lambda *_: None)'
  logs ../site/stream.py 'import io, sys' 'FOUND = type(sys.stdin) is io.StringIO' \
    'sys.stdin = io.StringIO()'
  logs ../site/threads.py 'import threading' \
    'FOUND = threading.excepthook is threading.__excepthook__' \
    'threading.excepthook = lambda *_: None'
  logs ../site/traced.py 'import sys' 'FOUND = sys.getprofile()' 'sys.setprofile(lambda *_: None)'
  logs ../site/unraised.py 'import sys' 'sys.unraisablehook = lambda *_: None'
  twice environment environment.FOUND None 'import first' 'import environment'
  twice folder 'folder.FOUND == "/"' False 'import first' 'import folder'
  twice hook hook.FOUND True 'import first' 'import hook'
  twice path path.FOUND False 'import first' 'import path'
  twice signals signals.FOUND True 'import first' 'import signals'
  twice stream stream.FOUND False 'import first' 'import stream'
  twice threads threads.FOUND True 'import first' 'import threads'
  twice traced traced.FOUND None 'import first' 'import traced'
  twice unraised unraised.__name__ "'unraised'" 'import first' 'import unraised'

  run -4 --separate-stderr purba

  local start='[hook-replaced] the module replaced'
  local end="as it loaded, and a test keeps purba's hooks"
  printed <<LINES || false
test_environment_1.py::test_one passed
test_environment_2.py::test_one passed
test_folder_1.py::test_one passed
test_folder_2.py::test_one passed
test_hook_1.py::test_one passed
test_hook_2.py::test_one passed
test_path_1.py::test_one passed
test_path_2.py::test_one passed
test_signals_1.py::test_one passed
test_signals_2.py::test_one passed
test_stream_1.py::test_one passed
test_stream_2.py::test_one passed
test_threads_1.py project error: ${start} threading.excepthook ${end}
test_threads_1.py::test_one blocked: test_threads_1.py did not load
test_threads_2.py project error: ${start} threading.excepthook ${end}
test_threads_2.py::test_one blocked: test_threads_2.py did not load
test_traced_1.py::test_one passed
test_traced_2.py::test_one passed
test_unraised_1.py project error: ${start} sys.unraisablehook ${end}
test_unraised_1.py::test_one blocked: test_unraised_1.py did not load
test_unraised_2.py project error: ${start} sys.unraisablehook ${end}
test_unraised_2.py::test_one blocked: test_unraised_2.py did not load
18 cases: 14 passed, 4 blocked; 4 project errors
LINES
  loaded 'environment 3' 'first 1' 'folder 3' 'hook 3' 'path 3' 'signals 3' 'stream 3' \
    'threads 3' 'traced 3' 'unraised 3'
}

@test "a holder refuses each other hook, stream and trace that a library replaces" {
  local name
  logs ../site/breaks.py 'import sys' 'sys.breakpointhook = lambda *_: None'
  logs ../site/display.py 'import sys' 'sys.displayhook = lambda *_: None'
  logs ../site/err.py 'import io, sys' 'sys.stderr = io.StringIO()'
  logs ../site/out.py 'import io, sys' 'sys.stdout = io.StringIO()'
  logs ../site/tool.py 'import sys' 'sys.monitoring.use_tool_id(3, "own")'
  logs ../site/traces.py 'import sys' 'sys.settrace(lambda *_: None)'
  for name in breaks display err out tool traces; do
    twice "${name}" "${name}.__name__" "'${name}'" "import ${name}"
  done

  run -0 --separate-stderr purba

  loaded 'breaks 3' 'display 3' 'err 3' 'out 3' 'tool 3' 'traces 3'
}

@test "a holder refuses a library that registers a function for the end of the process" {
  logs ../site/first.py
  logs ../site/registers.py 'import atexit, shutil, tempfile' 'FOLDER = tempfile.mkdtemp()' \
    'atexit.register(shutil.rmtree, FOLDER)'
  logs ../site/finalizes.py 'import shutil, tempfile, weakref' 'FOLDER = tempfile.mkdtemp()' \
    'weakref.finalize(os, shutil.rmtree, FOLDER)'
  twice finalizes 'os.path.isdir(finalizes.FOLDER)' True 'import first' 'import finalizes' \
    'import os'
  twice registers 'os.path.isdir(registers.FOLDER)' True 'import first' 'import registers' \
    'import os'

  run -0 --separate-stderr purba

  passed test_finalizes_1.py test_finalizes_2.py test_registers_1.py test_registers_2.py || false
  loaded 'finalizes 3' 'first 1' 'registers 3' || false
  # Each process that made a folder removed it, also the holder that refused the library.
  rmdir "${TMPDIR}"
}

# The standard library makes the finalizer. Python warns as it removes each folder.
@test "a holder refuses a library that makes a TemporaryDirectory" {
  logs ../site/makes.py 'import tempfile' 'FOLDER = tempfile.TemporaryDirectory()'
  twice makes 'os.path.isdir(makes.FOLDER.name)' True 'import makes' 'import os'

  run -0 --separate-stderr purba

  [[ "${output}" == *$'\n2 cases: 2 passed' ]] || false
  loaded 'makes 3'
}

# `logging` closes each handler at the end of the process.
@test "each module runs the exit functions that the standard library registered for a library" {
  logs ../site/handles.py 'import logging' 'class Closes(logging.Handler):' \
    '    def close(self):' '        with open(os.environ["LOADS"], "a") as loads:' \
    '            loads.write("closed\n")' 'HANDLER = Closes()'
  twice handles handles.HANDLER.level 0 'import handles'

  run -0 --separate-stderr purba

  passed test_handles_1.py test_handles_2.py || false
  loaded 'closed 2' 'handles 1'
}

@test "a holder refuses a library that registers a fork hook for the process that forks" {
  logs ../site/first.py
  logs ../site/before.py 'os.register_at_fork(before=lambda: None)'
  logs ../site/parent.py 'def reap():' '    try:' '        os.waitpid(-1, os.WNOHANG)' \
    '    except ChildProcessError:' '        pass' 'os.register_at_fork(after_in_parent=reap)'
  twice before before.__name__ "'before'" 'import first' 'import before'
  twice parent parent.__name__ "'parent'" 'import first' 'import parent'

  run -0 --separate-stderr purba

  passed test_before_1.py test_before_2.py test_parent_1.py test_parent_2.py || false
  loaded 'before 3' 'first 1' 'parent 3'
}

@test "a holder keeps a library whose change reaches the module through the fork" {
  logs ../site/child.py 'os.register_at_fork(after_in_child=lambda: None)'
  logs ../site/draws.py 'import random' 'DRAWN = random.random()'
  logs ../site/filters.py 'import warnings' 'warnings.filterwarnings("ignore", message="no")'
  logs ../site/finder.py 'import sys' 'class Finder:' \
    '    def find_spec(self, name, path, target=None):' '        return None' \
    'sys.meta_path.append(Finder())'
  logs ../site/standard.py 'import ctypes, logging, multiprocessing.util' \
    'KEPT = ctypes.CFUNCTYPE(None)(lambda: None)'
  twice child child.__name__ "'child'" 'import child'
  twice draws draws.__name__ "'draws'" 'import draws'
  twice filters filters.__name__ "'filters'" 'import filters'
  twice finder 'type(sys.meta_path[-1]).__name__' "'Finder'" 'import finder' 'import sys'
  twice standard standard.__name__ "'standard'" 'import standard'

  run -0 --separate-stderr purba

  passed test_child_1.py test_child_2.py test_draws_1.py test_draws_2.py test_filters_1.py \
    test_filters_2.py test_finder_1.py test_finder_2.py test_standard_1.py test_standard_2.py ||
    false
  loaded 'child 1' 'draws 1' 'filters 1' 'finder 1' 'standard 1'
}

@test "a filter that a library adds hides no warning of the library below it" {
  logs ../site/filters.py 'import warnings' 'warnings.filterwarnings("ignore", message="no")'
  logs ../site/warns.py 'import warnings' 'warnings.warn("no")'
  twice below warns.__name__ "'warns'" 'import filters' 'import warns'

  run -4 --separate-stderr purba

  [[ "${output}" == *$'\n2 cases: 2 blocked; 2 project errors\n'* ]] || false
  loaded 'filters 2' 'warns 3'
}

@test "a test finds the objects of a shared library through gc" {
  logs ../site/tracked.py 'class Thing:' '    pass' 'THING = Thing()'
  twice finds 'sum(type(one) is tracked.Thing for one in gc.get_objects())' 1 'import tracked' \
    'import gc'

  run -0 --separate-stderr purba

  passed test_finds_1.py test_finds_2.py || false
  loaded 'tracked 1'
}

# What a library wrote as it ended its holder is no reason to refuse the next one.
@test "a holder shares a library after another one wrote and ended its holder" {
  logs ../site/first.py
  logs ../site/good.py
  logs ../site/leaves.py 'os.write(1, b"leaves\n")' 'os._exit(3)'
  expects test_1.py 1 1 'import first' 'import leaves'
  expects test_2.py good.__name__ "'good'" 'import first' 'import good'
  expects test_3.py good.__name__ "'good'" 'import first' 'import good'

  run -4 --separate-stderr purba

  [[ "${output}" == *$'\n3 cases: 2 passed, 1 blocked; 1 project error\n'* ]] || false
  loaded 'first 1' 'good 1' 'leaves 2'
}

# The process that refuses a library ends, so the libraries above it load again in a new one.
@test "a library below a refused one loads for each module" {
  logs ../site/first.py
  logs ../site/prints.py 'print("hello")'
  logs ../site/below.py
  twice below below.__name__ "'below'" 'import first' 'import prints' 'import below'

  run -0 --separate-stderr purba

  passed test_below_1.py test_below_2.py || false
  loaded 'below 2' 'first 2' 'prints 3'
}

@test "a library that is refused for one folder is shared in another one" {
  logs ../site/looks.py 'import tools'
  mkdir east west
  printf 'print("hello")\n' >east/tools.py
  printf 'WHO = "west"\n' >west/tools.py
  expects east/test_1.py looks.__name__ "'looks'" 'import looks'
  expects west/test_1.py looks.tools.WHO "'west'" 'import looks'
  expects west/test_2.py looks.tools.WHO "'west'" 'import looks'
  expects west/test_3.py looks.tools.WHO "'west'" 'import looks'

  run -0 --separate-stderr purba

  passed east/test_1.py west/test_1.py west/test_2.py west/test_3.py || false
  loaded 'looks 3'
}

# Python compiles a file once, so no later load of the library gives the warning.
@test "a SyntaxWarning of a library prints with the load of the module, shared or not" {
  unset PYTHONDONTWRITEBYTECODE
  logs ../site/compiles.py 'PATTERN = "\d"'
  logs ../site/prints.py 'PATTERN = "\d"' 'print("hello")'
  twice compiles compiles.__name__ "'compiles'" 'import compiles'
  twice prints prints.__name__ "'prints'" 'import prints'

  run -0 --separate-stderr purba

  printed <<'LINES' || false
compiles.py:4: SyntaxWarning:
  PATTERN = "\d"
test_compiles_1.py::test_one passed
test_compiles_2.py::test_one passed
prints.py:4: SyntaxWarning:
  PATTERN = "\d"
hello
test_prints_1.py::test_one passed
test_prints_2.py::test_one passed
4 cases: 4 passed
LINES
  loaded 'compiles 1' 'prints 3'
}

# Python then compiles the library at each load, so each one gives the warning.
@test "with no bytecode written, a SyntaxWarning of a refused library prints once a module" {
  logs ../site/prints.py 'PATTERN = "\d"' 'print("hello")'
  twice prints prints.__name__ "'prints'" 'import prints'

  PYTHONDONTWRITEBYTECODE=1 run -0 --separate-stderr purba

  printed <<'LINES'
prints.py:4: SyntaxWarning:
  PATTERN = "\d"
hello
test_prints_1.py::test_one passed
prints.py:4: SyntaxWarning:
  PATTERN = "\d"
hello
test_prints_2.py::test_one passed
2 cases: 2 passed
LINES
}

@test "a load that each test repeats loads no shared library again" {
  logs ../site/first.py
  twice repeats 'THREAD.is_alive()' True 'import first' 'import threading' \
    'THREAD = threading.Thread(target=threading.Event().wait, daemon=True)' 'THREAD.start()'

  run -0 --separate-stderr purba

  passed test_repeats_1.py test_repeats_2.py || false
  loaded 'first 1'
}

@test "a library draws the same from random in each module, and a test draws its own" {
  logs ../site/draws.py 'import random' 'DRAWN, MADE = random.random(), random.Random()'
  local number seed
  for number in 1 2; do
    printf '%s\n' 'import draws' 'import os, random' 'TOP = random.random()' \
      'def test_one() -> None:' '    with open(os.environ["LOADS"] + "-drawn", "a") as drawn:' \
      '        drawn.write(f"{draws.DRAWN} {TOP} {random.random()} {draws.MADE.random()}\n")' \
      '    got = 1' '    assert got == 1' >"test_${number}.py"
  done

  for seed in 81 81 82; do
    PURBA_RANDOM_SEED=${seed} run -0 --separate-stderr purba
    passed test_1.py test_2.py || false
  done

  loaded 'draws 3' || false
  local at one two again_one again_two other
  {
    read -ra one && read -ra two && read -ra again_one && read -ra again_two && read -ra other
  } <../loads-drawn
  [[ "${again_one[*]} ${again_two[*]}" == "${one[*]} ${two[*]}" ]] || false
  [[ "${two[0]}" == "${one[0]}" && "${other[0]}" != "${one[0]}" ]] || false
  for at in 1 2 3; do
    [[ "${two[at]}" != "${one[at]}" ]] || false
  done
}

@test "a holder ends after the last module that needs it" {
  logs ../site/first.py
  local number
  for number in 1 2 3; do
    printf '%s\n' 'import os, subprocess' 'def test_one() -> None:' \
      '    found = subprocess.run(["ps", "-A", "-o", "pgid="], capture_output=True, text=True)' \
      '    with open(os.environ["LOADS"] + "-group", "a") as group:' \
      '        group.write(f"{found.stdout.split().count(str(os.getpgrp()))}\n")' \
      '    got = 1' '    assert got == 1' >"test_${number}.py"
  done
  printf '%s\n' 'import first' "$(<test_1.py)" >test_1.py
  printf '%s\n' 'import first' "$(<test_2.py)" >test_2.py

  # purba leads a group of its own, which then holds the processes of the run alone.
  local purba
  purba=$(command -v purba)
  run -0 --separate-stderr "${purba%/*}/python" -c \
    'import os; os.setpgid(0, 0); os.execvp("purba", ["purba"])'

  passed test_1.py test_2.py test_3.py || false
  local with again without
  { read -r with && read -r again && read -r without; } <../loads-group
  ((with == again && with == without + 1))
}

@test "when a module ends its holder, the run goes on with a new one" {
  logs ../site/first.py
  expects test_1.py first.__name__ "'first'" 'import first' 'import os, signal' \
    'os.kill(os.getppid(), signal.SIGKILL)'
  expects test_2.py first.__name__ "'first'" 'import first'
  expects test_3.py first.__name__ "'first'" 'import first'

  run -0 --separate-stderr purba

  passed test_1.py test_2.py test_3.py || false
  loaded 'first 2'
}

@test "a process that a refused library started ends with its holder" {
  logs ../site/first.py
  logs ../site/starts.py 'import subprocess' 'CHILD = subprocess.Popen(["sleep", "30"])' \
    'with open(os.environ["LOADS"] + "-pids", "a") as pids:' '    pids.write(f"{CHILD.pid}\n")'
  twice starts 'starts.CHILD.poll()' None 'import first' 'import starts'

  run -4 --separate-stderr purba

  local left='[process-left-alive] the load of FILE left a process alive in the case'
  left+=' (pid N: sleep 30), which is ended'
  printed <<LINES || false
test_starts_1.py::test_one passed
test_starts_1.py::test_one project error: ${left/FILE/test_starts_1.py}
test_starts_2.py::test_one passed
test_starts_2.py::test_one project error: ${left/FILE/test_starts_2.py}
2 cases: 2 passed; 2 project errors
LINES
  loaded 'first 2' 'starts 5' || false
  local pid
  for pid in $(<../loads-pids); do
    run ! kill -0 "${pid}"
  done
}

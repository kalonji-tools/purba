#   the decision:  docs/decisions/a-run-that-fails-prints-the-seed-that-repeats-it.md
#   the decision:  docs/decisions/purba-seeds-each-generator-that-a-test-leaves-unseeded.md
#
# Each test builds its modules in its own folder, which is the root.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

# The other files run under one seed, which `setup_suite` sets. A test here
# gives its own. One test counts each name with `PURBA` in it.
setup() {
  unset PURBA_RANDOM_SEED PYTHONHASHSEED FAULT_PURBA
  # Beside `run`, a test keeps each file that a case writes: purba charges the case with one
  # in the folder of the run.
  mkdir "${BATS_TEST_TMPDIR:?set by bats}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return
  printf '[tool.purba]\n' >pyproject.toml
  mkdir libs
  export PYTHONPATH="${PWD}/libs"
}

# `test_draw.py`, whose one test fails, and reads a number that it draws.
draw() {
  cat >test_draw.py <<'PY'
import random


def test_draw():
    drawn = random.randrange(10**9)
    assert drawn == -1
PY
}

# `run`, and then `drawn`, each failed test beside its reading, and `seed`, the
# number that the last line names, or nothing.
runs() {
  local repeats='repeats any random values of this run'
  run "$@"
  drawn=$(awk '/ failed$/ { test = $1 } $1 == "reading" { $1 = test; print }' <<<"${output}")
  seed=$(sed -n "\$s/^--random-seed \\([0-9]*\\) ${repeats}\$/\\1/p" <<<"${output}")
}

# Checks that <file> holds <all> lines, of which <distinct> differ.
holds() {
  local counted
  counted=$(awk '!seen[$0]++ { distinct++ } END { print NR, distinct + 0 }' "$1")
  [[ "${counted}" == "$2 $3" ]]
}

# Checks that purba stops before any test, with <stderr> alone.
refuses() {
  local words=$1
  shift
  run -3 --separate-stderr "$@"
  diff -u - <(printf '%s\n' "${stderr}") <<<"${words}" || return 1
  [[ -z "${output}" ]]
}

@test "a run that fails prints its seed, and the printed command draws the same value" {
  draw

  runs -1 --separate-stderr purba

  local first="${output}"
  [[ -n "${seed}" && "${seed}" -le 4294967295 ]] || false
  diff -u - <(printf '%s\n' "${first}") <<LINES || false
test_draw.py::test_draw failed
    assert drawn == -1
      expected  -1
      reading   ${drawn#* }
1 case: 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed ${seed}
--random-seed ${seed} repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  runs -1 --separate-stderr purba @.purba/failed.q --random-seed "${seed}"
  [[ "${output}" == "${first}" ]]
}

@test "a seed draws the same value in each release of purba" {
  draw

  runs -1 --separate-stderr purba --random-seed 81

  # The first draw of `random.Random(key)`, where the key is the 64-bit FNV-1a
  # hash of the seed in 8 bytes, the lowest first, and of `test_draw.py`,
  # `test_draw` and an empty name of a case, each with a zero byte after it.
  # https://www.rfc-editor.org/info/rfc9923/
  [[ "${drawn}" == 'test_draw.py::test_draw 854818107' ]]
}

@test "each run with no seed draws a new one" {
  draw

  runs -1 purba
  local first="${seed}" value="${drawn}"
  runs -1 purba

  [[ -n "${first}" && "${first}" != "${seed}" ]] || false
  [[ "${value}" != "${drawn}" ]]
}

@test "a run that passes prints no seed" {
  printf '%s\n' 'def test_one():' '    assert 1 == 1' >test_one.py

  runs -0 --separate-stderr purba --random-seed 81

  [[ "${output}" == $'test_one.py::test_one passed\n1 case: 1 passed' ]]
}

@test "the flag gives the seed before or after the query, and it beats the variable" {
  draw

  runs -1 purba --random-seed 81
  local flag="${output}" value="${drawn}"
  [[ "${seed}" == 81 ]] || false
  runs -1 purba --random-seed=81 test_draw.py
  [[ "${output}" == "${flag}" ]] || false
  runs -1 purba test_draw.py --random-seed 81
  [[ "${output}" == "${flag}" ]] || false
  runs -1 env PURBA_RANDOM_SEED=81 purba
  [[ "${output}" == "${flag}" ]] || false
  runs -1 env PURBA_RANDOM_SEED=97 purba --random-seed 81
  [[ "${output}" == "${flag}" ]] || false
  runs -1 env PURBA_RANDOM_SEED=97 purba
  [[ "${seed}" == 97 ]] || false
  [[ "${drawn}" != "${value}" ]]
}

@test "an empty PURBA_RANDOM_SEED counts as unset" {
  draw

  runs -1 env PURBA_RANDOM_SEED= purba
  local first="${seed}"
  runs -1 env PURBA_RANDOM_SEED= purba

  [[ -n "${first}" && "${first}" != "${seed}" ]]
}

@test "the smallest and the largest seed are seeds" {
  draw

  runs -1 purba --random-seed 0
  [[ "${seed}" == 0 ]] || false
  runs -1 purba --random-seed 4294967295
  [[ "${seed}" == 4294967295 ]]
}

@test "a wrong seed is an invocation error that says what to write" {
  draw
  local error='purba: invocation error:' range='must be a whole number from 0 to 4294967295'
  local flag='pass the seed that a run printed, or no --random-seed for a new one'
  local variable='set the seed that a run printed, or unset it for a new one'

  local wrong
  for wrong in abc -1 4294967296 8.5; do
    refuses "${error} --random-seed ${range}, not ${wrong}: ${flag}" purba --random-seed "${wrong}"
    refuses "${error} --random-seed ${range}, not ${wrong}: ${flag}" purba "--random-seed=${wrong}"
    refuses "${error} PURBA_RANDOM_SEED ${range}, not ${wrong}: ${variable}" \
      env PURBA_RANDOM_SEED="${wrong}" purba
  done
  refuses "${error} --random-seed ${range}: ${flag}" purba --random-seed
  refuses "${error} --random-seed ${range}: ${flag}" purba --random-seed=
}

@test "purba names each wrong seed, also a wrong variable that the flag beats" {
  draw
  local error='purba: invocation error:' range='must be a whole number from 0 to 4294967295'
  local flag='pass the seed that a run printed, or no --random-seed for a new one'
  local variable='set the seed that a run printed, or unset it for a new one'

  refuses "${error} --random-seed ${range}, not abc: ${flag}
${error} PURBA_RANDOM_SEED ${range}, not def: ${variable}" \
    env PURBA_RANDOM_SEED=def purba --random-seed abc
  refuses "${error} PURBA_RANDOM_SEED ${range}, not def: ${variable}" \
    env PURBA_RANDOM_SEED=def purba --random-seed 81
}

@test "a second --random-seed and a second query are invocation errors" {
  draw
  local usage='purba: invocation error: usage: purba [--random-seed <number>] '
  usage+='[--timeout <number>s] [--cases-at-once <number>] [--passed-output] [<query>]'

  refuses "${usage}" purba --random-seed 81 --random-seed 81
  refuses "${usage}" purba --random-seed 81 test_draw.py test_draw.py
}

@test "a random-seed in the project's file is a project error, and no test runs" {
  draw
  printf 'random-seed = 97\n' >>pyproject.toml

  runs -4 --separate-stderr purba

  local words='random-seed under [tool.purba] would give each run the same random values: '
  words+='remove it, and pass --random-seed 97 to repeat one run'
  words="pyproject.toml project error: ${words}"$'\n0 cases; 1 project error'
  [[ "${output}" == "${words}" ]] || false

  # A value that is no seed has no number to repeat.
  printf '%s\n' '[tool.purba]' 'random-seed = "abc"' >pyproject.toml
  runs -4 --separate-stderr purba
  [[ "${output}" == "${words/ 97 / 81 }" ]]
}

@test "a run in which no code of a test module ran prints no seed" {
  printf '%s\n' 'def test_one(:' >test_broken.py

  runs -4 --separate-stderr purba --random-seed 81
  [[ "${lines[${#lines[@]} - 1]}" == 'rerun 1 project error: purba @.purba/failed.q' ]] || false

  rm test_broken.py
  printf '%s\n' 'def test_one(self):' '    assert 1 == 1' >test_self.py
  runs -4 --separate-stderr purba --random-seed 81
  [[ "${lines[${#lines[@]} - 1]}" == 'rerun 1 blocked: purba @.purba/failed.q' ]] || false
  [[ ! -e .purba/failed.seed ]]
}

@test "a run whose module raises as it loads prints the seed" {
  printf '%s\n' '1 / 0' 'def test_one():' '    assert 1 == 1' >test_raises.py

  runs -4 --separate-stderr purba --random-seed 81

  local rerun='rerun 1 blocked: purba @.purba/failed.q --random-seed 81'
  [[ "${lines[${#lines[@]} - 2]}" == "${rerun}" ]] || false
  [[ "${seed}" == 81 ]] || false

  # CPython refuses the second module, so none of its code runs.
  printf '%s\n' 'return 1' 'def test_two():' '    assert 1 == 1' >test_return.py
  runs -4 --separate-stderr purba --random-seed 81
  [[ "${lines[${#lines[@]} - 2]}" == "${rerun/1 blocked/2 blocked}" ]]
}

@test "a run in which skip_if switched off every case prints no seed" {
  printf '%s\n' 'import sys' '' 'from purba import skip_if' '' '' \
    '@skip_if(sys.platform != "none", "not here")' 'def test_one():' '    assert 1 == 1' \
    >test_skips.py

  run -2 --separate-stderr purba --random-seed 81

  [[ "${output}" == *'1 case: 1 skipped' ]]
}

@test "a run that writes no .purba/failed.q prints the command that the tester typed" {
  printf '%s\n' 'def test_one():' '    assert 1 == 1' >test_one.py
  printf '%s\n' '[tool.purba.tags]' 'slow = "takes a minute"' >pyproject.toml

  runs -4 --separate-stderr purba --random-seed 81

  diff -u - <(printf '%s\n' "${lines[@]:2}") <<'LINES'
1 case: 1 passed; 1 project error
rerun: purba --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a run that cannot write .purba/failed.q prints the typed command, which a shell can read" {
  draw
  printf 'a file\n' >.purba

  runs -3 --separate-stderr purba 'path(test_draw.py) & name(test_draw)' --random-seed 81

  local typed="purba 'path(test_draw.py) & name(test_draw)' --random-seed 81"
  diff -u - <(printf '%s\n' "${lines[@]:4}") <<LINES || false
rerun: ${typed}
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == 'purba: invocation error: cannot write .purba/failed.q: '* ]] || false

  # The other form of the flag, and its other place, print one seed too.
  runs -3 --separate-stderr purba --random-seed=81 test_draw.py
  [[ "${lines[4]}" == 'rerun: purba test_draw.py --random-seed 81' ]] || false

  rm .purba
  run -1 --separate-stderr bash -c "${typed}"
  [[ "${lines[0]}" == 'test_draw.py::test_draw failed' ]]
}

@test "a replay and a reader draw what their case drew" {
  cat >test_draws.py <<'PY'
import random
import threading
from pathlib import Path

top = random.Random()


def note(name, value):
    with Path("..", name).open("a") as file:
        file.write(f"{value}\n")
    return value


def test_reader():
    first = note("reader", random.randrange(10**9))
    assert first != -1
    assert note("reader", random.randrange(10**9)) != -1


def test_reader_of_gauss():
    # The second call gives the value that the first one kept.
    first = note("gauss", random.gauss(0, 1))
    assert first != 5
    assert note("gauss", random.gauss(0, 1)) != 5


def test_replay():
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    drawn = [random.randrange(10**9), top.randrange(10**9), random.Random().randrange(10**9)]
    drawn.append(random.gauss(0, 1))
    note("replay", drawn)
    assert drawn != []
    assert len(drawn) == 4
PY

  runs -0 --separate-stderr env PURBA_RANDOM_SEED=81 purba

  # The case draws twice, and the reader draws the second value again.
  holds ../reader 3 2
  holds ../gauss 3 2
  holds ../replay 2 1
}

@test "each generator with no seed draws the same under the same seed, and else under another" {
  cat >libs/children.py <<'PY'
import os
import random


def child():
    read, write = os.pipe()
    pid = os.fork()
    if pid == 0:
        os.write(write, f"{random.randrange(10**9)} {random.Random().randrange(10**9)}".encode())
        os._exit(0)
    os.waitpid(pid, 0)
    return os.read(read, 100).decode()
PY
  cat >test_draws.py <<'PY'
import random
import threading

import maker
from children import child
from purba import case, use

top = random.Random()
loaded = random.randrange(10**9)
# `gauss` makes two values, and keeps the second for the next call.
random.gauss(0, 1)
# Nothing holds this generator.
random.Random()


class Own(random.Random):
    pass


def generator():
    return random.Random()


def test_shared():
    drawn = random.randrange(10**9)
    assert drawn == -1


def test_shared_again():
    drawn = random.randrange(10**9)
    assert drawn == -1


def test_gauss():
    drawn = round(random.gauss(0, 1) * 10**9)
    assert drawn == 0


def test_gauss_again():
    drawn = round(random.gauss(0, 1) * 10**9)
    assert drawn == 0


def test_top():
    drawn = top.randrange(10**9)
    assert drawn == -1


def test_top_again():
    drawn = top.randrange(10**9)
    assert drawn == -1


def test_library():
    drawn = maker.made.randrange(10**9)
    assert drawn == -1


def test_drawn_by_the_load():
    drawn = loaded + 0
    assert drawn == -1


def test_inside():
    drawn = [random.Random().randrange(10**9), random.Random().randrange(10**9)]
    assert drawn == []


def test_subclass():
    drawn = Own().randrange(10**9)
    assert drawn == -1


def test_fixture(made=use(generator)):
    drawn = made.randrange(10**9)
    assert drawn == -1


def test_fixture_again(made=use(generator)):
    drawn = made.randrange(10**9)
    assert drawn == -1


def test_thread():
    drawn = []
    worker = threading.Thread(target=lambda: drawn.append(random.randrange(10**9)))
    worker.start()
    worker.join()
    assert drawn == []


def test_children():
    drawn = [child(), child()]
    assert drawn == []


def test_cases(n):
    drawn = random.randrange(10**9)
    assert drawn == n


one = case(test_cases, n=-1)
two = case(test_cases, n=-2)
PY
  printf '%s\n' 'import random' '' 'made = random.Random()' >libs/maker.py
  printf '%s\n' 'import random' '' '' 'def test_shared():' '    drawn = random.randrange(10**9)' \
    '    assert drawn == -1' >test_more.py
  # The file that the load leaves open makes each test load the module again.
  printf '%s\n' 'import random' 'from pathlib import Path' '' 'log = Path("log").open("a")' \
    'loaded = random.randrange(10**9)' '' '' 'def test_loaded():' '    drawn = loaded + 0' \
    '    assert drawn == -1' '' '' 'def test_draw():' '    drawn = random.randrange(10**9)' \
    '    assert drawn == -1' >test_open.py

  runs -1 --separate-stderr env PURBA_RANDOM_SEED=81 purba
  printf '%s\n' "${drawn}" >first
  runs -1 --separate-stderr env PURBA_RANDOM_SEED=81 purba
  printf '%s\n' "${drawn}" >again
  runs -1 --separate-stderr env PURBA_RANDOM_SEED=82 purba
  printf '%s\n' "${drawn}" >other

  holds first 19 19
  diff -u first again || false
  # No line of the one is a line of the other.
  run -1 grep -Fxf first other
  # No two tests, cases, generators, modules or children draw one value.
  grep -oE '[0-9]{4,}' first >values
  holds values 23 23

  local picked
  for picked in test_draws.py::test_shared_again test_draws.py::test_cases::two; do
    runs -1 --separate-stderr env PURBA_RANDOM_SEED=81 purba "${picked}"
    grep -Fx "${drawn}" first
  done
}

@test "a seed that the module gives as it loads stays, and one that an import gives does not" {
  printf '%s\n' 'import random' '' 'random.seed(0)' >libs/library.py
  printf '%s\n' 'import random' '' '' 'def seed_everything(n):' '    random.seed(n)' >libs/helper.py
  local test=$'\n\ndef test_draw():\n    drawn = random.randrange(1000)\n    assert drawn == -1'
  printf '%s\n' 'import random' '' 'random.seed(42)' "${test}" >test_own.py
  printf '%s\n' 'import random' '' 'import helper' '' 'helper.seed_everything(42)' "${test}" \
    >test_helper.py
  printf '%s\n' 'import random' '' 'random.setstate(random.Random(42).getstate())' "${test}" \
    >test_state.py
  printf '%s\n' 'import random' '' 'import library' "${test}" >test_library.py
  printf '%s\n' 'import random' '' 'random.seed(42)' 'random.seed()' "${test}" >test_unseeds.py
  printf '%s\n' 'import random' 'from pathlib import Path' '' 'log = Path("log").open("a")' \
    'random.seed(42)' "${test}" >test_open.py
  cat >test_kept.py <<'PY'
import random

kept = random.Random(42)
later = random.Random()
later.seed(42)


def test_draw():
    drawn = [kept.randrange(1000), later.randrange(1000)]
    assert drawn == []
PY

  runs -1 --separate-stderr env PURBA_RANDOM_SEED=81 purba
  printf '%s\n' "${drawn}" >first
  runs -1 --separate-stderr env PURBA_RANDOM_SEED=82 purba
  printf '%s\n' "${drawn}" >other

  local stays
  stays=$(printf '%s\n' 'test_helper.py::test_draw 654' 'test_kept.py::test_draw [654, 654]' \
    'test_open.py::test_draw 654' 'test_own.py::test_draw 654' 'test_state.py::test_draw 654')
  grep -Fxf first other >stayed
  diff -u stayed - <<<"${stays}"
  holds first 7 7
}

@test "a seed that a test gives stays in that test alone" {
  cat >test_inside.py <<'PY'
import random


def test_seeds():
    random.seed(42)
    drawn = random.randrange(1000)
    assert drawn == -1


def test_next():
    drawn = random.randrange(1000)
    assert drawn == 654
PY

  runs -1 --separate-stderr env PURBA_RANDOM_SEED=81 purba

  [[ "${drawn}" == *'test_seeds 654'* ]] || false
  [[ "${output}" == *'2 cases: 2 failed'* ]]
}

@test "no seed reaches secrets, uuid4 or SystemRandom" {
  cat >test_secrets.py <<'PY'
import random
import secrets
import uuid
from pathlib import Path


def test_draws():
    drawn = [secrets.randbits(64), uuid.uuid4().int, random.SystemRandom().getrandbits(64)]
    with Path("../values").open("a") as file:
        file.writelines(f"{value}\n" for value in drawn)
    assert len(drawn) == 3
PY

  runs -0 --separate-stderr purba --random-seed 81
  runs -0 --separate-stderr purba --random-seed 81

  holds ../values 6 6
}

@test "a wrong seed and a copy act as in Python" {
  cat >test_python.py <<'PY'
import copy
import pickle
import random

from purba import raises


def test_wrong():
    with raises(TypeError, match=r"supported seed types"):
        random.Random([])


def test_copies():
    drawn = random.Random()
    copies = [copy.deepcopy(drawn), pickle.loads(pickle.dumps(drawn))]
    values = {made.random() for made in [drawn, *copies]}
    assert len(values) == 1


def test_seed_takes_what_python_takes():
    drawn = random.Random()
    drawn.seed(a=42, version=2)
    assert drawn.randrange(1000) == 654
PY

  runs -0 --separate-stderr env PURBA_RANDOM_SEED=81 purba
}

# `libs/numpy`, with each name of numpy that purba reaches. Its generator is C
# code of CPython that no hook reaches, as numpy's own is.
fake_numpy() {
  mkdir -p libs/numpy/random
  : >libs/numpy/__init__.py
  printf '%s\n' 'from secrets import randbits' >libs/numpy/random/bit_generator.py
  cat >libs/numpy/random/__init__.py <<'PY'
import _random

from . import bit_generator

_shared = _random.Random(bit_generator.randbits(128))
set_state = _shared.setstate


def seed(given):
    if not 0 <= given < 2**32:
        raise ValueError("Seed must be between 0 and 2**32 - 1")
    _shared.seed(given)


def randint(high):
    return int(_shared.random() * high)


def default_rng(seed=None):
    return _random.Random(bit_generator.randbits(128) if seed is None else seed)
PY
}

@test "purba seeds the shared generator of numpy, and each one that numpy builds with no seed" {
  fake_numpy
  cat >test_numpy.py <<'PY'
import numpy.random

loaded = numpy.random.randint(10**9)
top = numpy.random.default_rng()


def test_shared():
    drawn = numpy.random.randint(10**9)
    assert drawn == -1


def test_shared_again():
    drawn = numpy.random.randint(10**9)
    assert drawn == -1


def test_built():
    drawn = int(numpy.random.default_rng().random() * 10**9)
    assert drawn == -1


def test_built_again():
    drawn = int(numpy.random.default_rng().random() * 10**9)
    assert drawn == -1


def test_top():
    drawn = int(top.random() * 10**9)
    assert drawn == -1


def test_drawn_by_the_load():
    drawn = loaded + 0
    assert drawn == -1
PY
  cat >test_late.py <<'PY'
def test_late():
    import numpy.random

    drawn = numpy.random.randint(10**9)
    assert drawn == -1
PY
  local test=$'\n\ndef test_draw():\n'
  test+=$'    drawn = numpy.random.randint(10**9)\n    assert drawn == -1'
  printf '%s\n' 'import numpy.random' '' 'numpy.random.seed(42)' "${test}" >test_seeded.py
  printf '%s\n' 'import random' '' 'import numpy.random' '' \
    'numpy.random.set_state(random.Random(42).getstate()[1])' "${test}" >test_state.py
  printf '%s\n' 'import numpy.random' '' 'numpy.random.seed(0)' >libs/library.py
  printf '%s\n' 'import library' 'import numpy.random' "${test}" >test_library.py

  runs -1 --separate-stderr env PURBA_RANDOM_SEED=81 purba
  printf '%s\n' "${drawn}" >first
  runs -1 --separate-stderr env PURBA_RANDOM_SEED=81 purba
  printf '%s\n' "${drawn}" >again
  runs -1 --separate-stderr env PURBA_RANDOM_SEED=82 purba
  printf '%s\n' "${drawn}" >other

  holds first 10 10
  diff -u first again || false
  grep -Fxf first other >stayed
  diff -u stayed - <<'LINES' || false
test_seeded.py::test_draw 639426798
test_state.py::test_draw 639426798
LINES
  # The two that stay draw one value, and no others do.
  grep -oE '[0-9]{4,}' first >values
  holds values 10 9
}

# `test_order.py`, whose one test fails, and reads a set of strings and two
# variables in order.
order() {
  cat >test_order.py <<'PY'
import os


def test_order():
    order = list({"ann", "ben", "cas", "dee", "eva", "fay", "gus"})
    assert order == []


def test_variables():
    variables = [os.environ.get("PYTHONHASHSEED"), str(os.environ).count("PURBA")]
    assert variables == []
PY
}

@test "the order of a set of strings follows the seed" {
  order

  runs -1 --separate-stderr purba --random-seed 81
  printf '%s\n' "${drawn}" >first
  grep -F "test_variables ['81', 0]" first
  # A file of the project can hide a module of Python.
  : >libs/signal.py
  runs -1 --separate-stderr purba --random-seed 81
  [[ "${drawn}" == "$(<first)" ]] || false
  rm libs/signal.py

  local given
  for given in 81 82 83 84; do
    runs -1 --separate-stderr purba --random-seed "${given}" test_order.py::test_order
    printf '%s\n' "${drawn}"
  done >orders
  sort -u orders >distinct
  run -1 holds distinct 1 1

  # A seed that purba draws reaches the order too, and its command repeats it.
  runs -1 --separate-stderr purba
  local first="${output}"
  runs -1 --separate-stderr purba @.purba/failed.q --random-seed "${seed}"
  [[ "${output}" == "${first}" ]]
}

@test "purba starts again once, unless PYTHONHASHSEED is set" {
  order
  printf '%s\n' 'open("starts", "a").write("start\n")' >libs/sitecustomize.py

  local set
  for set in '' random; do
    : >starts
    runs -1 --separate-stderr env PYTHONHASHSEED="${set}" purba --random-seed 81
    [[ "${drawn}" == *"['81', 0]" ]] || false
    holds starts 2 1
  done
  : >starts
  runs -1 --separate-stderr env PYTHONHASHSEED=5 purba --random-seed 81
  [[ "${drawn}" == *"['5', 0]" ]] || false
  holds starts 1 1
}

@test "under python -I or -E, purba does not start again, and the run goes on" {
  order
  local purba option
  purba=$(command -v purba)
  printf '%s\n' 'open("starts", "a").write("start\n")' >program.py
  cat "${purba}" >>program.py

  for option in -I -E; do
    : >starts
    runs -1 --separate-stderr "${purba%/*}/python" "${option}" program.py --random-seed 81
    [[ "${drawn}" == *'[None, 0]' ]] || false
    [[ "${seed}" == 81 ]] || false
    holds starts 1 1
  done
}

@test "the second start keeps each option of Python" {
  printf '%s\n' 'def test_one():' '    assert 1 == 1' >test_one.py
  local purba
  purba=$(command -v purba)

  runs -0 --separate-stderr "${purba%/*}/python" -O "${purba}" --random-seed 81

  local words='purba: warning: Python runs with -O, '
  words+='so an assert outside a test module does not run'
  [[ "${stderr}" == "${words}" ]]
}

@test "a name near PURBA_RANDOM_SEED is an invocation error" {
  local words='purba: invocation error: PURBA_RANDOM_SED is no variable of purba; '
  words+='the nearest is PURBA_RANDOM_SEED'
  refuses "${words}" env PURBA_RANDOM_SED=81 purba
}

@test "a run goes on where the system refuses the second start" {
  order
  local python
  python=$(command -v purba)
  python="${python%/*}/python"
  printf '%s\n' 'import sys' '' 'import purba' '' 'sys.executable = "/no/such/python"' \
    'sys.exit(purba._main())' >program.py

  runs -1 --separate-stderr "${python}" program.py --random-seed 81

  [[ "${drawn}" == *'[None, 0]' ]] || false
  [[ "${seed}" == 81 ]] || false
  [[ -z "${stderr}" ]]
}

@test "a program that Python reads from stdin or from -c does not start again" {
  order
  local python program
  python=$(command -v purba)
  python="${python%/*}/python"
  program=$'import sys, purba\nsys.argv = ["purba", "--random-seed", "81"]\nsys.exit(purba._main())'

  runs -1 --separate-stderr "${python}" - <<<"${program}"
  [[ "${seed}" == 81 && "${drawn}" == *'[None, 0]' ]] || false

  runs -1 --separate-stderr "${python}" -c "${program}"
  [[ "${seed}" == 81 && "${drawn}" == *'[None, 0]' ]]
}

@test "a program that calls purba's _main twice draws a seed for each run" {
  draw
  local python
  python=$(command -v purba)
  python="${python%/*}/python"
  printf '%s\n' 'import purba' '' 'purba._main()' 'purba._main()' >program.py

  runs -0 --separate-stderr "${python}" program.py

  [[ "${#lines[@]}" -eq 14 ]] || false
  [[ "${lines[6]}" == '--random-seed '*' repeats any random values of this run' ]] || false
  [[ "${lines[6]}" != "${lines[13]}" ]]
}

@test "a rerun with another seed than that of .purba/failed.q is refused, and says how to go on" {
  draw
  runs -1 purba --random-seed 81
  local first="${output}"
  printf '%s\n' 'def test_new():' '    assert 1 == 2' >test_new.py
  runs -1 purba test_new.py --random-seed 97
  [[ "$(<.purba/failed.seed)" == 97 ]] || false

  local words='purba: invocation error: .purba/failed.q holds the failures of another run, '
  words+='with --random-seed 97, not 81: pass --random-seed 97 to run those, or give the id of '
  words+='a test in place of @.purba/failed.q to keep 81'
  refuses "${words}" purba @.purba/failed.q --random-seed 81
  refuses "${words}" env PURBA_RANDOM_SEED=81 purba @.purba/failed.q
  refuses "${words}" purba '@./.purba/failed.q | test_draw.py' --random-seed 81
  printf '%s\n' '[tool.purba.queries]' 'again = "@.purba/failed.q"' >pyproject.toml
  refuses "${words}" purba again --random-seed 81

  runs -1 purba @.purba/failed.q --random-seed 97
  [[ "${lines[0]}" == 'test_new.py::test_new failed' ]] || false
  runs -1 purba test_draw.py::test_draw --random-seed 81
  [[ "${output}" == "${first}" ]]
}

@test "a rerun with no seed runs the newest failures under a new one" {
  draw
  runs -1 purba --random-seed 81
  local value="${drawn}"

  runs -1 purba @.purba/failed.q

  [[ "${lines[0]}" == 'test_draw.py::test_draw failed' ]] || false
  [[ -n "${seed}" && "${seed}" != 81 ]] || false
  [[ "${drawn}" != "${value}" ]]
}

@test "a query file with no seed of its own takes each seed" {
  draw
  printf '%s\n' 'test_draw.py::test_draw' >mine.q

  runs -1 purba --random-seed 97
  runs -1 purba @mine.q --random-seed 81
  [[ "${seed}" == 81 ]] || false

  # No code of a test module ran, so the run printed no seed.
  printf '%s\n' 'def test_one(:' >test_broken.py
  runs -4 purba test_broken.py --random-seed 97
  # No earlier run here had the seed 5.
  runs -4 purba @.purba/failed.q --random-seed 5
  [[ "${lines[0]}" == 'test_broken.py project error: '* ]]
}

@test "a run with no failure leaves no seed for the next rerun" {
  draw
  runs -1 purba --random-seed 81
  printf '%s\n' 'def test_draw():' '    assert 1 == 1' >test_draw.py
  runs -0 purba

  run -3 --separate-stderr purba @.purba/failed.q --random-seed 97

  [[ "${stderr}" == 'purba: invocation error: cannot read .purba/failed.q: '* ]] || false

  # A query that a tester writes at this path has no seed.
  printf '%s\n' 'test_draw.py::test_draw' >.purba/failed.q
  runs -0 purba @.purba/failed.q --random-seed 97
}

@test "a run that stops before it writes .purba/failed.q leaves no older seed beside it" {
  draw
  runs -1 purba --random-seed 81
  rm .purba/failed.q
  mkdir .purba/failed.q

  runs -3 --separate-stderr purba --random-seed 97
  [[ "${stderr}" == 'purba: invocation error: cannot write .purba/failed.q: '* ]] || false

  # A file at this path is what the stopped write left.
  rmdir .purba/failed.q
  printf '%s\n' 'test_draw.py::test_draw' >.purba/failed.q
  runs -1 purba @.purba/failed.q --random-seed 5
  [[ "${seed}" == 5 ]]
}

# `test_shelf.py`, whose test passes, and whose thread raises.
shelf() {
  printf '%s\n' 'import threading' '' '' 'def test_shelf():' \
    '    worker = threading.Thread(target=lambda: 1 / 0, name="W")' '    worker.start()' \
    '    worker.join()' '    books = 1 + 1' '    assert books == 2' >test_shelf.py
}

@test "a case that passed with a project error is in .purba/failed.q, and the line counts it" {
  shelf
  printf '%s\n' 'def test_lend():' '    assert 1 == 2' >test_lend.py

  runs -1 --separate-stderr env PURBA_RANDOM_SEED=81 purba

  diff -u - <(printf '%s\n' "${lines[@]:${#lines[@]}-3}") <<'LINES' || false
2 cases: 1 passed, 1 failed; 1 project error
rerun 1 failed, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "$(<.purba/failed.q)" == 'test_lend.py::test_lend | test_shelf.py::test_shelf' ]] || false

  # The failure is mended, and the error is not.
  printf '%s\n' 'def test_lend():' '    assert 1 == 1' >test_lend.py
  runs -4 --separate-stderr env PURBA_RANDOM_SEED=81 purba @.purba/failed.q
  diff -u - <(printf '%s\n' "${lines[@]:${#lines[@]}-3}") <<'LINES'
2 cases: 2 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a case with two project errors is in .purba/failed.q once, and the line counts both" {
  shelf
  printf '%s\n' '' '' 'def test_two():' \
    '    workers = [threading.Thread(target=lambda: 1 / 0, name="W") for _ in range(2)]' \
    '    for worker in workers:' '        worker.start()' '        worker.join()' \
    '    assert len(workers) == 3' >>test_shelf.py

  runs -1 --separate-stderr env PURBA_RANDOM_SEED=81 purba test_shelf.py::test_two

  local rerun='rerun 1 failed, 2 project errors: purba @.purba/failed.q --random-seed 81'
  [[ "${lines[${#lines[@]} - 2]}" == "${rerun}" ]] || false
  [[ "$(<.purba/failed.q)" == 'test_shelf.py::test_two' ]] || false

  # The case passes, and a file has two errors of its own.
  local text
  text=$(<test_shelf.py)
  printf '%s\n' "${text/== 3/== 2}" >test_shelf.py
  printf '%s\n' 'def tset_one():' '    assert 1 == 1' '' '' 'def tset_two():' '    assert 1 == 1' \
    '' '' 'def test_two():' '    assert 1 == 1' >test_near.py
  runs -4 --separate-stderr env PURBA_RANDOM_SEED=81 purba \
    'test_near.py | test_shelf.py::test_two'
  rerun='rerun 4 project errors: purba @.purba/failed.q --random-seed 81'
  [[ "${lines[${#lines[@]} - 2]}" == "${rerun}" ]] || false
  [[ "$(<.purba/failed.q)" == 'test_near.py | test_shelf.py::test_two' ]]
}

@test "a test file with an error of its own is in .purba/failed.q by its path" {
  shelf
  printf '%s\n' 'def test_one(:' >test_broken.py
  printf '%s\n' 'def tset_one():' '    assert 1 == 1' '' '' 'def test_two():' '    assert 1 == 1' \
    >test_near.py
  printf '%s\n' 'import threading' '' 'worker = threading.Thread(target=lambda: 1 / 0, name="L")' \
    'worker.start()' 'worker.join()' '' '' 'def test_loads():' '    assert 1 == 1' >test_thread.py

  runs -4 --separate-stderr env PURBA_RANDOM_SEED=81 purba

  diff -u - <(printf '%s\n' "${lines[@]:${#lines[@]}-3}") <<'LINES' || false
3 cases: 3 passed; 4 project errors
rerun 4 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  local query='test_broken.py | test_near.py | test_shelf.py::test_shelf | test_thread.py'
  [[ "$(<.purba/failed.q)" == "${query}" ]] || false

  # The rerun exits 4 while one file is left broken, as the whole run does.
  printf '%s\n' 'def test_shelf():' '    assert 1 == 1' >test_shelf.py
  printf '%s\n' 'def test_loads():' '    assert 1 == 1' >test_thread.py
  printf '%s\n' 'def test_two():' '    assert 1 == 1' >test_near.py
  runs -4 --separate-stderr env PURBA_RANDOM_SEED=81 purba @.purba/failed.q
  local rerun='rerun 1 project error: purba @.purba/failed.q --random-seed 81'
  [[ "${lines[${#lines[@]} - 2]}" == "${rerun}" ]]
}

@test "an error of a thread of a load that failed counts beside the tests that it blocks" {
  printf '%s\n' 'import threading' '' 'worker = threading.Thread(target=lambda: 1 / 0, name="L")' \
    'worker.start()' 'worker.join()' '1 / 0' '' '' 'def test_loads():' '    assert 1 == 1' \
    >test_thread.py

  runs -4 --separate-stderr env PURBA_RANDOM_SEED=81 purba

  diff -u - <(printf '%s\n' "${lines[@]:${#lines[@]}-3}") <<'LINES'
1 case: 1 blocked; 2 project errors
rerun 1 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a module that makes a callback of ctypes as it loads runs its body once" {
  printf '%s\n' 'import ctypes' 'from pathlib import Path' '' \
    'keep = ctypes.CFUNCTYPE(None)(lambda: None)' 'with Path("loads").open("a") as file:' \
    '    file.write("load\n")' '' '' 'def test_one():' '    assert 1 == 1' '' '' \
    'def test_two():' '    assert 2 == 2' >test_callback.py

  runs -0 --separate-stderr purba

  holds loads 1 1
}

@test "a Python with no ctypes runs a test" {
  printf 'raise ModuleNotFoundError("no ctypes")\n' >libs/ctypes.py
  printf '%s\n' 'def test_one():' '    assert 1 == 1' >test_one.py

  runs -0 --separate-stderr purba --random-seed 81

  [[ "${output}" == $'test_one.py::test_one passed\n1 case: 1 passed' ]] || false
  [[ -z "${stderr}" ]]
}

@test "a module that imports random runs its body once where the system refuses getrandom" {
  local python
  run uname
  [[ "${output}" == Linux ]] || skip "only Linux has a filter of system calls"
  python=$(command -v purba)
  printf '%s\n' 'import random' 'from pathlib import Path' '' \
    'with Path("loads").open("a") as file:' '    file.write("load\n")' '' '' \
    'def test_one():' '    assert random.random() != 1' '' '' \
    'def test_two():' '    assert 2 == 2' >test_random.py
  # CPython reads /dev/urandom where getrandom() does not work, and keeps the descriptor:
  # https://github.com/python/cpython/blob/v3.13.13/Python/bootstrap_hash.c#L445-L446
  # The filter gives EPERM for the number of getrandom, and lets each other call through.
  cat >refuse.py <<'PY'
import ctypes, os, struct, sys

number = {"x86_64": 318, "aarch64": 278}[os.uname().machine]
steps = [(0x20, 0, 0, 0), (0x15, 0, 1, number), (0x06, 0, 0, 0x00050001), (0x06, 0, 0, 0x7FFF0000)]
code = ctypes.create_string_buffer(b"".join(struct.pack("HBBI", *step) for step in steps))


class Program(ctypes.Structure):
    _fields_ = [("length", ctypes.c_ushort), ("filter", ctypes.c_void_p)]


program = Program(len(steps), ctypes.addressof(code))
libc = ctypes.CDLL(None, use_errno=True)
if libc.prctl(38, 1, 0, 0, 0) or libc.prctl(22, 2, ctypes.byref(program), 0, 0):
    sys.exit(f"the filter is refused: {os.strerror(ctypes.get_errno())}")
os.execv(sys.argv[1], sys.argv[1:])
PY

  run -0 --separate-stderr "${python%/*}/python" refuse.py "${python}" test_random.py

  holds loads 1 1
}

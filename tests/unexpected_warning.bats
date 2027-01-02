#   the decision:
# docs/decisions/a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case.md
#
# A warning that no warns expects, in the modules of tests/unexpected_warning: as a
# fixture builds, in the undo of a stock, in the act, as the module loads, from
# another file, and after the undo. A file that a test leaves open warns too, but not
# beside a raise that ends the call, unless a failed raises gave that raise. A
# SyntaxWarning never counts. Each case matches the exit code and the whole stdout and
# stderr.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0
load held_output.sh

@test "a warning that the test does not expect is a project error of its case, under any filters" {
  cd "${BATS_TEST_DIRNAME}/unexpected_warning"

  local rule=', and a test expects a warning by warns'
  local figure
  figure=$(
    cat <<LINES
test_stages.py::test_fixture project error: [unexpected-warning] line 7 of made gave \
UserWarning: made (test_stages.py:7)
test_stages.py::test_undo project error: [unexpected-warning] line 19 of Drawer.restore gave \
UserWarning: put back (test_stages.py:19)
test_stages.py::test_act project error: [unexpected-warning] line 41 gave \
DeprecationWarning: old (test_stages.py:26)${rule}
test_stages.py::test_quiet passed
4 cases: 1 passed, 3 blocked; 3 project errors
rerun 3 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  )

  run -4 --separate-stderr env -u PYTHONWARNINGS purba test_stages.py

  diff -u - <(printf '%s\n' "${output}") <<<"${figure}" || false
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr env PYTHONWARNINGS=error purba test_stages.py

  diff -u - <(printf '%s\n' "${output}") <<<"${figure}" || false
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr env PYTHONWARNINGS=ignore purba test_stages.py

  diff -u - <(printf '%s\n' "${output}") <<<"${figure}" || false
  [[ -z "${stderr}" ]]
}

# A file that a fixture leaves open warns once the fixture returned, so no line of
# the fixture runs. The place is then a frame of purba, which depends on the install.
@test "a warning of a fixture names the fixture and its line, and gets no rule of a test" {
  cd "${BATS_TEST_DIRNAME}/unexpected_warning"

  run -4 --separate-stderr purba test_fixtures.py

  local thrown='line 25 of Drawer.discard gave UserWarning: thrown away (test_fixtures.py:25)'
  local shown
  shown=$(sed -E 's/> \([^ ]*:[0-9]+\)$/> (…)/' <<<"${output}")
  diff -u - <(printf '%s\n' "${shown}") <<LINES || false
test_fixtures.py::test_inner project error: [unexpected-warning] line 7 of shelf gave \
UserWarning: inner (test_fixtures.py:7)
test_fixtures.py::test_no_line project error: [unexpected-warning] leaves_open gave \
ResourceWarning: unclosed file <_io.TextIOWrapper name='pyproject.toml' mode='r' \
encoding='utf-8'> (…)
test_fixtures.py::test_stock project error: [unexpected-warning] ${thrown}
test_fixtures.py::test_each project error: [unexpected-warning] line 7 of shelf gave \
UserWarning: inner (test_fixtures.py:7); line 53 gave UserWarning: loud (test_fixtures.py:32), \
and a test expects a warning by warns; ${thrown}
test_fixtures.py::test_built project error: [unexpected-warning] line 59 of Server gave \
UserWarning: starts (test_fixtures.py:59); line 62 of Server.sample gave \
DeprecationWarning: old (test_fixtures.py:62)
5 cases: 5 blocked; 5 project errors
rerun 5 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

# `dataclass` writes the `__init__`, so no line of the file is a line of it.
@test "a warning as a stock that is a dataclass starts names the stock, and no line" {
  cd "${BATS_TEST_DIRNAME}/unexpected_warning"

  run -4 --separate-stderr purba test_dataclass.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_dataclass.py::test_built project error: [unexpected-warning] Drawer gave \
UserWarning: starts (test_dataclass.py:12)
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a warning as the module loads blocks each test, and a module's suppression lets them run" {
  cd "${BATS_TEST_DIRNAME}/unexpected_warning"

  local figure
  figure=$(
    cat <<LINES
test_load.py project error: [unexpected-warning] importing the file gave UserWarning: loud \
(test_load.py:3)
test_load.py::test_one blocked: test_load.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  )

  run -4 --separate-stderr purba test_load.py

  diff -u - <(printf '%s\n' "${output}") <<<"${figure}" || false
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr env PYTHONWARNINGS=ignore purba test_load.py

  diff -u - <(printf '%s\n' "${output}") <<<"${figure}" || false
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_load_suppressed.py

  local suppressed='    ⚠ suppressed [unexpected-warning] importing the file gave'
  suppressed+=' UserWarning: loud (test_load_suppressed.py:4)'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_load_suppressed.py::test_one passed
${suppressed}
      reason: the module loads a library that warns
test_load_suppressed.py::test_two passed
${suppressed}
      reason: the module loads a library that warns
2 cases: 2 passed; 2 suppressed
LINES
  [[ -z "${stderr}" ]]
}

# The thread that waits makes the test's process load the module itself.
@test "a suppressed warning of a load shows under a case whose own process loads the module" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '[tool.purba]\n' >pyproject.toml
  printf '%s\n' '# purba: suppress-module[unexpected-warning] the module loads a loud library' \
    'import threading' 'import warnings' \
    'threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    'warnings.warn("loud", UserWarning)' '' '' \
    'def test_one():' '    got = 1' '    assert got == 1' >test_own_load.py

  run -0 --separate-stderr purba test_own_load.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_own_load.py::test_one passed
    ⚠ suppressed [unexpected-warning] importing the file gave UserWarning: loud \
(test_own_load.py:5)
      reason: the module loads a loud library
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "a test's own suppression, or a module's suppression of another check, lets no load warn" {
  cd "${BATS_TEST_DIRNAME}/unexpected_warning"

  run -4 --separate-stderr purba test_load_test_suppressed.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_load_test_suppressed.py project error: [unexpected-warning] importing the file gave \
UserWarning: loud (test_load_test_suppressed.py:3)
test_load_test_suppressed.py::test_one blocked: test_load_test_suppressed.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_load_other_check.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_load_other_check.py project error: [unexpected-warning] importing the file gave \
UserWarning: loud (test_load_other_check.py:4)
test_load_other_check.py::test_one blocked: test_load_other_check.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a warning that no line of the test leads to is the call's, such as a file it leaves open" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '[tool.purba]\n' >pyproject.toml
  printf 'a\n' >data.txt
  printf '%s\n' 'def test_one():' '    f = open("data.txt")' '    got = f.read()' \
    '    assert got == "a\n"' >test_leak.py

  run -4 --separate-stderr purba test_leak.py

  # The place is the frame that runs as the file closes, which is purba's own,
  # and its path depends on how purba was installed.
  local call='test_leak.py::test_one project error: [unexpected-warning] the call of the test'
  call+=" gave ResourceWarning: unclosed file <_io.TextIOWrapper name='data.txt'"
  [[ "${lines[0]}" == "${call}"*'> ('*'), and a test expects a warning by warns' ]] || false
  diff -u - <(printf '%s\n' "${lines[@]:1}") <<'LINES' || false
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a file that a raise left open as it ended the call prints no warning beside the case" {
  cd "${BATS_TEST_DIRNAME}/unexpected_warning"

  run -1 --separate-stderr purba test_raise_leaks.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_raise_leaks.py::test_the_call raised: ValueError: closed
    raised in lend() at test_raise_leaks.py:6
test_raise_leaks.py::test_a_cleanup failed
    the cleanup of the with at line 24 raised KeyError: 'cleanup'
2 cases: 1 failed, 1 raised
rerun 1 failed, 1 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a file that a fixture lends and leaves open does not count, and CPython shows its warning" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '[tool.purba]\n' >pyproject.toml
  printf '%s\n' 'from purba import use' '' '' 'def opened():' \
    '    return open("pyproject.toml")' '' '' 'def test_one(f=use(opened)):' \
    '    got = f.read(1)' '    assert got == "["' >test_lent.py

  run -0 --separate-stderr purba test_lent.py

  # The place is the frame that runs as the file closes, which is purba's own, and its path
  # depends on how purba was installed.
  output=$(sed -E 's/^(      ).*(ResourceWarning: unclosed file) .*/\1\2/' <<<"${output}")
  screen_is <<'LINES' || false
test_lent.py::test_one passed
    wrote:
      ResourceWarning: unclosed file
      ResourceWarning: Enable tracemalloc to get the object allocation traceback
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a warning of the text of a raise that ends the call does not count, and CPython shows it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '[tool.purba]\n' >pyproject.toml
  printf '%s\n' 'import warnings' '' '' 'class Loud(Exception):' '    def __str__(self):' \
    '        warnings.warn("the text ran", UserWarning)' '        return "closed"' '' '' \
    'def lend():' '    raise Loud' '' '' \
    'def test_one():' '    got = lend()' '    assert got == 1' >test_loud_raise.py

  run -4 --separate-stderr purba test_loud_raise.py

  screen_is <<'LINES' || false
test_loud_raise.py::test_one raised: Loud: closed
    raised in lend() at test_loud_raise.py:11
    wrote:
      test_loud_raise.py:6: UserWarning: the text ran
      test_loud_raise.py:6: UserWarning: the text ran
1 case: 1 raised
rerun 1 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a file that the raise of a failed raises left open is the call's, also in a known failure" {
  cd "${BATS_TEST_DIRNAME}/unexpected_warning"

  run -4 --separate-stderr purba test_failed_raises.py

  local call='test_failed_raises.py::test_known project error: [unexpected-warning] the call of'
  [[ "${lines[0]}" == "${call} the test gave ResourceWarning: unclosed file "* ]] || false
  diff -u - <(printf '%s\n' "${lines[@]:1}") <<'LINES'
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a warning names the place that CPython names: a file from the root, or a caller" {
  cd "${BATS_TEST_DIRNAME}/unexpected_warning"

  run -4 --separate-stderr purba test_places.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_places.py::test_library project error: [unexpected-warning] line 5 gave UserWarning: \
loud (store/shop.py:5), and a test expects a warning by warns
test_places.py::test_caller project error: [unexpected-warning] line 10 gave \
DeprecationWarning: old (test_places.py:10), and a test expects a warning by warns
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a warning after the undo does not count, and CPython shows it" {
  cd "${BATS_TEST_DIRNAME}/unexpected_warning"

  run -0 --separate-stderr purba test_late.py

  screen_is <<'LINES' || false
test_late.py::test_late passed
    wrote:
      test_late.py:6: UserWarning: late
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

# `late` warns as the process ends, after a load or a build that raised.
late=('import atexit' 'import warnings' 'from purba import use' '' ''
  'def late():' '    warnings.warn("late", UserWarning)' '' '')

@test "a warning after a load that raised does not count, and CPython shows it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '[tool.purba]\n' >pyproject.toml
  printf '%s\n' "${late[@]}" 'atexit.register(late)' 'raise ValueError("closed")' '' '' \
    'def test_one():' '    got = 1' '    assert got == 1' >test_load_raised.py

  run -4 --separate-stderr purba test_load_raised.py

  screen_is <<'LINES' || false
test_load_raised.py project error: ValueError: closed
    at test_load_raised.py:11
    wrote:
      test_load_raised.py:7: UserWarning: late
test_load_raised.py::test_one blocked: test_load_raised.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a warning after a fixture that raised does not count, and CPython shows it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '[tool.purba]\n' >pyproject.toml
  printf '%s\n' "${late[@]}" 'def lend():' '    atexit.register(late)' \
    '    raise ValueError("closed")' '' '' \
    'def test_one(n=use(lend)):' '    got = n' '    assert got == 1' >test_build_raised.py

  run -4 --separate-stderr purba test_build_raised.py

  screen_is <<'LINES' || false
test_build_raised.py::test_one project error: lend raised ValueError: closed
    raised in lend() at test_build_raised.py:12
    wrote:
      test_build_raised.py:7: UserWarning: late
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a SyntaxWarning never counts, as a helper compiles or as the test compiles a source" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '[tool.purba]\n' >pyproject.toml
  printf '%s\n' 'PATTERN = "\d+"' >helper.py
  printf '%s\n' 'from helper import PATTERN' '' '' 'def test_one():' \
    '    got = len(PATTERN)' '    assert got == 3' >test_helper.py
  cat >test_compiles.py <<'PY'
def test_one():
    got = eval(compile('"\\d"', "made.py", "eval"))
    assert got == "\\d"
PY

  # The first run compiles the helper and writes its __pycache__, so the
  # second run compiles nothing, and CPython warns nothing. A tester's
  # PYTHONDONTWRITEBYTECODE would keep __pycache__ empty.
  run -0 --separate-stderr env -u PYTHONDONTWRITEBYTECODE purba test_helper.py

  # CPython 3.14 words the warning '"\d" is an invalid escape sequence. ...'.
  local folder worded='s/(SyntaxWarning: ).*(invalid escape sequence).*/\1\2/'
  folder=$(pwd -P)
  output=$(sed -E "${worded}" <<<"${output}")
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${folder}/helper.py:1: SyntaxWarning: invalid escape sequence
  PATTERN = "\d+"
test_helper.py::test_one passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr env -u PYTHONDONTWRITEBYTECODE purba test_helper.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_helper.py::test_one passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_compiles.py

  output=$(sed -E "${worded}" <<<"${output}")
  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_compiles.py::test_one passed
    wrote:
      made.py:1: SyntaxWarning: invalid escape sequence
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

#   the decision:
# docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md
#
# Python's suggestion and an exception's notes, in the modules of
# tests/exception_words. Each case matches the exit code and the whole stdout.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0
load held_output.sh

setup() {
  cp -R "${BATS_TEST_DIRNAME}/exception_words/." "${BATS_TEST_TMPDIR:?set by bats}"
  cd "${BATS_TEST_TMPDIR}" || return
}

@test "a fixture and a stock that raise as a case builds print the suggestion and each note" {
  run -4 --separate-stderr purba test_build.py

  local shelf="AttributeError: 'Shelf' object has no attribute 'counts'. Did you mean: 'count'?"
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_build.py::test_fixture project error: size raised ${shelf}
    a shelf keeps its count
    raised in size() at test_build.py:11
test_build.py::test_stock project error: Rack.sample raised ${shelf}
    a rack holds one shelf
    a shelf holds ten books
    and no more
    raised in sample() at test_build.py:20
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a module that raises as it loads prints the suggestion and each note" {
  run -4 --separate-stderr purba test_load.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_load.py project error: NameError: name 'counts' is not defined. Did you mean: 'count'?
    the module keeps a count
    at test_load.py:3
test_load.py::test_total blocked: test_load.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a test that raised prints the suggestion, then each note above the frame" {
  run -4 --separate-stderr purba test_act.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_act.py::test_count raised: NameError: name 'counts' is not defined. Did you mean: 'count'?
test_act.py::test_stack raised: ValueError: no shelf
    a shelf holds ten books
    raised in stack() at test_act.py:4
2 cases: 2 raised
rerun 2 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a with whose entry or cleanup raises prints the suggestion, and each note under the with" {
  run -1 --separate-stderr purba test_with.py

  local door="AttributeError: 'Door' object has no attribute 'counts'. Did you mean: 'count'?"
  local gate="AttributeError: 'Gate' object has no attribute 'counts'. Did you mean: 'count'?"
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_with.py::test_door failed
    the entry of the with at line 17 raised ${door}
      a door keeps a count
test_with.py::test_gate failed
    the cleanup of the with at line 38 raised ${gate}
      a gate keeps a count
2 cases: 2 failed
rerun 2 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a stock's undo that raises prints the suggestion before 'after restore', and each note" {
  run -4 --separate-stderr purba test_undo.py

  local shelf="AttributeError: 'Shelf' object has no attribute 'counts'. Did you mean: 'count'?"
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_undo.py::test_drawer passed
test_undo.py::test_drawer project error: Drawer.restore raised ${shelf}
    a drawer puts its shelf back
    raised in restore() at test_undo.py:18
test_undo.py::test_lamp passed
test_undo.py::test_lamp project error: Lamp.fingerprint raised ${shelf} after restore
    a lamp counts after restore
    raised in fingerprint() at test_undo.py:43
2 cases: 2 passed; 2 project errors
rerun 2 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a thread's exception prints the suggestion, and its note only in CPython's own text" {
  run -4 --separate-stderr purba test_thread.py

  local counts="NameError: name 'counts' is not defined. Did you mean: 'count'?"
  screen_is <<LINES
test_thread.py::test_thread passed
test_thread.py::test_thread project error: thread T raised ${counts}
    wrote:
      Exception in thread T:
      ${counts}
      a thread keeps its own count
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "an annotation that names nothing prints the suggestion, and a note only at the load" {
  run -4 --separate-stderr purba test_annotation.py

  local counts="NameError: name 'Counts' is not defined. Did you mean: 'Count'?"
  # Python 3.14 evaluates an annotation only when inspect.signature reads it,
  # and an earlier Python as the def runs, so the module does not load.
  # https://peps.python.org/pep-0649/
  # The Python that runs purba sits beside it.
  local purba lines
  purba=$(command -v purba)
  if "${purba%/*}/python" -c 'import sys; sys.exit(sys.version_info < (3, 14))'; then
    lines="test_annotation.py::test_size project error: ${counts}"
  else
    lines="test_annotation.py project error: ${counts}"
    lines+=$'\n'"    an annotation counts"
    lines+=$'\n'"    at test_annotation.py:16"
    lines+=$'\n'"    raised in counted() at test_annotation.py:10"
    lines+=$'\n'"test_annotation.py::test_size blocked: test_annotation.py did not load"
  fi
  diff -u - <(printf '%s\n' "${output}") <<LINES
${lines}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a stock's method that inspect cannot read prints the suggestion, and no note" {
  run -4 --separate-stderr purba test_stock_class.py

  local names="NameError: name 'names' is not defined. Did you mean: 'name'?"
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_stock_class.py::test_rack project error: ${names}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

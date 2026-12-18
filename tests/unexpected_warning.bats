#   the decision:
# docs/decisions/a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case.md
#
# A warning that no warns expects, in the modules of tests/unexpected_warning: as a
# fixture builds, in the undo of a stock, in the act, and as the module loads. Each
# case matches the exit code and the whole stdout and stderr.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

@test "a warning that the test does not expect is a project error of its case, under any filters" {
  cd "${BATS_TEST_DIRNAME}/unexpected_warning"

  local rule=', and a test expects a warning by warns'
  local figure
  figure=$(
    cat <<LINES
test_stages.py::test_fixture project error: [unexpected-warning] the build of its inputs gave \
UserWarning: made (test_stages.py:7)${rule}
test_stages.py::test_undo project error: [unexpected-warning] the undo of its stocks gave \
UserWarning: put back (test_stages.py:19)${rule}
test_stages.py::test_act project error: [unexpected-warning] line 41 gave \
DeprecationWarning: old (test_stages.py:26)${rule}
test_stages.py::test_quiet passed
4 cases: 1 passed, 3 blocked; 3 project errors
rerun 3 blocked: purba @.purba/failed.q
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

@test "a warning as the module loads blocks each test, and a module's suppression lets them run" {
  cd "${BATS_TEST_DIRNAME}/unexpected_warning"

  run -4 --separate-stderr purba test_load.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_load.py project error: [unexpected-warning] importing the file gave UserWarning: loud \
(test_load.py:3)
test_load.py::test_one blocked: test_load.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_load_suppressed.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_load_suppressed.py::test_one passed
    ⚠ suppressed [unexpected-warning] importing the file gave UserWarning: loud \
(test_load_suppressed.py:4)
      reason: the module loads a library that warns
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

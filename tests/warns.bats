#   the decision:
# docs/decisions/a-test-expects-a-raise-by-raises-and-a-warning-by-warns.md
#
# `with warns(SomeWarning, match=r"…") as caught:`, in the module of tests/warns,
# and the stubs of `raises` and `warns`. Each case matches the exit code and the
# whole stdout.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

@test "a warns shows every category, fails with its line, and may hold a raises" {
  cd "${BATS_TEST_DIRNAME}/warns"

  run -1 --separate-stderr env -u PYTHONWARNINGS purba test_warns.py

  diff -u - <(printf '%s\n' "${output}") <<LINES
test_warns.py::test_reverse project error: [warns-in-raises] the raises at line 49 \
holds the warns at line 50; put the warns outside, around the raises
test_warns.py::test_reverse_in_a_loop project error: [warns-in-raises] the raises at line 55 \
holds the warns at line 57; put the warns outside, around the raises
test_warns.py::test_deprecation passed
test_warns.py::test_alone passed
test_warns.py::test_none failed
    the warns at line 33 expects DeprecationWarning matching '^old\$', \
and the statement did not warn it
test_warns.py::test_other_message project error: [unexpected-warning] line 38 gave \
UserWarning: loud (test_warns.py:12), and a test expects a warning by warns
test_warns.py::test_warns_then_raises passed
7 cases: 3 passed, 1 failed, 3 blocked; 3 project errors
rerun 1 failed, 3 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  # The warning that the warns at line 38 does not match goes to the check, not to stderr.
  [[ -z "${stderr}" ]]
}

@test "a warning that a warns sends on is a project error of its case, under any filters" {
  cd "${BATS_TEST_DIRNAME}/warns"

  local loud='[unexpected-warning] line 17 gave UserWarning: loud (test_sent_on.py:7), and a'
  loud+=' test expects a warning by warns'
  local figure
  figure=$(
    cat <<LINES
test_sent_on.py::test_sent_on project error: ${loud}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  )

  run -4 --separate-stderr env -u PYTHONWARNINGS purba test_sent_on.py

  diff -u - <(printf '%s\n' "${output}") <<<"${figure}" || false
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr env PYTHONWARNINGS=ignore::UserWarning:test_sent_on \
    purba test_sent_on.py

  # A filter that names the module hides nothing from the check.
  diff -u - <(printf '%s\n' "${output}") <<<"${figure}" || false
  [[ -z "${stderr}" ]]
}

@test "a type checker reads the stubs of raises and warns from the installed wheel" {
  local purelib
  # ty 0.0.113 finds no site-packages in a free-threaded Python that is no
  # venv. ty reads an empty venv instead, and finds purba on the search path.
  purelib=$(python -c 'import sysconfig; print(sysconfig.get_path("purelib"))')
  cd "${BATS_TEST_TMPDIR:?set by bats}" || return
  python -m venv empty
  printf '%s\n' 'import warnings' '' 'from purba import raises, warns' '' '' \
    'def test_pieces() -> None:' \
    '    with raises(ValueError, match="x") as caught:' '        int("x")' \
    '    error: ValueError = caught.value' \
    '    with warns(UserWarning, match="loud") as seen:' '        warnings.warn("loud")' \
    '    warning: UserWarning = seen.value' >good.py
  printf '%s\n' 'from purba import raises, warns' '' 'raises(KeyError, "k")' \
    'warns(1, match="x")' 'with raises(KeyError, match="k") as caught:' '    pass' \
    'text: str = caught.value' >bad.py

  run -0 ty check --python empty --extra-search-path "${purelib}" good.py
  run -1 ty check --python empty --extra-search-path "${purelib}" bad.py

  [[ "${output}" == *'error[too-many-positional-arguments]'* ]] || false
  [[ "${output}" == *'error[invalid-argument-type]'* ]] || false
  [[ "${output}" == *'error[invalid-assignment]'* ]]
}

@test "an assert that is the one statement of a warns is an assert in the act" {
  cd "${BATS_TEST_DIRNAME}/warns"

  run -4 --separate-stderr env -u PYTHONWARNINGS purba test_assert_in_warns.py

  local act='an assert ran in the act; one test checks one state; check this state in a test'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_assert_in_warns.py::test_assert_in_warns project error: \
[assert-before-expectation] line 15: ${act} of its own
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a suppressed assert in a warns that does not hold fails its case" {
  cd "${BATS_TEST_DIRNAME}/warns"

  run -1 --separate-stderr env -u PYTHONWARNINGS purba test_suppressed_in_warns.py

  local act='an assert ran in the act; one test checks one state; check this state in a test'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_suppressed_in_warns.py::test_misses failed
    assert retire(shelf) == 2
      expected  2
      reading   1
    ⚠ suppressed [assert-before-expectation] line 16: ${act} of its own
      reason: the act checks what retire gives
1 case: 1 failed; 1 suppressed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a suppressed assert in a warns that replaces a hook is refused at the warns" {
  cd "${BATS_TEST_DIRNAME}/warns"

  run -4 --separate-stderr env -u PYTHONWARNINGS purba test_hook_in_warns.py

  local act='an assert ran in the act; one test checks one state; check this state in a test'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_hook_in_warns.py::test_hook_in_warns project error: [hook-replaced] line 17 \
replaced sys.unraisablehook, and a test keeps purba's hooks
    ⚠ suppressed [assert-before-expectation] line 18: ${act} of its own
      reason: the act checks what retire gives
1 case: 1 blocked; 1 project error; 1 suppressed
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a suppressed assert in a warns that sets a filter is refused before the cleanup" {
  cd "${BATS_TEST_DIRNAME}/warns"

  run -4 --separate-stderr env -u PYTHONWARNINGS purba test_before_cleanup.py::test_filter_in_warns

  local act='an assert ran in the act; one test checks one state; check this state in a test'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_before_cleanup.py::test_filter_in_warns project error: [hook-replaced] line 24 reaches \
line 10 of retire, which replaced the warning filters, and a test keeps the filters that the \
run began with
    ⚠ suppressed [assert-before-expectation] line 24: ${act} of its own
      reason: the act checks what retire gives
1 case: 1 blocked; 1 project error; 1 suppressed
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a suppressed assert in a warns that fails and replaces a hook is refused at the warns" {
  cd "${BATS_TEST_DIRNAME}/warns"

  run -4 --separate-stderr env -u PYTHONWARNINGS purba \
    test_before_cleanup.py::test_hook_in_failed_warns

  local act='an assert ran in the act; one test checks one state; check this state in a test'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_before_cleanup.py::test_hook_in_failed_warns project error: [hook-replaced] line 31 \
replaced sys.unraisablehook, and a test keeps purba's hooks
    ⚠ suppressed [assert-before-expectation] line 32: ${act} of its own
      reason: the act checks what lend gives
1 case: 1 blocked; 1 project error; 1 suppressed
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

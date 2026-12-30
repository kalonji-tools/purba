#   the decision:
# docs/decisions/a-test-that-expects-a-raise-names-more-than-its-type.md
#
# Each except that only passes, which selection refuses as type-alone, a try of one path
# whose except binds the raise, and a suppression of type-alone, in tests/expect_raise.
# Each case matches the exit code and the whole stdout and stderr.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

@test "an except that only passes is refused, and an except that binds the raise is one path" {
  cd "${BATS_TEST_DIRNAME}/expect_raise"

  run -1 --separate-stderr purba test_expect_raise.py

  local fix='as e: and check str(e)'
  local closed="expects Closed by its type alone; bind except Closed ${fix}"
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_expect_raise.py::test_pass project error: [type-alone] line 17 ${closed}
test_expect_raise.py::test_ellipsis project error: [type-alone] line 26 ${closed}
test_expect_raise.py::test_tuple project error: [type-alone] line 35 \
expects (Closed, KeyError) by its type alone; bind except (Closed, KeyError) ${fix}
test_expect_raise.py::test_bare project error: [type-alone] line 44 \
expects any raise; bind except SomeError ${fix}
test_expect_raise.py::test_two_statements project error: [type-alone] line 54 ${closed}
test_expect_raise.py::test_message passed
test_expect_raise.py::test_quiet failed
    the try at line 70 expects Closed, and the statement did not raise it
    assert got == "the library is closed"
      expected  'the library is closed'
      reading   None
test_expect_raise.py::test_suppressed passed
    ⚠ suppressed [type-alone] line 82 ${closed}
      reason: the type is the whole contract of lend
8 cases: 2 passed, 1 failed, 5 blocked; 5 project errors; 1 suppressed
rerun 1 failed, 5 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a raises swallows the raise it expects, fails with its line, and ends the act" {
  cd "${BATS_TEST_DIRNAME}/expect_raise"

  run -1 --separate-stderr purba test_raises.py

  local alone='expects Closed by its type alone; add match=r"…", or check caught.value'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_raises.py::test_type_alone project error: [type-alone] line 52 ${alone} \
after with raises(Closed) as caught:
test_raises.py::test_held passed
test_raises.py::test_alone passed
test_raises.py::test_no_raise failed
    the raises at line 28 expects Closed matching 'closed', and the statement did not raise it
test_raises.py::test_other_message failed
    the raises at line 34 expects Closed matching 'open', and it raised 'the library is closed'
test_raises.py::test_other_type raised: Closed: the library is closed
    raised in lend() at test_raises.py:9
test_raises.py::test_after project error: [act-after-piece] line 47 ran after the raises \
at line 45, and a raises or a warns ends the act
7 cases: 2 passed, 2 failed, 1 raised, 2 blocked; 2 project errors
rerun 2 failed, 1 raised, 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a raises whose statement does not raise under a known failure is that known failure" {
  cd "${BATS_TEST_DIRNAME}/expect_raise"

  run -0 --separate-stderr purba test_known.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_known.py::test_known known failure: the shelf raises nothing yet
1 case: 1 known failure
LINES
  [[ -z "${stderr}" ]]
}

@test "an assert that is the one statement of a raises is in the act, even when the raises fails" {
  cd "${BATS_TEST_DIRNAME}/expect_raise"

  run -4 --separate-stderr purba test_assert_in_raises.py

  local act='an assert ran in the act; one test checks one state; check this state in a test'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_assert_in_raises.py::test_assert_in_raises project error: \
[assert-before-expectation] line 21: ${act} of its own
test_assert_in_raises.py::test_suppressed passed
    ⚠ suppressed [assert-before-expectation] line 29: ${act} of its own
      reason: the act checks what lend gives
test_assert_in_raises.py::test_piece_fails project error: \
[assert-before-expectation] line 36: ${act} of its own
3 cases: 1 passed, 2 blocked; 2 project errors; 1 suppressed
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a suppressed assert in a raises leaves each later expectation to a reader" {
  cd "${BATS_TEST_DIRNAME}/expect_raise"

  run -4 --separate-stderr purba test_suppressed_in_raises.py::test_read_alone

  local act='an assert ran in the act; one test checks one state; check this state in a test'
  local after='holds after the expectations before it, and not when read alone'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_suppressed_in_raises.py::test_read_alone project error: \
[readings-differ] assert tick(shelf) == 3 ${after}
    ⚠ suppressed [assert-before-expectation] line 28: ${act} of its own
      reason: the act checks what lend gives
1 case: 1 blocked; 1 project error; 1 suppressed
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a helper that asserts in a suppressed assert of a raises asserts in the act" {
  cd "${BATS_TEST_DIRNAME}/expect_raise"

  run -0 --separate-stderr purba test_suppressed_in_raises.py::test_helper_asserts

  local act='an assert ran in the act; one test checks one state; check this state in a test'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_suppressed_in_raises.py::test_helper_asserts passed
    ⚠ suppressed [assert-before-expectation] line 37: ${act} of its own
      reason: the act checks what lend_checked gives
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "a statement in a raises that replaces a hook and raises is refused at the raises" {
  cd "${BATS_TEST_DIRNAME}/expect_raise"

  run -4 --separate-stderr purba test_hook_in_raises.py

  diff -u - <(printf '%s\n' "${output}") <<LINES
test_hook_in_raises.py::test_hook_in_raises project error: [hook-replaced] line 18 \
replaced sys.unraisablehook, and a test keeps purba's hooks
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

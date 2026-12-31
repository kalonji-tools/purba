#   the decision:
# docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md
#
# An expectation, an assert in the act, and the cleanup of a `with`, whose raise a `with` of the
# test swallowed, in the modules of tests/swallowed_expectation.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0
load held_output.sh

@test "an expectation whose raise a with swallowed fails its case, and shows that raise" {
  cd "${BATS_TEST_DIRNAME}/swallowed_expectation"

  run -1 --separate-stderr purba test_lost.py

  local raised='raised Closed: the library is closed
      raised in lend() at test_lost.py:22'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_lost.py::test_call failed
    assert lend() == "Dune"
      ${raised}
      the with at line 27 swallowed it
test_lost.py::test_operator failed
    assert book == "Dune"
      raised Closed: no equal
      raised in __eq__() at test_lost.py:10
      the with at line 35 swallowed it
test_lost.py::test_not failed
    assert not lend()
      ${raised}
      the with at line 42 swallowed it
test_lost.py::test_all failed
    assert all(book == "Dune" for book in lend())
      ${raised}
      the with at line 49 swallowed it
test_lost.py::test_outer_swallows failed
    assert lend() == "Dune"
      ${raised}
      the with at line 56 swallowed it
test_lost.py::test_two_items failed
    assert lend() == "Dune"
      ${raised}
      the with at line 64 swallowed it
test_lost.py::test_after_one_that_holds failed
    assert lend() == "Dune"
      ${raised}
      the with at line 71 swallowed it
test_lost.py::test_alone failed
    assert lend() == "Dune"
      ${raised}
      the with at line 77 swallowed it
test_lost.py::test_nothing_raises passed
9 cases: 1 passed, 8 failed
rerun 8 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "each expectation that a with swallowed or that did not hold shows in the order of the test" {
  cd "${BATS_TEST_DIRNAME}/swallowed_expectation"

  run -1 --separate-stderr purba test_order.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_order.py::test_between failed
    assert count == 2
      expected  2
      reading   1
    assert lend("Dune") == "Dune"
      raised Closed: no Dune
      raised in lend() at test_order.py:9
      the with at line 14 swallowed it
    assert count == 3
      expected  3
      reading   1
test_order.py::test_nested failed
    assert lend("Dune") == "Dune"
      raised Closed: no Dune
      raised in lend() at test_order.py:9
      the with at line 23 swallowed it
    assert lend("Emma") == "Emma"
      raised Closed: no Emma
      raised in lend() at test_order.py:9
      the with at line 22 swallowed it
2 cases: 2 failed
rerun 2 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a swallowed raise shows Python's suggestion, its notes, and no place in the test itself" {
  cd "${BATS_TEST_DIRNAME}/swallowed_expectation"

  run -1 --separate-stderr purba test_words.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_words.py::test_suggestion failed
    assert cart.due() == 4
      raised AttributeError: 'Cart' object has no attribute 'totl'. Did you mean: 'total'?
      raised in due() at test_words.py:10
      the with at line 21 swallowed it
test_words.py::test_notes failed
    assert closed() == 1
      raised ValueError: closed
      open from 9
      to 17
      raised in closed() at test_words.py:16
      the with at line 28 swallowed it
test_words.py::test_no_place failed
    assert PRICES["coffee"] == 2
      raised KeyError: 'coffee'
      the with at line 35 swallowed it
3 cases: 3 failed
rerun 3 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a known failure whose expectation a with swallowed is that known failure" {
  cd "${BATS_TEST_DIRNAME}/swallowed_expectation"

  run -0 --separate-stderr purba test_known.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_known.py::test_known known failure: the library is closed
1 case: 1 known failure
LINES
  [[ -z "${stderr}" ]]
}

@test "a suppressed [swallowed-raise] lets no expectation pass whose raise the with swallowed" {
  cd "${BATS_TEST_DIRNAME}/swallowed_expectation"

  run -1 --separate-stderr purba test_suppressed.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_suppressed.py::test_suppressed failed
    assert lend() == "Dune"
      raised ValueError: closed
      raised in lend() at test_suppressed.py:5
      the with at line 11 swallowed it
    ⚠ suppressed [swallowed-raise] the with at line 11 swallowed a raise, and line 13 did not run
      reason: the library may be closed
1 case: 1 failed; 1 suppressed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "an assert in the act whose raise a with swallowed is refused, as one that holds is" {
  cd "${BATS_TEST_DIRNAME}/swallowed_expectation"

  run -4 --separate-stderr purba test_act.py

  local act='an assert ran in the act; one test checks one state; check this state in a test of'
  act+=' its own'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_act.py::test_act project error: [assert-before-expectation] line 10: ${act}
test_act.py::test_before_a_second_with project error: [assert-before-expectation] line 18: ${act}
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a raise of a signal handler that a with swallowed before the reading fails its case" {
  cd "${BATS_TEST_DIRNAME}/swallowed_expectation"

  run -1 --separate-stderr purba test_signal.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_signal.py::test_signal failed
    assert books == ["Emma"]
      raised TimeoutError: late
      raised in late() at test_signal.py:7
      the with at line 27 swallowed it
1 case: 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "an expectation whose raise a with swallowed fails its case, whatever it gives alone" {
  cd "${BATS_TEST_DIRNAME}/swallowed_expectation"

  run -1 --separate-stderr purba test_readings.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_readings.py::test_holds_alone failed
    assert shelf.pop() == "Dune"
      raised IndexError: pop from empty list
      the with at line 11 swallowed it
test_readings.py::test_by_replay failed
    assert lend() == "Dune"
      raised ValueError: closed
      raised in lend() at test_readings.py:6
      the with at line 19 swallowed it
2 cases: 2 failed
rerun 2 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "an assert of a helper whose raise a with swallowed is refused, as one that holds is" {
  cd "${BATS_TEST_DIRNAME}/swallowed_expectation"

  run -4 --separate-stderr purba test_reached.py

  local refused='project error: [assert-before-expectation]'
  local act='which ran an assert in the act; one test checks one state; check this state in a test'
  act+=' of its own'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_reached.py::test_helper ${refused} line 16 reaches line 11 of check, ${act}
test_reached.py::test_helper_in_a_piece ${refused} line 23 reaches line 11 of check, ${act}
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "an assert in the act whose raise a with swallowed is refused by its own check alone" {
  cd "${BATS_TEST_DIRNAME}/swallowed_expectation"

  run -4 --separate-stderr purba test_shapes.py

  local refused='project error: [assert-before-expectation]'
  local act='an assert ran in the act; one test checks one state; check this state in a test of'
  act+=' its own'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_shapes.py::test_several_lines ${refused} line 10: ${act}
test_shapes.py::test_before_a_statement ${refused} line 21: ${act}
test_shapes.py::test_suppressed passed
    ⚠ suppressed [assert-before-expectation] line 30: ${act}
      reason: the act checks the library
3 cases: 1 passed, 2 blocked; 2 project errors; 1 suppressed
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a raise swallowed after the verdict, or by a helper inside a reading, leaves the verdict" {
  cd "${BATS_TEST_DIRNAME}/swallowed_expectation"

  run -0 --separate-stderr purba test_kept.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_kept.py::test_after_the_verdict passed
test_kept.py::test_inside_a_reading passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a tuple assert whose raise a with swallowed is no assert in the act" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '[tool.purba]\n' >pyproject.toml
  printf '%s\n' 'from contextlib import suppress' 'def lend():' '    raise ValueError("closed")' \
    'def test_tuple():' '    with suppress(ValueError):' '        assert (lend(), 1)' \
    '    count = 1' '    assert count == 1' >test_tuple.py

  run -0 --separate-stderr purba test_tuple.py

  local folder
  folder=$(pwd -P)
  diff -u - <(printf '%s\n' "${output}") <<LINES
${folder}/test_tuple.py:6: SyntaxWarning: assertion is always true, perhaps remove parentheses?
  assert (lend(), 1)
test_tuple.py::test_tuple passed
1 case: 1 passed
LINES
}

@test "a file that a swallowed raise left open is an unexpected warning of its case" {
  cd "${BATS_TEST_DIRNAME}/swallowed_expectation"

  run -4 --separate-stderr purba test_open.py

  local refused='test_open.py::test_open project error: [unexpected-warning]'
  [[ "${lines[0]}" == "${refused} "*'ResourceWarning: unclosed file'* ]] || false
  diff -u - <(printf '%s\n' "${lines[@]:1}") <<'LINES' || false
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a swallowed raise through a frame that has no line leaves the case" {
  cd "${BATS_TEST_DIRNAME}/swallowed_expectation"

  run -0 --separate-stderr purba test_no_line.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_no_line.py::test_no_line passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a warning of the text of a swallowed raise does not count, as that of any raise" {
  cd "${BATS_TEST_DIRNAME}/swallowed_expectation"

  run -1 --separate-stderr purba test_loud.py

  screen_is <<'LINES'
test_loud.py::test_loud failed
    assert lend() == "Dune"
      raised Loud: closed
      raised in lend() at test_loud.py:12
      the with at line 16 swallowed it
    wrote:
      test_loud.py:7: UserWarning: the text of Loud ran
      test_loud.py:7: UserWarning: the text of Loud ran
1 case: 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a with that swallowed the raise of a cleanup refuses nothing when each line ran" {
  cd "${BATS_TEST_DIRNAME}/swallowed_expectation"

  run -0 --separate-stderr purba test_cleanup_ran.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_cleanup_ran.py::test_the_act passed
test_cleanup_ran.py::test_two_items passed
test_cleanup_ran.py::test_a_with_between passed
test_cleanup_ran.py::test_two_cleanups passed
test_cleanup_ran.py::test_items_on_lines passed
test_cleanup_ran.py::test_raised_again passed
test_cleanup_ran.py::test_one_raise_twice passed
7 cases: 7 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a with that swallowed the raise of a cleanup names the first line that did not run" {
  cd "${BATS_TEST_DIRNAME}/swallowed_expectation"

  run -1 --separate-stderr purba test_cleanup.py

  local refused='project error: [swallowed-raise] the with at line'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_cleanup.py::test_a_line_follows ${refused} 28 swallowed a raise, and line 31 did not run
test_cleanup.py::test_the_body_raised ${refused} 36 swallowed a raise, and line 39 did not run
test_cleanup.py::test_the_second_round ${refused} 46 swallowed a raise, and line 49 did not run
test_cleanup.py::test_the_entry ${refused} 55 swallowed a raise, and line 57 did not run
test_cleanup.py::test_a_branch project error: [second-path] line 65 went one way only, and \
the lines before the first expectation take one path
test_cleanup.py::test_a_raises_that_failed failed
    the raises at line 73 expects KeyError matching 'cleanup', and the statement did not raise it
6 cases: 1 failed, 5 blocked; 5 project errors
rerun 1 failed, 5 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "an expectation shows its own raise, and each raise of a cleanup that replaced it" {
  cd "${BATS_TEST_DIRNAME}/swallowed_expectation"

  local suggestion="'Cart' object has no attribute 'totl'. Did you mean: 'total'?"

  run -1 --separate-stderr purba test_replaced.py

  diff -u - <(printf '%s\n' "${output}") <<LINES
test_replaced.py::test_one_line failed
    assert lend() == "Dune"
      raised ValueError: closed
      raised in lend() at test_replaced.py:58
      the cleanup of the with at line 67 raised AttributeError: ${suggestion}
      raised in __exit__() at test_replaced.py:46
      the cleanup of the with at line 67 raised KeyError: 'cleanup'
      raised inside the generator shelf() at test_replaced.py:10
      the with at line 67 swallowed it
test_replaced.py::test_nested failed
    assert lend() == "Dune"
      raised ValueError: closed
      raised in lend() at test_replaced.py:58
      the cleanup of the with at line 74 raised OSError: full shelf
      empty the shelf
      raised inside the generator noted() at test_replaced.py:20
      the cleanup of the with at line 73 raised KeyError: 'cleanup'
      raised inside the generator shelf() at test_replaced.py:10
      the with at line 72 swallowed it
test_replaced.py::test_no_place failed
    assert lend_unlocked(lock) == "Dune"
      raised ValueError: closed
      raised in lend_unlocked() at test_replaced.py:63
      the cleanup of the with at line 81 raised RuntimeError: release unlocked lock
      the with at line 80 swallowed it
test_replaced.py::test_swallowed_before_the_cleanup failed
    assert lend() == "Dune"
      raised ValueError: closed
      raised in lend() at test_replaced.py:58
      the with at line 88 swallowed it
test_replaced.py::test_two_expectations failed
    assert lend() == "Dune"
      raised ValueError: closed
      raised in lend() at test_replaced.py:58
      the cleanup of the with at line 96 raised OSError: full shelf
      empty the shelf
      raised inside the generator noted() at test_replaced.py:20
      the with at line 95 swallowed it
    assert lend() == "Emma"
      raised ValueError: closed
      raised in lend() at test_replaced.py:58
      the cleanup of the with at line 94 raised KeyError: 'cleanup'
      raised inside the generator shelf() at test_replaced.py:10
      the with at line 93 swallowed it
test_replaced.py::test_a_raise_that_the_cleanup_caught failed
    assert lend() == "Dune"
      raised ValueError: closed
      raised in lend() at test_replaced.py:58
      the cleanup of the with at line 103 raised OSError: full
      raised inside the generator recovers() at test_replaced.py:31
      the with at line 102 swallowed it
test_replaced.py::test_a_cleanup_that_did_not_raise failed
    assert lend() == "Dune"
      raised ValueError: closed
      raised in lend() at test_replaced.py:58
      the cleanup of the with at line 110 raised KeyError: 'cleanup'
      raised inside the generator shelf() at test_replaced.py:10
      the with at line 108 swallowed it
test_replaced.py::test_the_same_raise_again failed
    assert lend() == "Dune"
      raised ValueError: closed
      raised in lend() at test_replaced.py:58
      the cleanup of the with at line 118 raised KeyError: 'cleanup'
      raised inside the generator shelf() at test_replaced.py:10
      the with at line 116 swallowed it
8 cases: 8 failed
rerun 8 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "an assert in the act is refused when a with swallowed the raise that replaced its own" {
  cd "${BATS_TEST_DIRNAME}/swallowed_expectation"

  run -1 --separate-stderr purba test_replaced_act.py

  local act='an assert in the act; one test checks one state; check this state in a test of its own'
  local refused='project error: [assert-before-expectation] line'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_replaced_act.py::test_the_body ${refused} 24: ${act/assert in/assert ran in}
test_replaced_act.py::test_a_helper ${refused} 32 reaches line 17 of check, which ran ${act}
test_replaced_act.py::test_two_cleanups ${refused} 41 reaches line 17 of check, which ran ${act}
test_replaced_act.py::test_no_with_swallowed_it failed
    the cleanup of the with at line 47 raised KeyError: 'cleanup'
4 cases: 1 failed, 3 blocked; 3 project errors
rerun 1 failed, 3 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

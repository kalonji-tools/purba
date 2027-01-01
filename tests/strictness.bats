#   the decision:
# docs/decisions/a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md
#
# One test for each strict check, in the modules of tests/strictness. Its first run
# sends the refused case, and its second run sends the twin, which carries a
# suppression. A refusal with no name, the private name and the helpers have one
# run each. Each run matches the exit code and the whole stdout and stderr.
#
# The environment of the wheel installs purba alone, so `pytest.py` stands in for
# pytest when the twin of foreign-framework loads.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0
load held_output.sh

# Unlocks what a test left, so that bats can remove it.
teardown() {
  chmod -R u+rwx "${BATS_TEST_TMPDIR:?set by bats}"
}

@test "[foreign-decorator] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_foreign_decorator.py

  local refused='[foreign-decorator] the decorator keep is not purba'\''s, and purba cannot see'
  refused+=' what it does'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_foreign_decorator.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_foreign_decorator_suppressed.py

  local twin='    ⚠ suppressed [foreign-decorator] the decorator keep is not purba'\''s, and'
  twin+=' purba cannot see what it does'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_foreign_decorator_suppressed.py::test_suppressed passed
${twin}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[foreign-framework] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_foreign_framework.py

  local refused='[foreign-framework] line 1 imports pytest, and a test module imports no'
  refused+=' other test framework'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_foreign_framework.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_foreign_framework_suppressed.py

  local twin='    ⚠ suppressed [foreign-framework] line 1 imports pytest, and a test'
  twin+=' module imports no other test framework'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_foreign_framework_suppressed.py::test_suppressed passed
${twin}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[name-bound-again] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_name_bound_again.py

  local refused='[name-bound-again] line 5 binds test_refused again, and purba cannot see'
  refused+=' what the name then holds'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_name_bound_again.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_name_bound_again_suppressed.py

  local twin='    ⚠ suppressed [name-bound-again] line 6 binds test_suppressed again, and'
  twin+=' purba cannot see what the name then holds'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_name_bound_again_suppressed.py::test_suppressed passed
${twin}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[not-one-comparison] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_not_one_comparison.py

  local refused='[not-one-comparison] line 3 is not one comparison, and an expectation'
  refused+=' compares a reading by one operator, or reads not x, isinstance(x, T),'
  refused+=' x.startswith(y) or x.endswith(y)'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_not_one_comparison.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_not_one_comparison_suppressed.py

  local twin='    ⚠ suppressed [not-one-comparison] line 4 is not one comparison, and an'
  twin+=' expectation compares a reading by one operator, or reads not x,'
  twin+=' isinstance(x, T), x.startswith(y) or x.endswith(y)'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_not_one_comparison_suppressed.py::test_suppressed passed
${twin}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[computed-expected] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_computed_expected.py

  local literal='and an expected value is a literal'
  local refused="[computed-expected] line 6 compares to the name N, ${literal}"
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_computed_expected.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_computed_expected_suppressed.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_computed_expected_suppressed.py::test_suppressed passed
    ⚠ suppressed [computed-expected] line 7 compares to the name N, ${literal}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[second-path] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_second_path.py

  local refused='[second-path] line 3 went one way only, and the lines before the first'
  refused+=' expectation take one path'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_second_path.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_second_path_suppressed.py

  local twin='    ⚠ suppressed [second-path] line 4 went one way only, and the lines'
  twin+=' before the first expectation take one path'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_second_path_suppressed.py::test_suppressed passed
${twin}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[assert-before-expectation] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_assert_before_expectation.py

  local refused='[assert-before-expectation] line 3: an assert ran in the act; one test'
  refused+=' checks one state; check this state in a test of its own'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_assert_before_expectation.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_assert_before_expectation_suppressed.py

  local twin='an assert ran in the act; one test checks one state; check this state in a'
  twin+=' test of its own'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_assert_before_expectation_suppressed.py::test_suppressed passed
    ⚠ suppressed [assert-before-expectation] line 4: ${twin}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[swallowed-raise] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_swallowed_raise.py

  local refused='[swallowed-raise] the with at line 5 swallowed a raise, and line 7 did not'
  refused+=' run'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_swallowed_raise.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_swallowed_raise_suppressed.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_swallowed_raise_suppressed.py::test_suppressed passed
    ⚠ suppressed [swallowed-raise] the with at line 6 swallowed a raise, and line 8 did not run
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[patched-name] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_patched_name.py

  local refused='[patched-name] line 5 patches os.environ["PURBA_PROBE"], and a stand-in'
  refused+=' enters a test as an argument'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_patched_name.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_patched_name_suppressed.py

  local twin='    ⚠ suppressed [patched-name] line 6 patches os.environ["PURBA_PROBE"],'
  twin+=' and a stand-in enters a test as an argument'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_patched_name_suppressed.py::test_suppressed passed
${twin}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[mock-without-spec] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_mock_without_spec.py

  local refused='[mock-without-spec] line 5 makes a mock with no spec, and a mock has the'
  refused+=' spec of what it stands for'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_mock_without_spec.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_mock_without_spec_suppressed.py

  local twin='    ⚠ suppressed [mock-without-spec] line 6 makes a mock with no spec, and a'
  twin+=' mock has the spec of what it stands for'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_mock_without_spec_suppressed.py::test_suppressed passed
${twin}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[iterator-read] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_iterator_read.py

  local refused='[iterator-read] line 3 reads it, an iterator that one reading empties; make'
  refused+=' it a list in the act'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_iterator_read.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_iterator_read_suppressed.py

  local twin='    ⚠ suppressed [iterator-read] line 4 reads it, an iterator that one'
  twin+=' reading empties; make it a list in the act'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_iterator_read_suppressed.py::test_suppressed passed
${twin}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[type-alone] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_type_alone.py

  local refused='[type-alone] line 13 expects Closed by its type alone; bind except Closed as'
  refused+=' e: and check str(e)'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_type_alone.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_type_alone_suppressed.py

  local twin='    ⚠ suppressed [type-alone] line 14 expects Closed by its type alone; bind'
  twin+=' except Closed as e: and check str(e)'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_type_alone_suppressed.py::test_suppressed passed
${twin}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[default-with-cases] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_default_with_cases.py

  local refused='[default-with-cases] test_refused has cases, so each case names each input:'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  refused+=' drop the default of n, `= 1`'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_default_with_cases.py::test_refused project error: ${refused}
test_default_with_cases.py::test_refused::one blocked: test_refused keeps a default beside its cases
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_default_with_cases_suppressed.py

  local twin='[default-with-cases] test_suppressed has cases, so each case names each input:'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  twin+=' drop the default of n, `= 1`'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_default_with_cases_suppressed.py::test_suppressed::one passed
    ⚠ suppressed ${twin}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[same-inputs] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_same_inputs.py

  local same='again gives the inputs of one (line 9): give it inputs of its own, or remove it'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_same_inputs.py::test_refused::again project error: [same-inputs] ${same}
test_same_inputs.py::test_refused::one passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_same_inputs_suppressed.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_same_inputs_suppressed.py::test_suppressed::one passed
test_same_inputs_suppressed.py::test_suppressed::again passed
    ⚠ suppressed [same-inputs] ${same/line 9/line 10}
      reason: this case shows the departure
2 cases: 2 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[value-by-position] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_value_by_position.py

  local place='one passes 1 input by position: name it: n=…'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_value_by_position.py::test_refused::one project error: [value-by-position] ${place}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_value_by_position_suppressed.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_value_by_position_suppressed.py::test_suppressed::one passed
    ⚠ suppressed [value-by-position] ${place}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[stock-parameter-set] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_stock_parameter_set.py

  local set='[stock-parameter-set] use(Sized, …) sets size, a parameter of the stock Sized'
  local way=': give each value a stock of its own, as a subclass of Sized'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_stock_parameter_set.py::test_refused project error: ${set} (line 18)${way}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_stock_parameter_set_suppressed.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_stock_parameter_set_suppressed.py::test_suppressed passed
    ⚠ suppressed ${set} (line 19)${way}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[act-after-piece] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_act_after_piece.py

  local refused='[act-after-piece] line 16 ran after the raises at line 14, and a raises or a'
  refused+=' warns ends the act'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_act_after_piece.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_act_after_piece_suppressed.py

  local twin='    ⚠ suppressed [act-after-piece] line 17 ran after the raises at line 15, and'
  twin+=' a raises or a warns ends the act'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_act_after_piece_suppressed.py::test_suppressed passed
${twin}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[unexpected-warning] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_unexpected_warning.py

  local refused='[unexpected-warning] line 11 gave UserWarning: the shelf is full'
  refused+=' (test_unexpected_warning.py:5), and a test expects a warning by warns'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_unexpected_warning.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_unexpected_warning_suppressed.py

  local twin='    ⚠ suppressed [unexpected-warning] line 12 gave UserWarning: the shelf is full'
  twin+=' (test_unexpected_warning_suppressed.py:5), and a test expects a warning by warns'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_unexpected_warning_suppressed.py::test_suppressed passed
${twin}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[ignored-exception] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_ignored_exception.py

  local open='RuntimeError: the shelf is open'
  local raised="[ignored-exception] Shelf.__del__ raised ${open}"
  local ignored='of the test, and Python ignored it'
  screen_is <<LINES || false
test_ignored_exception.py::test_refused project error: ${raised} (test_ignored_exception.py:3) \
at line 12 ${ignored}
    wrote:
      Exception ignored …
      ${open}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_ignored_exception_suppressed.py

  screen_is <<LINES || false
test_ignored_exception_suppressed.py::test_suppressed passed
    ⚠ suppressed ${raised} (test_ignored_exception_suppressed.py:3) at line 13 ${ignored}
      reason: this case shows the departure
    wrote:
      Exception ignored …
      ${open}
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

# `N` stands for the pid. `ended` checks that the process whose pid the line
# names is gone. The one that adopts it can take its status a moment later.
@test "[process-left-alive] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"
  ended() {
    local tries
    [[ "${output}" =~ pid\ ([0-9]+) ]] || return 1
    for ((tries = 0; tries < 100; tries++)); do
      kill -0 "${BASH_REMATCH[1]}" 2>/dev/null || return 0
      sleep 0.05
    done
    return 1
  }

  run -4 --separate-stderr purba test_process_left_alive.py

  local refused='[process-left-alive] the case left a process alive (pid N: sleep 20)'
  refused+=', which is ended'
  local shown
  shown=$(sed -E 's/pid [0-9]+/pid N/' <<<"${output}")
  diff -u - <(printf '%s\n' "${shown}") <<LINES || false
test_process_left_alive.py::test_refused passed
test_process_left_alive.py::test_refused project error: ${refused}
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false
  ended || false

  run -0 --separate-stderr purba test_process_left_alive_suppressed.py

  shown=$(sed -E 's/pid [0-9]+/pid N/' <<<"${output}")
  diff -u - <(printf '%s\n' "${shown}") <<LINES || false
test_process_left_alive_suppressed.py::test_suppressed passed
    ⚠ suppressed ${refused}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]] || false
  ended
}

@test "[task-left-pending] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_task_left_pending.py

  local file=test_task_left_pending.py
  local words='started a task of sleep, which was pending when the test returned and is cancelled'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${file}::test_refused passed
${file}::test_refused project error: [task-left-pending] ${file}:5 ${words}
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_task_left_pending_suppressed.py

  file=test_task_left_pending_suppressed.py
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${file}::test_suppressed passed
    ⚠ suppressed [task-left-pending] ${file}:6 ${words}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[task-raised] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_task_raised.py

  local file=test_task_raised.py
  local words='started a task of boom, which raised RuntimeError: no room, and nothing awaited it'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${file}::test_refused passed
${file}::test_refused project error: [task-raised] ${file}:11 ${words}
    raised in boom() at ${file}:7
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_task_raised_suppressed.py

  file=test_task_raised_suppressed.py
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${file}::test_suppressed passed
    ⚠ suppressed [task-raised] ${file}:12 ${words}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

# The refused case leaves a file, so each run starts in a copy.
@test "[file-changed-in-tree] is refused, and a suppression with a reason lets the test pass" {
  cp "${BATS_TEST_DIRNAME}"/strictness/{pyproject.toml,test_file_changed_in_tree*.py} \
    "${BATS_TEST_TMPDIR:?set by bats}"
  cd "${BATS_TEST_TMPDIR}"

  run -4 --separate-stderr purba test_file_changed_in_tree.py

  local refused='[file-changed-in-tree] the case made made.txt: delete it, then write it in a'
  refused+=' temporary directory'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_file_changed_in_tree.py::test_refused passed
test_file_changed_in_tree.py::test_refused project error: ${refused}
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false
  rm made.txt

  run -0 --separate-stderr purba test_file_changed_in_tree_suppressed.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_file_changed_in_tree_suppressed.py::test_suppressed passed
    ⚠ suppressed ${refused}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

# `DIRECTORY` stands for the directory of the case.
@test "[temporary-directory-left] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"
  local folder=${BATS_TEST_TMPDIR:?set by bats} shown user
  user=$(id -u)
  [[ "${user}" != 0 ]] || skip "root removes a file from a locked folder"

  run -4 --separate-stderr env TMPDIR="${folder}" purba test_temporary_directory_left.py

  local refused='[temporary-directory-left] the case left box/key in its temporary directory'
  refused+=' DIRECTORY, and purba cannot remove it: Permission denied; remove it in the act, or'
  refused+=' unlock its folder there'
  shown=$(sed -E "s#${folder}/purba-[A-Za-z0-9]{6}#DIRECTORY#" <<<"${output}")
  diff -u - <(printf '%s\n' "${shown}") <<LINES || false
test_temporary_directory_left.py::test_refused passed
test_temporary_directory_left.py::test_refused project error: ${refused}
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr env TMPDIR="${folder}" \
    purba test_temporary_directory_left_suppressed.py

  shown=$(sed -E "s#${folder}/purba-[A-Za-z0-9]{6}#DIRECTORY#" <<<"${output}")
  diff -u - <(printf '%s\n' "${shown}") <<LINES || false
test_temporary_directory_left_suppressed.py::test_suppressed passed
    ⚠ suppressed ${refused}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[immutable-input] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_immutable_input.py

  local refused='[immutable-input] line 5 reads name, a str that no act can change; read what'
  refused+=' the act made'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_immutable_input.py::test_refused::ann project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_immutable_input_suppressed.py

  local twin='    ⚠ suppressed [immutable-input] line 6 reads name, a str that no act can'
  twin+=' change; read what the act made'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_immutable_input_suppressed.py::test_suppressed::ann passed
${twin}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[piece-in-helper] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_piece_in_helper.py

  local refused='[piece-in-helper] line 10 reaches the raises at line 5 of expect_invalid,'
  refused+=" and a raises or a warns sits in the test's body"
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_piece_in_helper.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_piece_in_helper_suppressed.py

  local twin='    ⚠ suppressed [piece-in-helper] line 11 reaches the raises at line 5 of'
  twin+=" expect_invalid, and a raises or a warns sits in the test's body"
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_piece_in_helper_suppressed.py::test_suppressed passed
${twin}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[piece-holds-two] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_piece_holds_two.py

  local refused='[piece-holds-two] the raises at line 14 holds 2 statements, and a raises or'
  refused+=' a warns holds one statement, the one that raises or warns'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_piece_holds_two.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_piece_holds_two_suppressed.py

  local twin='    ⚠ suppressed [piece-holds-two] the raises at line 15 holds 2 statements, and'
  twin+=' a raises or a warns holds one statement, the one that raises or warns'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_piece_holds_two_suppressed.py::test_suppressed passed
${twin}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[piece-shares-with] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_piece_shares_with.py

  local refused='[piece-shares-with] the raises at line 16 shares its with, and a raises or a'
  refused+=' warns takes a with of its own'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_piece_shares_with.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_piece_shares_with_suppressed.py

  local twin='    ⚠ suppressed [piece-shares-with] the raises at line 17 shares its with, and'
  twin+=' a raises or a warns takes a with of its own'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_piece_shares_with_suppressed.py::test_suppressed passed
${twin}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[tolerance-by-hand] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_tolerance_by_hand.py

  local fix='checks a gap and hides the reading: write total == approx(0.3, abs=1e-9)'
  local refused="[tolerance-by-hand] line 3 ${fix}"
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_tolerance_by_hand.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_tolerance_by_hand_suppressed.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_tolerance_by_hand_suppressed.py::test_suppressed passed
    ⚠ suppressed [tolerance-by-hand] line 4 ${fix}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[piece-arguments] is refused, and a suppression of it cannot help" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_piece_arguments.py

  local refused='[piece-arguments] the raises at line 14 takes a tuple of types, and a raises'
  refused+=' or a warns takes one type, and match= by keyword alone'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_piece_arguments.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_piece_arguments_suppressed.py

  local fault='line 12 suppresses piece-arguments, and a suppression cannot help: purba'
  fault+=' reads no expectation of such a test; [piece-arguments] the raises at line 15'
  fault+=' takes a tuple of types, and a raises or a warns takes one type, and match= by'
  fault+=' keyword alone'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_piece_arguments_suppressed.py::test_suppressed project error: ${fault}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "[no-expectation] is refused, and an outcome cannot stand without it" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_no_expectation.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_no_expectation.py::test_refused project error: [no-expectation] no expectation stated
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_no_expectation_suppressed.py

  local twin='line 1 suppresses no-expectation, and an outcome cannot stand without that'
  twin+=' check'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_no_expectation_suppressed.py::test_suppressed project error: ${twin}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "[readings-differ] is refused, and an outcome cannot stand without it" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_readings_differ.py

  local refused='[readings-differ] assert seen == [1] holds after the expectations before it,'
  refused+=' and not when read alone'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_readings_differ.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_readings_differ_suppressed.py

  local twin='line 4 suppresses readings-differ, and an outcome cannot stand without that'
  twin+=' check'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_readings_differ_suppressed.py::test_suppressed project error: ${twin}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "[not-repeatable] is refused, and a suppression with a reason lets the test pass" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_not_repeatable.py

  local refused='[not-repeatable] assert shelf == ["Emma"] holds, and does not hold when purba'
  refused+=' reads it again: look for a random value, a clock, a race or what the first run left'
  refused+=' behind'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_not_repeatable.py::test_refused passed
test_not_repeatable.py::test_refused project error: ${refused}
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_not_repeatable_suppressed.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_not_repeatable_suppressed.py::test_suppressed passed
    ⚠ suppressed ${refused}
      reason: this case shows the departure
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "[assert-in-reading] is refused, and an outcome cannot stand without it" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_assert_in_reading.py

  local refused='[assert-in-reading] assert check() is True reaches an assert when read'
  refused+=' alone, and only an expectation asserts'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_assert_in_reading.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_assert_in_reading_suppressed.py

  local twin='line 10 suppresses assert-in-reading, and an outcome cannot stand without'
  twin+=' that check'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_assert_in_reading_suppressed.py::test_suppressed project error: ${twin}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "[piece-in-reading] is refused, and an outcome cannot stand without it" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_piece_in_reading.py

  local refused='[piece-in-reading] line 11 reaches the raises at line 5 of refuses inside a'
  refused+=" reading, and a raises or a warns sits in the test's body"
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_piece_in_reading.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_piece_in_reading_suppressed.py

  local twin='line 10 suppresses piece-in-reading, and an outcome cannot stand without'
  twin+=' that check'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_piece_in_reading_suppressed.py::test_suppressed project error: ${twin}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "[hook-replaced] is refused, and an outcome cannot stand without it" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_hook_replaced.py

  local refused='[hook-replaced] line 9 replaced sys.unraisablehook, and a test keeps purba'\''s'
  refused+=' hooks'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_hook_replaced.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_hook_replaced_suppressed.py

  local twin='line 8 suppresses hook-replaced, and an outcome cannot stand without that'
  twin+=' check'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_hook_replaced_suppressed.py::test_suppressed project error: ${twin}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "[no-item] is refused, and an outcome cannot stand without it" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_no_item.py

  local refused='[no-item] line 3 checks each item of xs, and xs holds no item'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_no_item.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_no_item_suppressed.py

  local twin='line 1 suppresses no-item, and an outcome cannot stand without that check'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_no_item_suppressed.py::test_suppressed project error: ${twin}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "[stock-without-fingerprints] is refused, and an outcome cannot stand without it" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_stock_without_fingerprints.py

  local refused='[stock-without-fingerprints] Rows at test_stock_without_fingerprints.py:4'
  refused+=' subclasses Checkpoints and no Fingerprints: add Fingerprints and'
  refused+=' def fingerprint(self, value, /)'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_stock_without_fingerprints.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_stock_without_fingerprints_suppressed.py

  local twin='line 15 suppresses stock-without-fingerprints, and an outcome cannot stand'
  twin+=' without that check'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_stock_without_fingerprints_suppressed.py::test_suppressed project error: ${twin}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "[stock-changed-in-reading] is refused, and an outcome cannot stand without it" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_stock_changed_in_reading.py

  local refused='[stock-changed-in-reading] the stock Rows changed while purba read'
  refused+=' assert rows.pop() == 1; change it in the act, and assert the result'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_stock_changed_in_reading.py::test_refused project error: ${refused}
    before  [1]
    after   []
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_stock_changed_in_reading_suppressed.py

  local twin='line 15 suppresses stock-changed-in-reading, and an outcome cannot stand without that'
  twin+=' check'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_stock_changed_in_reading_suppressed.py::test_suppressed project error: ${twin}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "[stock-left-changed] is refused, and an outcome cannot stand without it" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_stock_left_changed.py

  local refused='[stock-left-changed] Rows after restore at test_stock_left_changed.py:12'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_stock_left_changed.py::test_refused passed
test_stock_left_changed.py::test_refused project error: ${refused}
    expected  []
    reading   [1]
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_stock_left_changed_suppressed.py

  local twin='line 19 suppresses stock-left-changed, and an outcome cannot stand without that'
  twin+=' check'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_stock_left_changed_suppressed.py::test_suppressed project error: ${twin}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

# `PID` stands for the process that `stop` left.
@test "[stock-left-process] is refused, and a suppression of it cannot help" {
  cd "${BATS_TEST_DIRNAME}/strictness"
  local shown

  run -4 --separate-stderr purba test_stock_left_process.py

  local refused='[stock-left-process] Server.stop left sleep alive (pid PID: sleep 60): end it in'
  refused+=' stop'
  shown=$(sed -E 's/pid [0-9]+/pid PID/' <<<"${output}")
  diff -u - <(printf '%s\n' "${shown}") <<LINES || false
test_stock_left_process.py::test_refused passed
test_stock_left_process.py project error: ${refused}
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_stock_left_process_suppressed.py

  local twin='line 21 suppresses stock-left-process, and a suppression cannot help: another'
  twin+=' selection puts its line on another module'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_stock_left_process_suppressed.py::test_suppressed project error: ${twin}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

# `DIRECTORY` stands for the directory of the case.
@test "[temporary-directory-changed-in-reading] is refused, and no outcome stands without it" {
  cd "${BATS_TEST_DIRNAME}/strictness"
  local folder=${BATS_TEST_TMPDIR:?set by bats} shown

  run -4 --separate-stderr env TMPDIR="${folder}" \
    purba test_temporary_directory_changed_in_reading.py

  local refused='[temporary-directory-changed-in-reading] assert drop_the_copy() == "dropped"'
  refused+=' changed the case'\''s temporary directory as purba read it alone, and purba cannot'
  refused+=' put DIRECTORY.first back: No such file or directory; make that change in the act'
  shown=$(sed -E "s#${folder}/purba-[A-Za-z0-9]{6}#DIRECTORY#" <<<"${output}")
  diff -u - <(printf '%s\n' "${shown}") <<LINES || false
test_temporary_directory_changed_in_reading.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_temporary_directory_changed_in_reading_suppressed.py

  local twin='line 12 suppresses temporary-directory-changed-in-reading, and an outcome cannot'
  twin+=' stand without that check'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_temporary_directory_changed_in_reading_suppressed.py::test_suppressed project error: ${twin}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "[warns-in-raises] is refused, and an outcome cannot stand without it" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_warns_in_raises.py

  local refused='[warns-in-raises] the raises at line 17 holds the warns at line 18; put the'
  refused+=' warns outside, around the raises'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_warns_in_raises.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_warns_in_raises_suppressed.py

  local twin='line 15 suppresses warns-in-raises, and an outcome cannot stand without that'
  twin+=' check; [warns-in-raises] the raises at line 18 holds the warns at line 19; put'
  twin+=' the warns outside, around the raises'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_warns_in_raises_suppressed.py::test_suppressed project error: ${twin}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "[def-under-block] is refused, and a suppression of it cannot help" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_def_under_block.py

  local under='[def-under-block] the def sits under'
  local unseen='and purba cannot see whether import binds it'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_def_under_block.py::test_refused project error: ${under} \`if\`, ${unseen}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_def_under_block_suppressed.py

  local fault='line 4 suppresses def-under-block, and a suppression cannot help: purba'
  fault+=' reads no expectation of such a test;'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_def_under_block_suppressed.py::test_suppressed project error: \
${fault} ${under} \`if\`, ${unseen}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "[name-without-def] is refused, and a suppression of it cannot help" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_name_without_def.py

  local refused='[name-without-def] line 5 binds test_refused with no def, and purba cannot'
  refused+=' see what the name holds'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_name_without_def.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_name_without_def_suppressed.py

  local twin='[name-without-def] line 6 binds test_suppressed with no def, and purba'
  twin+=' cannot see what the name holds'
  local fault='line 1 suppresses name-without-def, and a suppression cannot help: purba'
  fault+=' reads no expectation of such a test'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_name_without_def_suppressed.py::test_suppressed project error: ${twin}
test_name_without_def_suppressed.py project error: ${fault}
1 case: 1 blocked; 2 project errors
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "[returned-value] is refused, and a suppression of it cannot help" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_returned_value.py

  local refused='[returned-value] the test returns a value, and purba does not read it'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_returned_value.py::test_refused project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_returned_value_suppressed.py

  local twin='line 1 suppresses returned-value, and a suppression cannot help: purba reads'
  twin+=' no expectation of such a test; [returned-value] the test returns a value,'
  twin+=' and purba does not read it'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_returned_value_suppressed.py::test_suppressed project error: ${twin}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "[case-of-another-module] is refused, and a suppression of it cannot help" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_case_of_another_module.py

  local refused='[case-of-another-module] again (line 10) is a case of test_generator, a test'
  refused+=' of the module test_generator: a case sits in the module of its test, so move it'
  refused+=' beside test_generator'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_case_of_another_module.py project error: ${refused}
test_case_of_another_module.py::test_here passed
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_case_of_another_module_suppressed.py

  local fault='line 5 suppresses case-of-another-module, and a suppression cannot help: purba'
  fault+=' reads no expectation of such a test'
  local id='test_case_of_another_module_suppressed.py'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${id}::test_suppressed project error: ${fault}
${id} project error: ${refused/line 10/line 11}
1 case: 1 blocked; 2 project errors
rerun 1 blocked, 1 project error: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a test that is a generator is refused with no name" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_generator.py

  local line='the test is a generator, and purba does not iterate it'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_generator.py::test_generator project error: ${line}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a parameter with no default is refused with no name" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_param.py

  local line='the parameter x has no default, and purba cannot see which fixture builds it'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_param.py::test_param project error: ${line}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a test in a class is refused with no name" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_class.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_class.py::TestBox::test_method project error: purba cannot call a method of a class
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a case of a fixture is refused with no name, and blocks no test" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_case_of_fixture.py

  local line='mine is a case of fixture, a fixture: a case is of a test, a function named'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  line+=' `test…`; to set an input of the fixture fixture, give it in a case of a test:'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  line+=' `case(test_…, x=use(fixture, key=…))`, or where the test does not name fixture,'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  line+=' `x=use(f, y=use(fixture, key=…))`'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_case_of_fixture.py project error: ${line}
test_case_of_fixture.py::test_here passed
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a case that leaves out an input with no default is refused with no name" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_left_out.py

  local line='few (line 8) gives no b, an input of test_left_out with no default: give b=… in few'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_left_out.py::test_left_out::few project error: ${line}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "an input that a case unpacks by ** is refused with no name" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_unpacked.py

  local line='wide (line 9) unpacks its inputs with **: name each input, as case(test_unpacked,'
  line+=' n=…)'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_unpacked.py::test_unpacked::wide project error: ${line}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a key of a case that the test does not take is refused with no name" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_unknown_key.py

  # One letter allows one edit, so n is near m.
  local line='typo (line 8) gives m, which is no input of test_unknown_key: did you mean n?'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_unknown_key.py::test_unknown_key::typo project error: ${line}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a case with no name of its own is refused with no name, and blocks no test" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_nameless.py

  local line='a case of test_nameless at line 9 has no name, so the run cannot show it: bind'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  line+=' each case to a name of its own, `name = case(test, …)`, once'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_nameless.py project error: ${line}
test_nameless.py::test_nameless passed
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a read of a private name passes, with a line under the test" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -0 --separate-stderr purba test_private.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_private.py::test_private passed
    ⚠ line 5 reads the private name _default_encoder
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a test that checks through a helper is refused" {
  cd "${BATS_TEST_DIRNAME}/strictness"

  run -4 --separate-stderr purba test_helper.py

  local line='[assert-before-expectation] line 17 reaches line 9 of check, which ran an'
  line+=' assert in the act; one test checks one state; check this state in a test of'
  line+=' its own'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_helper.py::test_unittest_helper project error: [no-expectation] no expectation stated
test_helper.py::test_own_helper project error: ${line}
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

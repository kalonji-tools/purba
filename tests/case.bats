#   the decisions, under docs/decisions/:
# a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md
# an-id-spells-a-case-by-the-name-that-binds-it.md
# an-input-may-sit-inside-the-expected-list-tuple-set-or-dict.md
# isinstance-takes-a-class-by-its-name-and-startswith-and-endswith-take-an-expected-value.md
#
# `case(…)` in the modules of tests/case. Each case matches the exit code and
# the whole stdout and stderr.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

@test "a case of each of the three forms runs under the id that its name spells" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -0 --separate-stderr purba test_forms.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_forms.py::test_lend::other passed
test_forms.py::test_lend::few passed
test_forms.py::test_member::deep passed
3 cases: 3 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a query of a test runs each of its cases, and a query of a case runs that case alone" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -0 --separate-stderr purba test_forms.py::test_lend

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_forms.py::test_lend::other passed
test_forms.py::test_lend::few passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_forms.py::test_lend::few

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_forms.py::test_lend::few passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a case that fails goes to .purba/failed.q by its id, and the rerun runs it alone" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -1 --separate-stderr purba test_fail.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_fail.py::test_add::right passed
test_fail.py::test_add::wrong failed
    assert got == want
      expected  3
      reading   2
2 cases: 1 passed, 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -1 --separate-stderr purba @.purba/failed.q

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_fail.py::test_add::wrong failed
    assert got == want
      expected  3
      reading   2
1 case: 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a replay of a case gets the inputs of its own case, and not of the first case" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -1 --separate-stderr purba test_replay.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_replay.py::test_replayed::fine passed
test_replay.py::test_replayed::again failed
    assert got == second
      expected  2
      reading   1
2 cases: 1 passed, 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a key in a typed default sets the parameter of its fixture for the whole case" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -0 --separate-stderr purba test_default.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_default.py::test_lend passed
test_default.py::test_once passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "two use that set one fixture are a project error of the case, and no fixture runs" {
  cd "${BATS_TEST_DIRNAME}/case"
  rm -f called

  run -4 --separate-stderr purba test_twice.py

  local few='test_twice.py::test_lend::few project error: few sets the parameters of stocked'
  few+=' twice, at test_twice.py:11 and test_twice.py:20'
  local solo='test_twice.py::test_solo project error: test_solo sets the parameters of stocked'
  solo+=' twice, at test_twice.py:11 and test_twice.py:23'
  local tail='; the case has one stocked, so keep one use(stocked, …) that sets them'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${few}${tail}
${solo}${tail}
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false
  [[ ! -e called ]]
}

@test "each case with no name of its own gets a line, which blocks no test" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -4 --separate-stderr purba test_unnamed.py

  local tail='has no name, so the run cannot show it: bind each case to a name of its own,'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  tail+=' `name = case(test, …)`, once'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_unnamed.py project error: a case of test_join at line 11 ${tail}
test_unnamed.py project error: a case of test_join at line 12 ${tail}
test_unnamed.py project error: a case of test_join at line 13 ${tail}
test_unnamed.py project error: a case of test_join at line 14 ${tail}
test_unnamed.py project error: a case of test_join at line 15 ${tail}
test_unnamed.py project error: a case of test_join at line 17 ${tail}
test_unnamed.py project error: a case of test_plain at line 31 ${tail}
test_unnamed.py::test_join::named passed
test_unnamed.py::test_plain passed
2 cases: 2 passed; 7 project errors
rerun 7 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "the id of a case holds its name as Python binds it, in NFKC" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -0 --separate-stderr purba test_nfkc.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_nfkc.py::test_join::fix passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a name of a case that import binds to another object is a project error of the case" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -4 --separate-stderr purba test_guard.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_guard.py::test_join::ann project error: ann is no case(…) of test_join
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "each case carries the skip_if and the tag of its test, and a skipped case builds no input" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -0 --separate-stderr purba test_marks.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_marks.py::test_off::one skipped: needs a POSIX pipe
test_marks.py::test_off::two skipped: needs a POSIX pipe
test_marks.py::test_off::built skipped: needs a POSIX pipe
test_marks.py::test_tagged::small passed
test_marks.py::test_tagged::big passed
test_marks.py::test_plain passed
6 cases: 3 passed, 3 skipped
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba 'test_marks.py & tag(slow)'

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_marks.py::test_tagged::small passed
test_marks.py::test_tagged::big passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a case through purba.case, and through a name that the module imports for case, runs" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -0 --separate-stderr purba test_import.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_import.py::test_join::dotted passed
test_import.py::test_join::aliased passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a test with cases that selection refuses gets one line, under the id of the test" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -4 --separate-stderr purba test_refused.py

  local back='test_refused.py::test_back project error: [returned-value] the test returns a value,'
  back+=' and purba does not read it'
  diff -u - <(printf '%s\n' "${output}") <<LINES
${back}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "each case carries the known failure and the suppression of its test" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -1 --separate-stderr purba test_known.py

  local act='    ⚠ suppressed [assert-before-expectation] line 17: an assert ran in the act;'
  act+=' one test checks one state; check this state in a test of its own'
  local reason='      reason: the act checks its own input first'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_known.py::test_add::off known failure: the adder is off by one
test_known.py::test_add::held failed: a known failure passed, so remove its mark
test_known.py::test_act::small passed
${act}
${reason}
test_known.py::test_act::big passed
${act}
${reason}
4 cases: 2 passed, 1 failed, 1 known failure; 2 suppressed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a test whose every case has no name of its own needs a default for each parameter" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -4 --separate-stderr purba test_nameless_only.py

  local bare='test_nameless_only.py::test_bare project error: the parameter word has no default,'
  bare+=' and purba cannot see which fixture builds it'
  local nameless='test_nameless_only.py project error: a case of test_bare at line 11 has no'
  nameless+=' name, so the run cannot show it: bind each case to a name of its own,'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  nameless+=' `name = case(test, …)`, once'
  diff -u - <(printf '%s\n' "${output}") <<LINES
${bare}
${nameless}
1 case: 1 blocked; 2 project errors
rerun 1 blocked, 1 project error: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a key inside a default that a case replaces still sets its fixture" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -0 --separate-stderr purba test_replaced.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_replaced.py::test_lend::kept passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "each case runs in the place of its test, though its case sits below a later test" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -0 --separate-stderr purba test_order.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_order.py::test_a::one passed
test_order.py::test_a::two passed
test_order.py::test_b passed
3 cases: 3 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a test and a fixture share the one value that a case sets, which one call builds" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -0 --separate-stderr purba test_shared.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_shared.py::test_one::few passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "under a suppression of default-with-cases, an input that a case leaves out takes a default" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -0 --separate-stderr purba test_left.py

  local step='    ⚠ suppressed [default-with-cases] test_add has cases, so each case names each'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  step+=' input: drop the default of step, `= 1`; give `step=1` in one (line 12)'
  local k='    ⚠ suppressed [default-with-cases] test_mul has cases, so each case names each'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  k+=' input: drop the default of k, `= 2`'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_left.py::test_add::full passed
test_left.py::test_add::one passed
${step}
      reason: most cases add one
test_left.py::test_mul::double passed
${k}
      reason: the default shows the usual factor
test_left.py::test_mul::triple passed
4 cases: 4 passed; 2 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "a case whose name starts with test runs, and its name gets name-without-def" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -4 --separate-stderr purba test_test_name.py

  local big='test_test_name.py::test_big project error: [name-without-def] line 9 binds test_big'
  big+=' with no def, and purba cannot see what the name holds'
  diff -u - <(printf '%s\n' "${output}") <<LINES
${big}
test_test_name.py::test_join::test_big passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a call of a case that is not purba's makes no case" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -0 --separate-stderr purba test_foreign.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_foreign.py::test_join passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "name() picks each case of a test by the name of the test, and not by the name of a case" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -0 --separate-stderr purba 'test_forms.py & name(lend)'

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_forms.py::test_lend::other passed
test_forms.py::test_lend::few passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]] || false

  run -3 --separate-stderr purba 'test_forms.py & name(few)'

  # Each case gives the name of its test, and a name that ties with itself is one name.
  local refused='purba: invocation error: name(few) names no test;'
  refused+=' the nearest name is test_lend;'
  [[ "${stderr}" == "${refused} "* ]] || false
  [[ -z "${output}" ]]
}

@test "the id of a case that does not exist names the nearest case" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -3 --separate-stderr purba test_forms.py::test_lend::fev

  local refused='purba: invocation error: test_forms.py::test_lend::fev names no test;'
  refused+=' the nearest is test_forms.py::test_lend::few'
  [[ "${stderr}" == "${refused}" ]] || false
  [[ -z "${output}" ]]
}

@test "an input that each case gives sits inside the expected list, tuple, set or dict" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -1 --separate-stderr purba test_inside.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_inside.py::test_list::as_list passed
test_inside.py::test_tuple::as_tuple passed
test_inside.py::test_set::as_set passed
test_inside.py::test_rows::as_key passed
test_inside.py::test_nested::as_nested passed
test_inside.py::test_spread::as_spread passed
test_inside.py::test_left::as_left passed
test_inside.py::test_twice::twice failed
    assert library.rows == {name: 1}
      expected  {'ann': 1}
      reading   {'ann': 2}
8 cases: 7 passed, 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "an input on the left of a comparison shows as the expected value" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -1 --separate-stderr purba test_input_left.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_input_left.py::test_left::left failed
    assert name == got
      expected  'ann'
      reading   'ANN'
1 case: 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a failed isinstance whose type is an input shows the class that the case gives" {
  cd "${BATS_TEST_DIRNAME}/case"

  run -1 --separate-stderr purba test_type.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_type.py::test_kind::count passed
test_type.py::test_kind::total failed
    assert isinstance(order.total, kind)
      expected  an instance of Order
      reading   3 (int)
2 cases: 1 passed, 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

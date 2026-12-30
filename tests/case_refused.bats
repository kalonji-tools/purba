#   the decisions, under docs/decisions/:
# a-case-sits-in-the-module-of-its-test.md
# a-test-with-cases-has-no-default-and-no-duplicate-case.md
# a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md
# a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md
# an-input-may-sit-inside-the-expected-list-tuple-set-or-dict.md
# isinstance-takes-a-class-by-its-name-and-startswith-and-endswith-take-an-expected-value.md
#
# What selection refuses of a `case(…)`, in the modules of tests/case_refused.
# Each case matches the exit code and the whole stdout and stderr.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

@test "a case of a test of another module, or of a fixture, is a project error of its module" {
  cd "${BATS_TEST_DIRNAME}/case_refused"

  # PYTHONPATH lets test_more.py import test_fmt.py, which sits beside it.
  run -4 --separate-stderr env PYTHONPATH=. purba test_more.py

  local unbound='project error: [name-without-def] line'
  local held='with no def, and purba cannot see what the name holds'
  local move='a case sits in the module of its test, so move it beside'
  local other='test_more.py project error: [case-of-another-module]'
  local fmt="a test of the module test_fmt: ${move} test_format"
  # @ stands for the name of the fixture.
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  local fixture='a fixture: a case is of a test, a function named `test…`; to set an input of'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  fixture+=' the fixture @, give it in a case of a test: `case(test_…, x=use(@, key=…))`, or'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  fixture+=' where the test does not name @, `x=use(f, y=use(@, key=…))`'
  local nameless='has no name, so the run cannot show it: bind each case to a name of its own,'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  nameless+=' `name = case(test, …)`, once'
  local strays
  strays=$(
    cat <<LINES
${other} again (line 19) is a case of test_format, ${fmt}
${other} dotted (line 20) is a case of test_format, ${fmt}
${other} aliased (line 21) is a case of test_format, ${fmt}
${other} plain (line 22) is a case of test_format, ${fmt}
${other} bound (line 23) is a case of test_alias: ${move} test_alias
test_more.py project error: writer_case is a case of writer, ${fixture//@/writer}
test_more.py project error: lam is a case of lambda: None, ${fixture//@/lambda: None}
test_more.py project error: a case of fmt at line 27 ${nameless}
test_more.py project error: a case of writer at line 28 ${nameless}
${other} boxed (line 31) is a case of test_format: ${move} test_format
${other} split (line 34) is a case of test_format, ${fmt}
LINES
  )
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_more.py::test_format ${unbound} 4 binds test_format ${held}
test_more.py::test_alias ${unbound} 17 binds test_alias ${held}
${strays}
test_more.py::test_here passed
3 cases: 1 passed, 2 blocked; 13 project errors
rerun 2 blocked, 11 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr env PYTHONPATH=. purba test_more.py::test_here

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${strays}
test_more.py::test_here passed
1 case: 1 passed; 11 project errors
rerun 11 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  # A run that parses both modules still gives test_format no case.
  run -4 --separate-stderr env PYTHONPATH=. purba 'test_more.py | test_fmt.py'

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_more.py::test_format ${unbound} 4 binds test_format ${held}
test_more.py::test_alias ${unbound} 17 binds test_alias ${held}
${strays}
test_fmt.py::test_format passed
test_more.py::test_here passed
4 cases: 2 passed, 2 blocked; 13 project errors
rerun 2 blocked, 11 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_fmt.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_fmt.py::test_format passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a suppression of case-of-another-module is a fault, since a suppression cannot help" {
  cd "${BATS_TEST_DIRNAME}/case_refused"

  run -4 --separate-stderr purba test_held.py

  local held='test_held.py::test_one project error: line 1 suppresses case-of-another-module,'
  held+=' and a suppression cannot help: purba reads no expectation of such a test'
  diff -u - <(printf '%s\n' "${output}") <<LINES
${held}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a test with cases that keeps a default is refused, and each picked case is blocked" {
  cd "${BATS_TEST_DIRNAME}/case_refused"

  run -4 --separate-stderr purba test_kept.py

  local kept='test_kept.py::test_format project error: [default-with-cases] test_format has'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  kept+=' cases, so each case names each input: drop the default of out, `= use(writer)`;'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  kept+=' give `out=use(writer)` in bare (line 14); drop the default of n, `= 2`; give `n=2`'
  kept+=' in plain (line 13), bare (line 14)'
  local blocked='blocked: test_format keeps a default beside its cases'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${kept}
test_kept.py::test_format::plain ${blocked}
test_kept.py::test_format::bare ${blocked}
test_kept.py::test_format::odd ${blocked}
3 cases: 3 blocked; 1 project error
rerun 3 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_kept.py::test_format::bare

  diff -u - <(printf '%s\n' "${output}") <<LINES
${kept}
test_kept.py::test_format::bare ${blocked}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a case that leaves out an input, passes one by position, unpacks, or names a wrong key" {
  cd "${BATS_TEST_DIRNAME}/case_refused"

  run -4 --separate-stderr purba test_cannot.py

  local each='name each input, as case(test_lend, member=…, library=…)'
  local few='test_cannot.py::test_lend::few project error: few (line 12) gives no library, an'
  few+=' input of test_lend with no default: give library=… in few'
  local typo='test_cannot.py::test_lend::typo project error: typo (line 17) gives no member, an'
  typo+=' input of test_lend with no default: give member=… in typo; typo (line 17) gives'
  typo+=' membr, which is no input of test_lend: did you mean member?'
  local loose='test_cannot.py::test_kw::loose project error: loose (line 26) gives more, which'
  loose+=' is no input of test_kw: test_kw takes n'
  local pos='[value-by-position] pos passes 2 inputs by position: name each:'
  pos+=' member=…, library=…'
  local wrapped='test_cannot.py::test_lend::wrapped project error: wrapped (line 31) gives no'
  wrapped+=' library, an input of test_lend with no default: give library=… in wrapped; wrapped'
  wrapped+=' (line 31) gives shelf, which is no input of test_lend: test_lend takes member, library'
  local given='test_cannot.py::test_lend::given project error: given (line 42) gives membr,'
  given+=' which is no input of test_lend: did you mean member?'
  local none='gives x, which is no input of'
  local to_none='add each input to test_none, or drop'
  diff -u - <(printf '%s\n' "${output}") <<LINES
${few}
test_cannot.py::test_lend::pos project error: ${pos}
test_cannot.py::test_lend::one project error: [value-by-position] one passes 1 input by \
position: name it: member=…
test_cannot.py::test_lend::wide project error: wide (line 15) unpacks its inputs with **: ${each}
test_cannot.py::test_lend::star project error: star (line 16) unpacks its inputs with *: ${each}
${typo}
${loose}
test_cannot.py::test_lend::extra project error: [value-by-position] extra passes 3 inputs by \
position: name each: member=…, library=…
${wrapped}
test_cannot.py::test_lend::spread project error: spread (line 37) unpacks its inputs with **: \
${each}
${given}
test_cannot.py::test_none::nothing project error: nothing (line 55) ${none} test_none: add the \
input x to test_none, or drop x from nothing
test_cannot.py::test_rest::rest project error: rest (line 56) ${none} test_rest: add the input x \
to test_rest, or drop x from rest; **extra takes no key of a case
test_cannot.py::test_none::unpacked project error: unpacked (line 71) unpacks its inputs with **: \
${to_none} **table from unpacked
test_cannot.py::test_none::starred project error: starred (line 72) unpacks its inputs with *: \
${to_none} *values from starred
test_cannot.py::test_none::mixed project error: mixed (line 73) unpacks its inputs with * and **: \
${to_none} *values and **table from mixed
test_cannot.py::test_rest::rest_unpacked project error: rest_unpacked (line 74) unpacks its inputs \
with **: add each input to test_rest, or drop **table from rest_unpacked; **extra takes no key of \
a case
test_cannot.py::test_args::args_starred project error: args_starred (line 75) unpacks its inputs \
with *: add each input to test_args, or drop *values from args_starred; *args takes no key of a case
test_cannot.py::test_both::both_unpacked project error: both_unpacked (line 76) unpacks its inputs \
with **: add each input to test_both, or drop **table from both_unpacked; **extra takes no key of \
a case
test_cannot.py::test_both::both_starred project error: both_starred (line 77) unpacks its inputs \
with *: add each input to test_both, or drop *values from both_starred; **extra takes no key of a \
case
test_cannot.py::test_kw::kw_unpacked project error: kw_unpacked (line 78) unpacks its inputs with \
**: name each input, as case(test_kw, n=…)
test_cannot.py::test_none::literal project error: literal (line 79) unpacks its inputs with **: \
${to_none} **{ "x": 1, "y": 2, } from literal
test_cannot.py::test_none::twice project error: twice (line 87) unpacks its inputs with **: \
${to_none} **table and **more from twice
test_cannot.py::test_args::args_key project error: args_key (line 88) ${none} test_args: add the \
input x to test_args, or drop x from args_key; *args takes no key of a case
test_cannot.py::test_both::both_key project error: both_key (line 89) ${none} test_both: add the \
input x to test_both, or drop x from both_key; **extra takes no key of a case
test_cannot.py::test_rest::two_keys project error: two_keys (line 90) ${none} test_rest: add the \
input x to test_rest, or drop x from two_keys; **extra takes no key of a case; two_keys (line 90) \
gives y, which is no input of test_rest: add the input y to test_rest, or drop y from two_keys; \
**extra takes no key of a case
test_cannot.py::test_args::star_key project error: star_key (line 91) unpacks its inputs with *: \
add each input to test_args, or drop *values from star_key; *args takes no key of a case; star_key \
(line 91) ${none} test_args: add the input x to test_args, or drop x from star_key; *args takes no \
key of a case
test_cannot.py::test_lend::good passed
28 cases: 1 passed, 27 blocked; 27 project errors
rerun 27 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "under a suppression of value-by-position, each case runs with its values by position" {
  cd "${BATS_TEST_DIRNAME}/case_refused"

  run -0 --separate-stderr purba test_by_place.py

  # One check of one test gives one warning, under the first case that breaks it.
  local warning='    ⚠ suppressed [value-by-position] pos passes 2 inputs by position: name each:'
  warning+=' n=…, want=…; mixed passes 1 input by position: name it: n=…; both passes 1 input'
  warning+=' by position: name it: n=…'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_by_place.py::test_add::pos passed
${warning}
      reason: the table reads in the order of the inputs
test_by_place.py::test_add::mixed passed
test_by_place.py::test_add::both passed
3 cases: 3 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "the later of two cases whose inputs have one syntax tree is refused, and the earlier runs" {
  cd "${BATS_TEST_DIRNAME}/case_refused"

  run -4 --separate-stderr purba test_same.py

  local same='gives the inputs of first (line 9): give it inputs of its own, or remove it'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_same.py::test_add::again project error: [same-inputs] again ${same}
test_same.py::test_add::spaced project error: [same-inputs] spaced ${same}
test_same.py::test_add::pos project error: [same-inputs] pos ${same}; [value-by-position] pos \
passes 1 input by position: name it: n=…
test_same.py::test_add::first passed
test_same.py::test_add::other passed
test_same.py::test_add::two passed
6 cases: 3 passed, 3 blocked; 3 project errors
rerun 3 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "under a suppression of same-inputs, each case runs, and one warning holds each later case" {
  cd "${BATS_TEST_DIRNAME}/case_refused"

  run -0 --separate-stderr purba test_same_kept.py

  local same='gives the inputs of first (line 10): give it inputs of its own, or remove it'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_same_kept.py::test_add::first passed
test_same_kept.py::test_add::again passed
    ⚠ suppressed [same-inputs] again ${same}; third ${same}
      reason: each copy runs on its own
test_same_kept.py::test_add::third passed
3 cases: 3 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "computed-expected judges the value that each case gives to a compared input" {
  cd "${BATS_TEST_DIRNAME}/case_refused"

  run -4 --separate-stderr purba test_expected.py

  local literal='and an expected value is a literal'
  local id='test_expected.py::test_add'
  local left='    ⚠ suppressed [default-with-cases] test_sub has cases, so each case names each'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  left+=' input: drop the default of want, `= use(two)`; give `want=use(two)` in left (line 27)'
  diff -u - <(printf '%s\n' "${output}") <<LINES
${id}::counted project error: [computed-expected] counted gives want the value len("ab") \
(line 16), ${literal}
${id}::named project error: [computed-expected] named gives want the value TWO (line 17), \
${literal}
${id}::built project error: [computed-expected] built gives want the value use(two) \
(line 18), ${literal}
test_expected.py::test_sub::left project error: [computed-expected] line 24 compares to the \
input want, ${literal}
${left}
      reason: the default shows the usual want
${id}::mixed project error: [value-by-position] mixed passes 1 input by position: name it: \
n=…; [computed-expected] mixed gives want the value len("abc") (line 37), ${literal}
${id}::summed passed
test_expected.py::test_len::length passed
    ⚠ suppressed [computed-expected] length gives want the value len("ab") (line 36), ${literal}
      reason: the length is what the reader checks
7 cases: 2 passed, 5 blocked; 5 project errors; 2 suppressed
rerun 5 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a suppression of a check of a case that no case breaks is a project error" {
  cd "${BATS_TEST_DIRNAME}/case_refused"

  run -4 --separate-stderr purba test_unused.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_unused.py::test_add::one passed
test_unused.py::test_add::two passed
test_unused.py::test_sub::low passed
test_unused.py::test_mul::double passed
test_unused.py project error: line 4 suppresses same-inputs, which test_add does not break
test_unused.py project error: line 14 suppresses value-by-position, which test_sub does not break
test_unused.py project error: line 23 suppresses default-with-cases, which test_mul does not break
4 cases: 4 passed; 3 project errors
rerun 3 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a suppression of a check of a case stays unjudged where a kept default blocks each case" {
  cd "${BATS_TEST_DIRNAME}/case_refused"

  run -4 --separate-stderr purba test_hidden.py

  local kept='test_hidden.py::test_add project error: [default-with-cases] test_add has cases,'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  kept+=' so each case names each input: drop the default of want, `= 2`'
  diff -u - <(printf '%s\n' "${output}") <<LINES
${kept}
test_hidden.py::test_add::one blocked: test_add keeps a default beside its cases
test_hidden.py::test_add::again blocked: test_add keeps a default beside its cases
2 cases: 2 blocked; 1 project error
rerun 2 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a check that a test and its cases break gives one warning, under the first case" {
  cd "${BATS_TEST_DIRNAME}/case_refused"

  run -0 --separate-stderr purba test_one_warning.py

  local literal='and an expected value is a literal'
  local warning="    ⚠ suppressed [computed-expected] line 8 computes len(\"x\"), ${literal};"
  warning+=" first gives want the value len(\"ab\") (line 11), ${literal};"
  warning+=" second gives want the value len(\"abc\") (line 12), ${literal}"
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_one_warning.py::test_add::first passed
${warning}
      reason: the lengths are what the reader checks
test_one_warning.py::test_add::second passed
2 cases: 2 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "computed-expected judges each case's value of an input inside the expected list" {
  cd "${BATS_TEST_DIRNAME}/case_refused"

  run -4 --separate-stderr purba test_inside.py

  local literal='and an expected value is a literal'
  local left='    ⚠ suppressed [default-with-cases] test_rows has cases, so each case names each'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  left+=' input: drop the default of name, `= "ann"`; give `name="ann"` in left (line 18)'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_inside.py::test_join::upper project error: [computed-expected] upper gives name the value \
"ann".upper() (line 9), ${literal}
test_inside.py::test_rows::left project error: [computed-expected] line 15 compares to the \
input name, ${literal}
${left}
      reason: the default shows the usual name
2 cases: 2 blocked; 2 project errors; 1 suppressed
rerun 2 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "computed-expected judges each case's class of an isinstance and argument of a startswith" {
  cd "${BATS_TEST_DIRNAME}/case_refused"

  run -4 --separate-stderr purba test_type.py

  local literal='and an expected value is a literal'
  local by_name='and isinstance takes a class by its name'
  local left='    ⚠ suppressed [default-with-cases] test_left_out has cases, so each case names'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  left+=' each input: drop the default of kind, `= int`; give `kind=int` in left (line 28)'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_type.py::test_kind::computed project error: [computed-expected] computed gives kind the \
value type(3) (line 9), ${by_name}
test_type.py::test_kind::tupled project error: [computed-expected] tupled gives kind the value \
(int, str) (line 10), ${by_name}
test_type.py::test_prefix::upper project error: [computed-expected] upper gives prefix the \
value "ann".upper() (line 19), ${literal}
test_type.py::test_left_out::left project error: [computed-expected] line 25 compares to the \
input kind, ${by_name}
${left}
      reason: the default shows the usual class
test_type.py::test_kind::named passed
5 cases: 1 passed, 4 blocked; 4 project errors; 1 suppressed
rerun 4 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a key of a case as near two or more inputs names each, in the order of the test's inputs" {
  cd "${BATS_TEST_DIRNAME}/case_refused"

  run -4 --separate-stderr purba test_tied.py

  local line='test_tied.py::test_tied::tied project error: tied (line 8) gives user4, which is'
  line+=' no input of test_tied: did you mean user2, user3 or user1?'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${line}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

#   the decision:
# docs/decisions/a-test-carries-only-purbas-own-decorators.md
#
# `@purba.skip_if(condition, "reason")`, the first piece of the kit, in the
# modules of tests/skip_if. Each case matches the exit code and the whole
# stdout and stderr.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

# purba runs only on Linux and macOS, so `os.name == "posix"` holds in each
# module, and selection reads no literal in it.

@test "a condition that holds skips the case, and a run whose every case was skipped exits 2" {
  cd "${BATS_TEST_DIRNAME}/skip_if"

  run -2 --separate-stderr purba test_skip.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_skip.py::test_pipe skipped: needs a POSIX pipe
1 case: 1 skipped
LINES
  [[ -z "${stderr}" ]]
}

@test "a condition that does not hold runs the case, through either form of the name" {
  cd "${BATS_TEST_DIRNAME}/skip_if"

  run -0 --separate-stderr purba test_both.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_both.py::test_pipe skipped: needs a POSIX pipe
test_both.py::test_path passed
2 cases: 1 passed, 1 skipped
LINES
  [[ -z "${stderr}" ]]
}

@test "a condition that is a literal is a project error, and the other tests run" {
  cd "${BATS_TEST_DIRNAME}/skip_if"

  run -4 --separate-stderr purba test_literal.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_literal.py::test_off project error: the condition of skip_if is a literal
test_literal.py::test_add passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "of two skips, the top one whose condition holds gives its reason" {
  cd "${BATS_TEST_DIRNAME}/skip_if"

  run -2 --separate-stderr purba test_twice.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_twice.py::test_both_hold skipped: the top one
test_twice.py::test_bottom_holds skipped: the bottom one
2 cases: 2 skipped
LINES
  [[ -z "${stderr}" ]]
}

@test "a reason that is no str fails the load, and blocks each test of the module" {
  cd "${BATS_TEST_DIRNAME}/skip_if"

  run -4 --separate-stderr purba test_reason_none.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_reason_none.py project error: TypeError: the reason of skip_if is a NoneType, not a str
    at test_reason_none.py:6
test_reason_none.py::test_pipe blocked: test_reason_none.py did not load
test_reason_none.py::test_add blocked: test_reason_none.py did not load
2 cases: 2 blocked; 1 project error
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a reason that is empty, or only white space, fails the load" {
  local module
  cd "${BATS_TEST_DIRNAME}/skip_if"

  for module in test_reason_empty.py test_reason_blank.py; do
    run -4 --separate-stderr purba "${module}"

    diff -u - <(printf '%s\n' "${output}") <<LINES
${module} project error: ValueError: the reason of skip_if is empty
    at ${module}:6
${module}::test_pipe blocked: ${module} did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
    [[ -z "${stderr}" ]] || false
  done
}

@test "a condition that is no bool fails the load" {
  cd "${BATS_TEST_DIRNAME}/skip_if"

  run -4 --separate-stderr purba test_condition_none.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_condition_none.py project error: TypeError: the condition of skip_if is a NoneType, not a bool
    at test_condition_none.py:6
test_condition_none.py::test_pipe blocked: test_condition_none.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a condition that raises fails the load, and blocks each test of the module" {
  cd "${BATS_TEST_DIRNAME}/skip_if"

  run -4 --separate-stderr purba test_condition_raises.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_condition_raises.py project error: ZeroDivisionError: division by zero
    at test_condition_raises.py:6
test_condition_raises.py::test_pipe blocked: test_condition_raises.py did not load
test_condition_raises.py::test_add blocked: test_condition_raises.py did not load
2 cases: 2 blocked; 1 project error
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "each refused value names its type, and a reason by keyword fails the load" {
  local module
  cd "${BATS_TEST_DIRNAME}/skip_if"

  for module in test_reason_int.py test_condition_str.py test_reason_keyword.py; do
    run -4 --separate-stderr purba "${module}"

    [[ -z "${stderr}" ]] || false
    # The two lines of the module, that of its test, and the three at the end.
    [[ "${#lines[@]}" == 6 ]] || false
    [[ "${lines[1]}" == "    at ${module}:"[46] ]] || false
    [[ "${lines[2]}" == "${module}::test_pipe blocked: ${module} did not load" ]] || false
  done
  run -4 --separate-stderr purba test_reason_int.py
  [[ "${output}" == *'TypeError: the reason of skip_if is an int, not a str'* ]] || false
  run -4 --separate-stderr purba test_condition_str.py
  [[ "${output}" == *'TypeError: the condition of skip_if is a str, not a bool'* ]] || false
  run -4 --separate-stderr purba test_reason_keyword.py
  [[ "${output}" == *"project error: TypeError: skip_if() got some positional-only"* ]]
}

@test "outside a run, skip_if returns the test it takes, and the test runs" {
  local same
  same=$'from purba import skip_if\n\n\ndef test_pipe():\n    return 7\n\n\n'
  same+=$'assert skip_if(True, "off")(test_pipe) is test_pipe, "it returns the test"\n'
  same+=$'assert test_pipe() == 7, "the test runs"'
  cd "${BATS_TEST_DIRNAME:?}" || return

  run -0 --separate-stderr python -c "${same}"

  [[ -z "${output}" && -z "${stderr}" ]]
}

@test "a type checker reads the stub of skip_if from the installed wheel" {
  local purelib
  # ty 0.0.113 finds no site-packages in a free-threaded Python that is no
  # venv. ty reads an empty venv instead, and finds purba on the search path.
  purelib=$(python -c 'import sysconfig; print(sysconfig.get_path("purelib"))')
  cd "${BATS_TEST_TMPDIR:?set by bats}" || return
  python -m venv empty
  printf '%s\n' 'import os' '' 'import purba' 'from purba import skip_if' '' '' \
    '@purba.skip_if(os.name == "posix", "needs a POSIX pipe")' \
    '@skip_if(os.name != "posix", "needs a POSIX path")' \
    'def test_pipe() -> None:' '    pass' '' '' 'test_pipe()' >good.py
  printf '%s\n' 'import purba' '' 'purba.skip_if(1, "off")' \
    'purba.skip_if(True, reason="off")' '' '' '@purba.skip_if(True, "off")' \
    'def helper() -> int:' '    return 1' '' '' 'text: str = helper()' >bad.py

  run -0 ty check --python empty --extra-search-path "${purelib}" good.py
  run -1 ty check --python empty --extra-search-path "${purelib}" bad.py

  [[ "${output}" == *'error[invalid-argument-type]'* ]] || false
  [[ "${output}" == *'error[positional-only-parameter-as-kwarg]'* ]] || false
  [[ "${output}" == *'error[invalid-assignment]'* ]]
}

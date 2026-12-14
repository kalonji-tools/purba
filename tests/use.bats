#   the decision:
# docs/decisions/a-test-names-the-fixture-of-each-input.md
#
# `use(fixture)` in a typed default, in the modules of tests/use. Each case
# matches the exit code and the whole stdout and stderr.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

@test "a test gets the value of each fixture it names, one value for each fixture in a case" {
  cd "${BATS_TEST_DIRNAME}/use"

  run -0 --separate-stderr purba test_inputs.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_inputs.py::test_copy passed
test_inputs.py::test_shared passed
test_inputs.py::test_twice passed
test_inputs.py::test_once passed
test_inputs.py::test_by_place passed
test_inputs.py::test_places passed
test_inputs.py::test_fixture_by_place passed
test_inputs.py::test_by_key passed
test_inputs.py::test_loose passed
9 cases: 9 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a replay builds the inputs of its test again" {
  cd "${BATS_TEST_DIRNAME}/use"

  run -1 --separate-stderr purba test_replay.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_replay.py::test_replayed failed
    assert got == 2
      expected  2
      reading   1
1 case: 1 failed
rerun 1 failed: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a fixture that raises is a project error of its case that names the fixture" {
  cd "${BATS_TEST_DIRNAME}/use"

  run -4 --separate-stderr purba test_raise.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_raise.py::test_join project error: db raised ConnectionError: no
test_raise.py::test_other passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]] || false
  [[ ! -e called ]]
}

@test "a KeyboardInterrupt that a fixture raises with no signal is a project error of its case" {
  cd "${BATS_TEST_DIRNAME}/use"

  run -4 --separate-stderr purba test_bare.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_bare.py::test_stopped project error: stop raised KeyboardInterrupt:
test_bare.py::test_other passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a parameter of a fixture with no default is a project error, and no fixture runs" {
  cd "${BATS_TEST_DIRNAME}/use"

  run -4 --separate-stderr purba test_no_default.py

  local words='has no default, and purba cannot see which fixture builds it'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_no_default.py::test_join project error: the parameter url of db ${words}
test_no_default.py::test_keyed project error: the parameter url of keyed ${words}
test_no_default.py::test_other passed
3 cases: 1 passed, 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a cycle of fixtures is a project error that names each fixture of the cycle" {
  cd "${BATS_TEST_DIRNAME}/use"

  run -4 --separate-stderr purba test_cycle.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_cycle.py::test_join project error: a cycle of fixtures: db → pool → db
test_cycle.py::test_lead_in project error: a cycle of fixtures: db → pool → db
test_cycle.py::test_self project error: a cycle of fixtures: me → me
test_cycle.py::test_other passed
4 cases: 1 passed, 3 blocked; 3 project errors
rerun 3 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a use of an object that is not callable is a project error with CPython's TypeError" {
  cd "${BATS_TEST_DIRNAME}/use"

  run -4 --separate-stderr purba test_not_callable.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_not_callable.py::test_join project error: TypeError: 'int' object is not callable
test_not_callable.py::test_other passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a case that skip_if switched off builds no input" {
  cd "${BATS_TEST_DIRNAME}/use"

  run -2 --separate-stderr purba test_skip.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_skip.py::test_join skipped: needs no database
1 case: 1 skipped
LINES
  [[ -z "${stderr}" ]]
}

@test "a use in the body of a test gives no value, and fixtures builds nothing for it" {
  cd "${BATS_TEST_DIRNAME}/use"

  run -0 --separate-stderr purba test_body.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_body.py::test_body passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "outside a run, use calls no fixture, and takes the fixture by place alone" {
  local code
  code=$'from purba import use\n\n\ndef db():\n    raise ConnectionError("no")\n\n\n'
  code+=$'use(db)\ntry:\n    use(fixture=db)\nexcept TypeError:\n    pass\n'
  code+=$'else:\n    raise SystemExit("use took the fixture by its key")'
  cd "${BATS_TEST_DIRNAME:?}" || return

  run -0 --separate-stderr python -c "${code}"

  [[ -z "${output}" && -z "${stderr}" ]]
}

@test "a type checker reads the stub of use from the installed wheel" {
  local purelib
  # As in tests/skip_if.bats, ty reads an empty venv, and finds purba on the search path.
  purelib=$(python -c 'import sysconfig; print(sysconfig.get_path("purelib"))')
  cd "${BATS_TEST_TMPDIR:?set by bats}" || return
  python -m venv empty
  printf '%s\n' 'from purba import use' '' '' 'def one() -> int:' '    return 1' '' '' \
    'def test_one(n: int = use(one)) -> None:' '    pass' >good.py
  printf '%s\n' 'from purba import use' '' '' 'def one() -> int:' '    return 1' '' '' \
    'def test_one(n: str = use(one)) -> None:' '    pass' '' '' 'use(fixture=one)' >bad.py

  run -0 ty check --python empty --extra-search-path "${purelib}" good.py
  run -1 ty check --python empty --extra-search-path "${purelib}" bad.py

  [[ "${output}" == *'error[invalid-parameter-default]'* ]] || false
  [[ "${output}" == *'error[no-matching-overload]'* ]]
}

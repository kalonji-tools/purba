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
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a fixture that raises only in a replay gives the line of a fixture that raises" {
  mkdir "${BATS_TEST_TMPDIR:?set by bats}/run"
  cp "${BATS_TEST_DIRNAME}"/use/{pyproject.toml,test_replay_raise.py} "${BATS_TEST_TMPDIR}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return

  run -4 --separate-stderr purba test_replay_raise.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_replay_raise.py::test_replayed project error: flaky raised ConnectionError: only in the replay
    as purba ran the test again, for assert got == 2 alone
    raised in flaky() at test_replay_raise.py:10
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false
  [[ -e ../built ]]
}

@test "a KeyboardInterrupt that a fixture raises with no signal only in a replay is its raise" {
  mkdir "${BATS_TEST_TMPDIR:?set by bats}/run"
  cp "${BATS_TEST_DIRNAME}"/use/{pyproject.toml,test_replay_bare.py} "${BATS_TEST_TMPDIR}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return

  run -4 --separate-stderr purba test_replay_bare.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_replay_bare.py::test_replayed project error: stop raised KeyboardInterrupt:
    as purba ran the test again, for assert got == 2 alone
    raised in stop() at test_replay_bare.py:10
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false
  [[ -e ../built ]]
}

@test "a fixture that gives a coroutine only in a replay gives the refusal of a coroutine" {
  mkdir "${BATS_TEST_TMPDIR:?set by bats}/run"
  cp "${BATS_TEST_DIRNAME}"/use/{pyproject.toml,test_replay_coroutine.py} "${BATS_TEST_TMPDIR}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return

  run -4 --separate-stderr purba test_replay_coroutine.py

  local lazy='lazy at test_replay_coroutine.py:13, the fixture of n, gave a coroutine, and purba'
  lazy+=' runs no async fixture yet: make lazy return the value'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_replay_coroutine.py::test_replayed project error: ${lazy}
    as purba ran the test again, for assert got == 2 alone
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false
  [[ -e ../built ]]
}

@test "a fixture that raises is a project error of its case that names the fixture and its frame" {
  cd "${BATS_TEST_DIRNAME}/use"

  run -4 --separate-stderr purba test_raise.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_raise.py::test_join project error: db raised ConnectionError: no
    raised in db() at test_raise.py:7
test_raise.py::test_other passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false
  [[ ! -e called ]]
}

@test "a KeyboardInterrupt that a fixture raises with no signal is a project error of its case" {
  cd "${BATS_TEST_DIRNAME}/use"

  run -4 --separate-stderr purba test_bare.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_bare.py::test_stopped project error: stop raised KeyboardInterrupt:
    raised in stop() at test_bare.py:5
test_bare.py::test_other passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a fixture's parameter with no default is a project error that names its def and a default" {
  cd "${BATS_TEST_DIRNAME}/use"

  run -4 --separate-stderr purba test_no_default.py

  local words='has no default, and purba cannot see which fixture builds it: give url a default,'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  local typed="${words}"' `url: str = use(…)`, or a value'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  local bare="${words}"' `url = use(…)`, or a value'
  local db="the parameter url of db at test_no_default.py:9 ${typed}"
  local keyed="the parameter url of keyed at test_no_default.py:13 ${typed}"
  local unannotated="the parameter url of unannotated at test_no_default.py:17 ${bare}"
  # len has no code of its own, so its line names no def, and its default no annotation.
  local builtin='the parameter obj of len has no default, and purba cannot see which fixture'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  builtin+=' builds it: give obj a default, `obj = use(…)`, or a value'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_no_default.py::test_join project error: ${db}
test_no_default.py::test_keyed project error: ${keyed}
test_no_default.py::test_unannotated project error: ${unannotated}
test_no_default.py::test_other passed
test_no_default.py::test_builtin project error: ${builtin}
5 cases: 1 passed, 4 blocked; 4 project errors
rerun 4 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a cycle of fixtures is a project error that names the use(…) of each step of the cycle" {
  cd "${BATS_TEST_DIRNAME}/use"

  run -4 --separate-stderr purba test_cycle.py

  local db='a cycle of fixtures: db → pool (test_cycle.py:13) → db (test_cycle.py:26):'
  db+=' drop one use(…) of it'
  local me='a cycle of fixtures: me → me (test_cycle.py:27): drop one use(…) of it'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_cycle.py::test_join project error: ${db}
test_cycle.py::test_lead_in project error: ${db}
test_cycle.py::test_self project error: ${me}
test_cycle.py::test_other passed
4 cases: 1 passed, 3 blocked; 3 project errors
rerun 3 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a cycle that a key of a case closes names the use(…) of that key" {
  cd "${BATS_TEST_DIRNAME}/use"

  run -4 --separate-stderr purba test_cycle_case.py

  # The use(auth) that closes the cycle has a line of its own, apart from case(…) and each key.
  local cycle='a cycle of fixtures: client → auth (test_cycle_case.py:22) →'
  cycle+=' client (test_cycle_case.py:8): drop one use(…) of it'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_cycle_case.py::test_login::looped project error: ${cycle}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a fixture that raises in a function that it calls names the frame of that function" {
  cd "${BATS_TEST_DIRNAME}/use"

  run -4 --separate-stderr purba test_raise_inner.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_raise_inner.py::test_join project error: db raised ConnectionError: no
    raised in connect() at test_raise_inner.py:5
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "the line of a parameter with no default writes its annotation as the source does" {
  cd "${BATS_TEST_DIRNAME}/use"

  run -4 --separate-stderr purba test_written.py

  local words='has no default, and purba cannot see which fixture builds it:'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  local listed=" ${words} give urls a default, \`urls: list[str] = use(…)\`, or a value"
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  local opened=" ${words} give path a default, \`path: str = use(…)\`, or a value"
  # Python gives pathlib.Path for this annotation, and the source writes Path.
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  local located=" ${words} give where a default, \`where: Path = use(…)\`, or a value"
  # The def of opened sits under @contextmanager, at line 13.
  listed="the parameter urls of listed at test_written.py:8${listed}"
  opened="the parameter path of opened at test_written.py:13${opened}"
  located="the parameter where of located at test_written.py:17${located}"
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_written.py::test_listed project error: ${listed}
test_written.py::test_opened project error: ${opened}
test_written.py::test_located project error: ${located}
3 cases: 3 blocked; 3 project errors
rerun 3 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "the lines of a fixture name the path of its module from the root, also of another module" {
  cd "${BATS_TEST_DIRNAME}/use"

  # The test imports the fixtures of deep/far.py as deep.far, from the root.
  PYTHONPATH=. run -4 --separate-stderr purba deep/test_far.py

  local words='has no default, and purba cannot see which fixture builds it:'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  words+=' give url a default, `url: str = use(…)`, or a value'
  local loop='a cycle of fixtures: loop → tip (deep/far.py:8) → loop (deep/far.py:21):'
  loop+=' drop one use(…) of it'
  diff -u - <(printf '%s\n' "${output}") <<LINES
deep/test_far.py::test_far project error: the parameter url of far at deep/test_far.py:5 ${words}
deep/test_far.py::test_loop project error: ${loop}
deep/test_far.py::test_broken project error: broken raised ConnectionError: far
    raised in broken() at deep/far.py:13
deep/test_far.py::test_wide project error: the parameter url of wide at deep/far.py:16 ${words}
4 cases: 4 blocked; 4 project errors
rerun 4 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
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
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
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

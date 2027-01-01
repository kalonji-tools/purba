#   the decision:
# docs/decisions/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries.md
#
# `FAULT_PURBA` names the purba of the wheel built with the feature `fault`.

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0
load internal_error.sh
load held_output.sh

# The lines of a panic of purba's assert hook, and those of a PanicException that PyO3 finds
# as Python returns to it.
panicked="      thread … panicked at crates/assertion/src/lib.rs
      PURBA_FAULT=assert
      note: run with \`RUST_BACKTRACE=1\` environment variable to display a backtrace"
resumed='      --- PyO3 is resuming a panic after fetching a PanicException from Python. ---
      Python stack trace below:
      pyo3_runtime.PanicException'

@test "the fault wheel panics in the assert hook when PURBA_FAULT is assert" {
  cd "${BATS_TEST_DIRNAME}/fault"

  local fault_purba="${FAULT_PURBA:?set by mise run test:wheel and the wheel job}"
  run -125 --separate-stderr env PURBA_FAULT=assert "${fault_purba}" test_pass.py

  screen_is <<LINES
test_pass.py::test_one internal error: assertion: PURBA_FAULT=assert
    wrote:
${panicked}
${resumed}: PURBA_FAULT=assert
1 case: 1 blocked; 1 internal error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  local expected
  expected=$(report_lines "${fault_purba}")
  diff -u <(printf '%s\n' "${expected}") <(printf '%s\n' "${stderr}")
}

@test "an internal error keeps 125 and asks for a report when purba cannot write .purba/failed.q" {
  local project="${BATS_TEST_TMPDIR:?set by bats}/project"
  mkdir -p "${project}"
  local fixture="${BATS_TEST_DIRNAME}/fault"
  cp "${fixture}/pyproject.toml" "${fixture}/test_pass.py" "${project}"
  cd "${project}"
  printf 'a file\n' >.purba

  local fault_purba="${FAULT_PURBA:?set by mise run test:wheel and the wheel job}"
  run -125 --separate-stderr env PURBA_FAULT=assert "${fault_purba}" test_pass.py

  screen_is <<LINES
test_pass.py::test_one internal error: assertion: PURBA_FAULT=assert
    wrote:
${panicked}
${resumed}: PURBA_FAULT=assert
rerun: purba test_pass.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  grep -Fq -- 'purba: invocation error: cannot write .purba/failed.q: ' <<<"${stderr}"
  local expected last
  expected=$(report_lines "${fault_purba}")
  last=$(tail -n 2 <<<"${stderr}")
  diff -u <(printf '%s\n' "${expected}") <(printf '%s\n' "${last}")
}

@test "the fault wheel panics in command when PURBA_FAULT is command" {
  cd "${BATS_TEST_DIRNAME}/fault"

  local fault_purba="${FAULT_PURBA:?set by mise run test:wheel and the wheel job}"
  run -125 --separate-stderr env PURBA_FAULT=command "${fault_purba}" test_pass.py

  [[ -z "${output}" ]] || false
  grep -Fq -- 'panicked at crates/command/src/lib.rs:' <<<"${stderr}"
  local expected last
  expected=$(internal_error_lines "${fault_purba}" command PURBA_FAULT=command)
  last=$(tail -n 3 <<<"${stderr}")
  diff -u <(printf '%s\n' "${expected}") <(printf '%s\n' "${last}")
}

@test "the fault wheel passes the test when PURBA_FAULT is unset" {
  cd "${BATS_TEST_DIRNAME}/fault"

  local fault_purba="${FAULT_PURBA:?set by mise run test:wheel and the wheel job}"
  run -0 --separate-stderr env -u PURBA_FAULT "${fault_purba}" test_pass.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_pass.py::test_one passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "the wheel without fault passes the test when PURBA_FAULT is assert" {
  cd "${BATS_TEST_DIRNAME}/fault"

  run -0 --separate-stderr env PURBA_FAULT=assert purba test_pass.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_pass.py::test_one passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "the wheel without fault passes the test when PURBA_FAULT is command" {
  cd "${BATS_TEST_DIRNAME}/fault"

  run -0 --separate-stderr env PURBA_FAULT=command purba test_pass.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_pass.py::test_one passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "the fault wheel names execution for purba's own PanicException that a test raises" {
  cd "${BATS_TEST_DIRNAME}/fault"

  local fault_purba="${FAULT_PURBA:?set by mise run test:wheel and the wheel job}"
  run -125 --separate-stderr env -u PURBA_FAULT "${fault_purba}" test_panic_exception.py

  screen_is <<LINES
test_panic_exception.py::test_raises_it internal error: execution: raised by the test
    wrote:
${resumed}: raised by the test
1 case: 1 blocked; 1 internal error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  local expected
  expected=$(report_lines "${fault_purba}")
  diff -u <(printf '%s\n' "${expected}") <(printf '%s\n' "${stderr}")
}

@test "a test that catches the panic still gets its internal error, and the next test its own" {
  cd "${BATS_TEST_DIRNAME}/fault"

  local fault_purba="${FAULT_PURBA:?set by mise run test:wheel and the wheel job}"
  run -125 --separate-stderr env PURBA_FAULT=assert "${fault_purba}" test_stale_note.py

  screen_is <<LINES
test_stale_note.py::test_catches internal error: assertion: PURBA_FAULT=assert
    wrote:
${panicked}
test_stale_note.py::test_raises internal error: execution: raised by the second test
    wrote:
${resumed}: raised by the second test
2 cases: 2 blocked; 2 internal errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  local expected
  expected=$(report_lines "${fault_purba}")
  diff -u <(printf '%s\n' "${expected}") <(printf '%s\n' "${stderr}")
}

@test "a module that catches the panic while it loads gets its internal error, and no test runs" {
  cd "${BATS_TEST_DIRNAME}/fault"

  local fault_purba="${FAULT_PURBA:?set by mise run test:wheel and the wheel job}"
  run -125 --separate-stderr env -u PURBA_FAULT "${fault_purba}" test_load_catches_panic.py

  screen_is <<LINES
test_load_catches_panic.py internal error: assertion: PURBA_FAULT=assert
    wrote:
${panicked}
test_load_catches_panic.py::test_one blocked: test_load_catches_panic.py did not load
test_load_catches_panic.py::test_two blocked: test_load_catches_panic.py did not load
2 cases: 2 blocked; 1 internal error
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  local expected
  expected=$(report_lines "${fault_purba}")
  diff -u <(printf '%s\n' "${expected}") <(printf '%s\n' "${stderr}")
}

@test "a fixture that catches the panic and then raises still gives the test its internal error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '[tool.purba]\n' >pyproject.toml
  printf '%s\n' 'from purba import use' '' '' 'def lend():' '    try:' '        assert 1 == 1' \
    '    except BaseException:' '        pass' '    raise ValueError("closed")' '' '' \
    'def test_one(n=use(lend)):' '    got = n' '    assert got == 1' >test_build_panics.py

  local fault_purba="${FAULT_PURBA:?set by mise run test:wheel and the wheel job}"
  run -125 --separate-stderr env PURBA_FAULT=assert "${fault_purba}" test_build_panics.py

  screen_is <<LINES
test_build_panics.py::test_one internal error: assertion: PURBA_FAULT=assert
    wrote:
${panicked}
1 case: 1 blocked; 1 internal error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a module that catches the panic and then raises as it loads gets its internal error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '[tool.purba]\n' >pyproject.toml
  printf '%s\n' 'import os' '' 'os.environ["PURBA_FAULT"] = "assert"' 'try:' \
    '    assert 1 == 1' 'except BaseException:' '    pass' 'raise ValueError("closed")' '' '' \
    'def test_one():' '    got = 1' '    assert got == 1' >test_load_panics.py

  local fault_purba="${FAULT_PURBA:?set by mise run test:wheel and the wheel job}"
  run -125 --separate-stderr env -u PURBA_FAULT "${fault_purba}" test_load_panics.py

  screen_is <<LINES
test_load_panics.py internal error: assertion: PURBA_FAULT=assert
    wrote:
${panicked}
test_load_panics.py::test_one blocked: test_load_panics.py did not load
1 case: 1 blocked; 1 internal error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "the fault wheel gives the module an internal error when PURBA_FAULT is selection" {
  cd "${BATS_TEST_DIRNAME}/fault"

  local fault_purba="${FAULT_PURBA:?set by mise run test:wheel and the wheel job}"
  run -125 --separate-stderr env PURBA_FAULT=selection "${fault_purba}" test_pass.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_pass.py internal error: selection: PURBA_FAULT=selection
0 cases; 1 internal error
rerun 1 internal error: purba @.purba/failed.q
LINES
  grep -Fq -- 'panicked at crates/selection/src/lib.rs:' <<<"${stderr}"
  local expected last
  expected=$(report_lines "${fault_purba}")
  last=$(tail -n 2 <<<"${stderr}")
  diff -u <(printf '%s\n' "${expected}") <(printf '%s\n' "${last}")
}

@test "the wheel without fault passes the test when PURBA_FAULT is selection" {
  cd "${BATS_TEST_DIRNAME}/fault"

  run -0 --separate-stderr env PURBA_FAULT=selection purba test_pass.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_pass.py::test_one passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "the fault wheel blocks the selected tests when PURBA_FAULT is rewrite" {
  cd "${BATS_TEST_DIRNAME}/fault"

  local fault_purba="${FAULT_PURBA:?set by mise run test:wheel and the wheel job}"
  run -125 --separate-stderr env PURBA_FAULT=rewrite "${fault_purba}" test_rewrite_panic.py

  diff -u - <(printf '%s\n' "${output}") <<LINES
test_rewrite_panic.py::test_refused project error: the test is a generator, and purba does not \
iterate it
test_rewrite_panic.py internal error: assertion: PURBA_FAULT=rewrite
test_rewrite_panic.py::test_one blocked: test_rewrite_panic.py did not load
2 cases: 2 blocked; 1 project error, 1 internal error
rerun 2 blocked: purba @.purba/failed.q
LINES
  grep -Fq -- 'panicked at crates/assertion/src/lib.rs:' <<<"${stderr}"
  local expected last
  expected=$(report_lines "${fault_purba}")
  last=$(tail -n 2 <<<"${stderr}")
  diff -u <(printf '%s\n' "${expected}") <(printf '%s\n' "${last}")
}

@test "the fault wheel gives the module an internal error when PURBA_FAULT is parse" {
  cd "${BATS_TEST_DIRNAME}/fault"

  local fault_purba="${FAULT_PURBA:?set by mise run test:wheel and the wheel job}"
  run -125 --separate-stderr env PURBA_FAULT=parse "${fault_purba}" test_rewrite_panic.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_rewrite_panic.py internal error: parsing: PURBA_FAULT=parse
0 cases; 1 internal error
rerun 1 internal error: purba @.purba/failed.q
LINES
  grep -Fq -- 'panicked at crates/parsing/src/lib.rs:' <<<"${stderr}"
  local expected last
  expected=$(report_lines "${fault_purba}")
  last=$(tail -n 2 <<<"${stderr}")
  diff -u <(printf '%s\n' "${expected}") <(printf '%s\n' "${last}")
}

@test "the wheel without fault runs the module when PURBA_FAULT is rewrite or parse" {
  cd "${BATS_TEST_DIRNAME}/fault"

  local setting
  for setting in rewrite parse; do
    run -4 --separate-stderr env PURBA_FAULT="${setting}" purba test_rewrite_panic.py

    diff -u - <(printf '%s\n' "${output}") <<LINES
test_rewrite_panic.py::test_refused project error: the test is a generator, and purba does not \
iterate it
test_rewrite_panic.py::test_one passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
    [[ -z "${stderr}" ]]
  done
}

@test "a run that met an internal error exits 125 when stdout then refuses a write" {
  cd "${BATS_TEST_DIRNAME}/fault"

  local fault_purba="${FAULT_PURBA:?set by mise run test:wheel and the wheel job}"
  # shellcheck disable=SC2016 # $1 is the inner shell's.
  run -125 --separate-stderr bash -c \
    'PURBA_FAULT=assert "$1" test_probe.py | head -n 1; exit "${PIPESTATUS[0]}"' _ "${fault_purba}"

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_probe.py::test_one internal error: assertion: PURBA_FAULT=assert
LINES
  grep -Fq -- 'purba: invocation error: cannot write to stdout: ' <<<"${stderr}"
  local expected last
  expected=$(report_lines "${fault_purba}")
  last=$(tail -n 2 <<<"${stderr}")
  diff -u <(printf '%s\n' "${expected}") <(printf '%s\n' "${last}")
}

@test "the report of an internal error names the flag when sys.abiflags is missing" {
  local site="${BATS_TEST_TMPDIR:?set by bats}/site"
  mkdir "${site}"
  printf '%s\n' 'import sys' '' 'del sys.abiflags' >"${site}/sitecustomize.py"
  cd "${BATS_TEST_DIRNAME}/fault"

  local fault_purba="${FAULT_PURBA:?set by mise run test:wheel and the wheel job}"
  run -125 --separate-stderr \
    env PYTHONPATH="${site}" PURBA_FAULT=assert "${fault_purba}" test_pass.py

  screen_is <<LINES
test_pass.py::test_one internal error: assertion: PURBA_FAULT=assert
    wrote:
${panicked}
${resumed}: PURBA_FAULT=assert
1 case: 1 blocked; 1 internal error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  local expected
  expected=$(report_lines "${fault_purba}")
  diff -u <(printf '%s\n' "${expected}") <(printf '%s\n' "${stderr}")
}

@test "the report of an internal error ignores a test that changed sys.abiflags" {
  cd "${BATS_TEST_DIRNAME}/fault"

  local fault_purba="${FAULT_PURBA:?set by mise run test:wheel and the wheel job}"
  run -125 --separate-stderr env PURBA_FAULT=assert "${fault_purba}" test_changes_abiflags.py

  local argument='and a stand-in enters a test as an argument'
  screen_is <<LINES
test_changes_abiflags.py::test_one internal error: assertion: PURBA_FAULT=assert
    ⚠ suppressed [patched-name] line 6 patches sys.abiflags, ${argument}
      reason: the report must ignore a sys.abiflags that a test changed
    wrote:
${panicked}
${resumed}: PURBA_FAULT=assert
1 case: 1 blocked; 1 internal error; 1 suppressed
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  local expected
  expected=$(report_lines "${fault_purba}")
  diff -u <(printf '%s\n' "${expected}") <(printf '%s\n' "${stderr}")
}

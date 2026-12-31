#   the decision:
# docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md
#
# One case of each kind, in one run for each case. Each case matches the exit
# code and the whole stdout and stderr, but for a part of the text of the panic.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0
load internal_error.sh
load held_output.sh

# Runs its arguments with SIGCHLD ignored, through the Python beside purba, so
# that no shell stands between. Linux keeps an ignored SIGCHLD across exec,
# which POSIX leaves to each system:
# https://pubs.opengroup.org/onlinepubs/9799919799/functions/exec.html
ignoring_sigchld() {
  local purba
  purba=$(command -v purba)
  "${purba%/*}/python" -c 'import os, signal, sys
signal.signal(signal.SIGCHLD, signal.SIG_IGN)
os.execvp(sys.argv[1], sys.argv[1:])' "$@"
}

# A test that builds its module in its own folder runs it from that folder, the root.
setup() {
  # Beside `run`, a test keeps each file that a case writes: purba charges the case with one
  # in the folder of the run.
  mkdir "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '[tool.purba]\n' >"${BATS_TEST_TMPDIR}/run/pyproject.toml"
}

@test "a test whose assert fails prints failed, and the run exits 1" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'def test_one():' '    assert 1 == 2' >test_fail.py

  run -1 --separate-stderr purba test_fail.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_fail.py::test_one failed
    assert 1 == 2
      expected  2
      reading   1
1 case: 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "an expectation inside a checking context fails, and an assert in a try is refused" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' \
    'import contextlib' '' 'opened = []' '' '' \
    '@contextlib.contextmanager' 'def no_leaks():' '    try:' '        yield' \
    '    finally:' '        assert not opened, "a handle leaked"' '' '' \
    'def test_inside_a_checking_context():' '    with no_leaks():' \
    '        assert 1 + 1 == 3' '' '' \
    'def test_with_a_finally_check():' '    try:' '        assert 1 + 1 == 3' \
    '    finally:' '        assert not opened' >test_cleanup_assert.py

  run -1 --separate-stderr purba test_cleanup_assert.py

  local act='[assert-before-expectation] line 21: an assert ran in the act; one test checks one'
  act+=' state; check this state in a test of its own'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_cleanup_assert.py::test_inside_a_checking_context failed
    assert 1 + 1 == 3
      expected  3
      reading   2
test_cleanup_assert.py::test_with_a_finally_check project error: ${act}
2 cases: 1 failed, 1 blocked; 1 project error
rerun 1 failed, 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a test that raises prints raised, and the run exits 4" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'def test_one():' '    raise KeyError("k")' >test_raise.py

  run -4 --separate-stderr purba test_raise.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_raise.py::test_one raised: KeyError: 'k'
1 case: 1 raised
rerun 1 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a test that states no expectation prints a project error, and the run exits 4" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'def test_one():' '    total = 1 + 1' >test_none.py

  run -4 --separate-stderr purba test_none.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_none.py::test_one project error: [no-expectation] no expectation stated
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a test whose expectation never runs prints a project error, and the run exits 4" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'def test_one():' '    return' '    assert 1 == 1' >test_early.py

  run -4 --separate-stderr purba test_early.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_early.py::test_one project error: [no-expectation] no expectation ran
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a test whose two expectations fail prints both under its line, and the run exits 1" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'def test_one():' '    a, b = 2, 3' '    assert a == 1' '    assert b == 2' \
    >test_two_fail.py

  run -1 --separate-stderr purba test_two_fail.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_two_fail.py::test_one failed
    assert a == 1
      expected  1
      reading   2
    assert b == 2
      expected  2
      reading   3
1 case: 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a failed expectation shows its expected value and its reading, and the run exits 1" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  cat >test_reading.py <<'PY'
class One:
    def __repr__(self):
        return "1"


class NoRepr:
    def __repr__(self):
        raise ValueError("no repr")


def test_eq():
    got = [x for x in [1, -3, 2] if x <= 0]
    assert got == []


def test_lt():
    got = 3
    assert got < 2


def test_contains():
    got = "ab"
    assert "z" in got


def test_none():
    got = [-1]
    assert got is None


def test_same_text():
    got = One()
    assert got == 1


def test_no_repr():
    got = NoRepr()
    assert got == 1


def test_two():
    got = [-1]
    assert got == []
    assert len(got) == 0


def test_long():
    got = list(range(-30, 0))
    assert got == []
PY

  run -1 --separate-stderr purba test_reading.py

  local long=-30 n
  for ((n = -29; n <= -1; n++)); do long+=", ${n}"; done
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_reading.py::test_eq failed
    assert got == []
      expected  []
      reading   [-3]
test_reading.py::test_lt failed
    assert got < 2
      expected  < 2
      reading   3
test_reading.py::test_contains failed
    assert "z" in got
      expected  to contain 'z'
      reading   'ab'
test_reading.py::test_none failed
    assert got is None
      expected  is None
      reading   [-1]
test_reading.py::test_same_text failed
    assert got == 1
      expected  1 (int)
      reading   1 (One)
test_reading.py::test_no_repr failed
    assert got == 1
      expected  1
      reading   (repr raised ValueError: no repr)
test_reading.py::test_two failed
    assert got == []
      expected  []
      reading   [-1]
    assert len(got) == 0
      expected  0
      reading   1
test_reading.py::test_long failed
    assert got == []
      expected  []
      reading   [${long}]
8 cases: 8 failed
rerun 8 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a bool never equals a number in an expectation, and the line under the reading says why" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  cat >test_bool.py <<'PY'
def test_count():
    count = True
    assert count == 1


def test_rows():
    rows = [True]
    assert rows == [1]


def test_created():
    created = 1
    assert created == True


def test_half():
    half = 2.0
    assert half == 2


def test_not():
    count = True
    assert count != 1


def test_two():
    count, rows = True, [True]
    assert count == 1
    assert rows == [1]
PY

  run -1 --separate-stderr purba test_bool.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_bool.py::test_count failed
    assert count == 1
      expected  1
      reading   True
      why       a bool is not an int
test_bool.py::test_rows failed
    assert rows == [1]
      expected  [1]
      reading   [True]
      why       [0]: a bool is not an int
test_bool.py::test_created failed
    assert created == True
      expected  True
      reading   1
      why       an int is not a bool
test_bool.py::test_half passed
test_bool.py::test_not failed
    assert count != 1
      expected  != 1
      reading   True
test_bool.py::test_two failed
    assert count == 1
      expected  1
      reading   True
      why       a bool is not an int
    assert rows == [1]
      expected  [1]
      reading   [True]
      why       [0]: a bool is not an int
6 cases: 1 passed, 5 failed
rerun 5 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "an expectation that a reading before it changed is refused, and the run exits 4" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'seen = []' '' '' \
    'def test_holds_alone():' '    assert seen.append(1) is None' '    assert seen == []' '' '' \
    'def test_fails_alone():' '    assert seen.append(1) is None' '    assert seen == [1]' \
    >test_reading.py

  run -4 --separate-stderr purba test_reading.py

  local alone='holds when read alone, and not after the expectations before it'
  local after='holds after the expectations before it, and not when read alone'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_reading.py::test_holds_alone project error: [readings-differ] assert seen == [] ${alone}
test_reading.py::test_fails_alone project error: [readings-differ] assert seen == [1] ${after}
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "an expectation that raises gives raised, and no later expectation prints" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'def test_one():' '    assert {}["k"] == 1' '    assert 1 == 2' >test_raise_first.py

  run -4 --separate-stderr purba test_raise_first.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_raise_first.py::test_one raised: KeyError: 'k'
1 case: 1 raised
rerun 1 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a module that does not parse prints a project error, and the run exits 4" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'def test_one(:' '    pass' >test_paren.py

  run -4 --separate-stderr purba test_paren.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_paren.py project error: SyntaxError: Expected a parameter or the end of the parameter list
0 cases; 1 project error
rerun 1 project error: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "an argument that purba cannot take prints an invocation error, and the run exits 3" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"

  : >test_a.txt

  run -3 --separate-stderr purba test_a.txt

  [[ -z "${output}" ]] || false
  local refused='purba: invocation error: test_a.txt names no test file: '
  refused+='its name does not match test_*.py'
  [[ "${stderr}" == "${refused}" ]]
}

@test "a panic stops only its test, each other test keeps its line, and the run exits 125" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' \
    'import os' '' '' \
    'def test_passes():' '    assert 1 == 1' '' '' \
    '# purba: suppress[patched-name] the test sets the switch that makes purba panic' \
    'def test_panics():' \
    '    os.environ["PURBA_FAULT"] = "assert"' \
    '    try:' '        assert 1 == 1' \
    '    finally:' '        del os.environ["PURBA_FAULT"]' '' '' \
    'def test_fails():' '    assert 1 == 2' '' '' \
    'def test_raises():' '    raise KeyError("k")' >test_panic.py

  local fault_purba="${FAULT_PURBA:?set by mise run test:wheel and the wheel job}"
  run -125 --separate-stderr env -u PURBA_FAULT "${fault_purba}" test_panic.py

  local argument='and a stand-in enters a test as an argument'
  local switch='patches os.environ["PURBA_FAULT"]'
  screen_is <<LINES
test_panic.py::test_passes passed
test_panic.py::test_panics internal error: assertion: PURBA_FAULT=assert
    ⚠ suppressed [patched-name] line 10 ${switch}, ${argument}; line 14 ${switch}, ${argument}
      reason: the test sets the switch that makes purba panic
    wrote:
      thread … panicked at crates/assertion/src/lib.rs
      PURBA_FAULT=assert
      note: run with \`RUST_BACKTRACE=1\` environment variable to display a backtrace
      --- PyO3 is resuming a panic after fetching a PanicException from Python. ---
      Python stack trace below:
      pyo3_runtime.PanicException: PURBA_FAULT=assert
test_panic.py::test_fails failed
    assert 1 == 2
      expected  2
      reading   1
test_panic.py::test_raises raised: KeyError: 'k'
4 cases: 1 passed, 1 failed, 1 raised, 1 blocked; 1 internal error; 1 suppressed
rerun 1 failed, 1 raised, 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  local expected
  expected=$(report_lines "${fault_purba}")
  diff -u <(printf '%s\n' "${expected}") <(printf '%s\n' "${stderr}")
}

@test "a test that ignores SIGCHLD reads each expectation alone, as one that does not" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal' '' 'seen = []' '' '' \
    'def test_fails_alone():' '    signal.signal(signal.SIGCHLD, signal.SIG_IGN)' \
    '    assert seen.append(1) is None' '    assert seen == [1]' '' '' \
    'def test_fails_in_order():' '    signal.signal(signal.SIGCHLD, signal.SIG_IGN)' \
    '    got = 1' '    assert got == 1' '    assert got == 2' >test_reading.py

  run -1 --separate-stderr purba test_reading.py

  local after='holds after the expectations before it, and not when read alone'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_reading.py::test_fails_alone project error: [readings-differ] assert seen == [1] ${after}
test_reading.py::test_fails_in_order failed
    assert got == 2
      expected  2
      reading   1
2 cases: 1 failed, 1 blocked; 1 project error
rerun 1 failed, 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a test that SIGKILL ends, in a module that ignores SIGCHLD, names the signal" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os' 'import signal' 'signal.signal(signal.SIGCHLD, signal.SIG_IGN)' '' \
    'seen = []' '' '' \
    'def test_fails_alone():' '    assert seen.append(1) is None' '    assert seen == [1]' '' '' \
    'def test_killed():' '    got = 1' '    os.kill(os.getpid(), signal.SIGKILL)' \
    '    assert got == 1' >test_load.py

  run -4 --separate-stderr purba test_load.py

  local after='holds after the expectations before it, and not when read alone'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_load.py::test_fails_alone project error: [readings-differ] assert seen == [1] ${after}
test_load.py::test_killed raised: its process died by SIGKILL
2 cases: 1 raised, 1 blocked; 1 project error
rerun 1 raised, 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a hook of the test that waits for any child takes the reader, and it is a project error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os' '' '' 'def test_reaps():' \
    '    os.register_at_fork(after_in_parent=lambda: os.waitpid(-1, 0))' \
    '    got = 1' '    assert got == 1' '    assert got == 2' '    assert got == 3' >test_reap.py

  run -4 --separate-stderr purba test_reap.py

  local took='a wait in the test or its module took the process that purba forked'
  took+=' to read assert got == 2 alone'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_reap.py::test_reaps project error: [reaped] ${took}; leave purba's children unwaited
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a hook of the module that waits for any child takes the reader, and it is a project error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os' '' \
    'os.register_at_fork(after_in_parent=lambda: os.waitpid(-1, 0))' '' '' \
    'def test_reaps():' \
    '    got = 1' '    assert got == 1' '    assert got == 2' '    assert got == 3' >test_reap.py

  run -4 --separate-stderr purba test_reap.py

  local took='a wait in the test or its module took the process that purba forked'
  took+=' to read assert got == 2 alone'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_reap.py::test_reaps project error: [reaped] ${took}; leave purba's children unwaited
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a hook of a library that waits for any child takes the reader, and it is a project error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # PYTHONPATH stands in for an installed library.
  mkdir lib
  printf '%s\n' 'import os' '' 'os.register_at_fork(after_in_parent=lambda: os.waitpid(-1, 0))' \
    >lib/reaper.py
  printf '%s\n' 'import reaper' '' '' 'def test_reaps():' \
    '    got = 1' '    assert got == 1' '    assert got == 2' '    assert got == 3' >test_reap.py

  PYTHONPATH="${PWD}/lib" run -4 --separate-stderr purba test_reap.py

  local took='a wait in the test or its module took the process that purba forked'
  took+=' to read assert got == 2 alone'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_reap.py::test_reaps project error: [reaped] ${took}; leave purba's children unwaited
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a hook that waits from the second fork of the test names the third expectation" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os' '' 'forks = []' '' '' \
    'def reap_from_the_second_fork():' '    forks.append(1)' '    if len(forks) >= 2:' \
    '        os.waitpid(-1, 0)' '' '' \
    'def test_reaps():' \
    '    os.register_at_fork(after_in_parent=reap_from_the_second_fork)' \
    '    got = 1' '    assert got == 1' '    assert got == 2' '    assert got == 3' >test_reap.py

  run -4 --separate-stderr purba test_reap.py

  local took='a wait in the test or its module took the process that purba forked'
  took+=' to read assert got == 3 alone'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_reap.py::test_reaps project error: [reaped] ${took}; leave purba's children unwaited
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a hook of the module that takes a test's process leaves the case the facts it sent" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os' '' \
    'os.register_at_fork(after_in_parent=lambda: os.waitpid(-1, 0))' '' '' \
    'def test_one():' '    assert 1 + 1 == 2' '' '' \
    'def test_two():' '    raise ValueError("v")' >test_reap_module.py

  run -4 --separate-stderr purba test_reap_module.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_reap_module.py::test_one passed
test_reap_module.py::test_two raised: ValueError: v
2 cases: 1 passed, 1 raised
rerun 1 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a hook of the module that takes a test's process with no facts gives a project error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os' 'import signal' '' \
    'os.register_at_fork(after_in_parent=lambda: os.waitpid(-1, 0))' '' '' \
    'def test_killed():' '    got = 1' '    os.kill(os.getpid(), signal.SIGKILL)' \
    '    assert got == 1' >test_reap_killed.py

  run -4 --separate-stderr purba test_reap_killed.py

  local took="a wait in the module took the test's process that purba forked"
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_reap_killed.py::test_killed project error: [reaped] ${took}; leave purba's children unwaited
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a hook of the module that takes a test's process keeps the error it sent" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # The module drops its test after selection named it, so the test's process
  # sends an error and no facts.
  printf '%s\n' 'import os' '' \
    'os.register_at_fork(after_in_parent=lambda: os.waitpid(-1, 0))' '' '' \
    'def test_one():' '    assert 1 + 1 == 2' '' '' 'globals().pop("test_one")' >test_gone.py

  run -4 --separate-stderr purba test_gone.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_gone.py::test_one project error: AttributeError: module 'test_gone' has no attribute 'test_one'
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a run that starts with SIGCHLD ignored reads each case as one that starts without" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os' 'import signal' '' 'seen = []' '' '' \
    'def test_fails_alone():' '    assert seen.append(1) is None' '    assert seen == [1]' '' '' \
    'def test_killed():' '    got = 1' '    os.kill(os.getpid(), signal.SIGKILL)' \
    '    assert got == 1' >test_inherit.py

  run -4 --separate-stderr ignoring_sigchld purba test_inherit.py

  local after='holds after the expectations before it, and not when read alone'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_inherit.py::test_fails_alone project error: [readings-differ] assert seen == [1] ${after}
test_inherit.py::test_killed raised: its process died by SIGKILL
2 cases: 1 raised, 1 blocked; 1 project error
rerun 1 raised, 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a test that ignores SIGCHLD still ignores it in its process and in each reader" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import ctypes' 'import signal' '' 'libc = ctypes.CDLL(None)' '' '' \
    'def handler():' '    action = ctypes.create_string_buffer(256)' \
    '    libc.sigaction(signal.SIGCHLD, None, action)' \
    '    return ctypes.c_void_p.from_buffer(action).value' '' '' \
    'def test_keeps_its_setting():' '    signal.signal(signal.SIGCHLD, signal.SIG_IGN)' \
    '    got = handler()' '    assert got == 1' '    assert handler() == 1' >test_setting.py

  run -0 --separate-stderr purba test_setting.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_setting.py::test_keeps_its_setting passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a module that ignores SIGCHLD as it loads still ignores it in each test's process" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import ctypes' 'import signal' '' 'signal.signal(signal.SIGCHLD, signal.SIG_IGN)' \
    'libc = ctypes.CDLL(None)' '' '' \
    'def handler():' '    action = ctypes.create_string_buffer(256)' \
    '    libc.sigaction(signal.SIGCHLD, None, action)' \
    '    return ctypes.c_void_p.from_buffer(action).value' '' '' \
    'def test_first():' '    got = handler()' '    assert got == 1' '' '' \
    'def test_second():' '    got = handler()' '    assert got == 1' >test_module_ignores.py

  run -0 --separate-stderr purba test_module_ignores.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_module_ignores.py::test_first passed
test_module_ignores.py::test_second passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a module that ignores SIGCHLD as it loads still ignores it in a replay and each later test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # The descriptor that the test opens makes a replay read its second expectation.
  printf '%s\n' 'import ctypes' 'import os' 'import signal' '' 'libc = ctypes.CDLL(None)' \
    'signal.signal(signal.SIGCHLD, signal.SIG_IGN)' '' '' \
    'def handler():' '    action = ctypes.create_string_buffer(256)' \
    '    libc.sigaction(signal.SIGCHLD, None, action)' \
    '    return ctypes.c_void_p.from_buffer(action).value' '' '' \
    'def test_keeps_its_setting():' '    os.open(os.devnull, os.O_RDONLY)' \
    '    got = handler()' '    assert got == 1' '    assert handler() == 1' '' '' \
    'def test_next():' '    assert handler() == 1' >test_setting.py

  run -0 --separate-stderr purba test_setting.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_setting.py::test_keeps_its_setting passed
test_setting.py::test_next passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a replay with no verdict, in a module that ignores SIGCHLD, reads as in one that does not" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # The test's process writes the flag, so only the replay ends itself before its verdict.
  printf '%s\n' 'import os' 'import signal' 'signal.signal(signal.SIGCHLD, signal.SIG_IGN)' \
    '' '' 'def test_replayed():' '    replay = os.path.exists("../flag")' \
    '    open("../flag", "w").close()' '    held = os.open(os.devnull, os.O_RDONLY)' \
    '    os.kill(os.getpid(), [0, signal.SIGKILL][replay])' \
    '    assert held > 0' '    assert held > 1' >test_ends.py

  run -4 --separate-stderr purba test_ends.py

  local raises='holds, and raises when purba runs the test again'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_ends.py::test_replayed passed
test_ends.py::test_replayed project error: [not-repeatable] assert held > 1 ${raises}
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "after a wait of the module takes a test's process, the next test still ignores SIGCHLD" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import ctypes' 'import os' 'import signal' '' 'libc = ctypes.CDLL(None)' \
    'signal.signal(signal.SIGCHLD, signal.SIG_IGN)' 'forks = []' '' '' \
    'def handler():' '    action = ctypes.create_string_buffer(256)' \
    '    libc.sigaction(signal.SIGCHLD, None, action)' \
    '    return ctypes.c_void_p.from_buffer(action).value' '' '' \
    'def reap_the_first_fork():' '    forks.append(1)' '    if len(forks) == 1:' \
    '        os.waitpid(-1, 0)' '' '' \
    'os.register_at_fork(after_in_parent=reap_the_first_fork)' '' '' \
    'def test_taken():' '    assert 1 == 1' '' '' \
    'def test_next():' '    assert handler() == 1' >test_taken.py

  run -0 --separate-stderr purba test_taken.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_taken.py::test_taken passed
test_taken.py::test_next passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a run that starts with SIGCHLD ignored still ignores it in each test's process" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import ctypes' 'import signal' '' 'libc = ctypes.CDLL(None)' '' '' \
    'def handler():' '    action = ctypes.create_string_buffer(256)' \
    '    libc.sigaction(signal.SIGCHLD, None, action)' \
    '    return ctypes.c_void_p.from_buffer(action).value' '' '' \
    'def test_inherits():' '    got = handler()' '    assert got == 1' >test_run_ignores.py
  cp test_run_ignores.py test_second_module.py

  run -0 --separate-stderr ignoring_sigchld purba

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_run_ignores.py::test_inherits passed
test_second_module.py::test_inherits passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a run that starts with SIGCHLD ignored names the exit code of a module's process" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os' 'os._exit(3)' '' '' 'def test_one():' '    assert 1 == 1' >test_exits.py

  run -4 --separate-stderr ignoring_sigchld purba test_exits.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_exits.py project error: its process exited 3 before its load ended
test_exits.py::test_one blocked: test_exits.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a hook of the module that takes a replay leaves the case the verdict the replay sent" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # The first fork is the test's process. A thread alive at the first
  # expectation makes the case read the later one by a replay, the second fork.
  printf '%s\n' 'import os' 'import threading' '' 'forks = []' '' '' \
    'def reap_from_the_second_fork():' '    forks.append(1)' '    if len(forks) >= 2:' \
    '        os.waitpid(-1, 0)' '' '' \
    'os.register_at_fork(after_in_parent=reap_from_the_second_fork)' '' '' \
    'def test_replayed():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    got = 1' '    assert got == 1' '    assert got == 2' >test_replay.py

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

@test "a hook of the module that takes a replay that sent no verdict makes it a project error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # The test's process writes the flag, so only the replay, which runs the
  # test again, ends itself before its verdict.
  printf '%s\n' 'import os' 'import signal' 'import threading' '' 'forks = []' '' '' \
    'def reap_from_the_second_fork():' '    forks.append(1)' '    if len(forks) >= 2:' \
    '        os.waitpid(-1, 0)' '' '' \
    'os.register_at_fork(after_in_parent=reap_from_the_second_fork)' '' '' \
    'def end_a_replay():' \
    '    {True: lambda: os.kill(os.getpid(), signal.SIGKILL), False: lambda: None}[' \
    '        os.path.exists("../flag")' '    ]()' '    open("../flag", "w").close()' \
    '    return 2' '' '' \
    'def test_replayed():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    got = end_a_replay()' '    assert got == 2' '    assert got == 3' >test_lost.py

  run -4 --separate-stderr purba test_lost.py

  local took='a wait in the module took the process that purba forked to read assert got == 3 alone'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_lost.py::test_replayed project error: [reaped] ${took}; leave purba's children unwaited
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a hook of a library that takes a replay that sent no verdict makes it a project error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  mkdir lib
  printf '%s\n' 'import os' '' 'forks = []' '' '' \
    'def reap_from_the_second_fork():' '    forks.append(1)' '    if len(forks) >= 2:' \
    '        os.waitpid(-1, 0)' '' '' \
    'os.register_at_fork(after_in_parent=reap_from_the_second_fork)' >lib/reaper.py
  # The test's process writes the flag, so only the replay, which runs the
  # test again, ends itself before its verdict.
  printf '%s\n' 'import os' 'import signal' 'import threading' '' 'import reaper' '' '' \
    'def end_a_replay():' \
    '    {True: lambda: os.kill(os.getpid(), signal.SIGKILL), False: lambda: None}[' \
    '        os.path.exists("../flag")' '    ]()' '    open("../flag", "w").close()' \
    '    return 2' '' '' \
    'def test_replayed():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    got = end_a_replay()' '    assert got == 2' '    assert got == 3' >test_lost.py

  PYTHONPATH="${PWD}/lib" run -4 --separate-stderr purba test_lost.py

  local took='a wait in the module took the process that purba forked to read assert got == 3 alone'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_lost.py::test_replayed project error: [reaped] ${took}; leave purba's children unwaited
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

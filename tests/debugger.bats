#   the decision:
# docs/decisions/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case.md
#
# A debugger of the test writes each function that starts under it to `seen`,
# and `breakpoint()` writes each stop there.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

setup() {
  cp -R "${BATS_TEST_DIRNAME}/debugger/." "${BATS_TEST_TMPDIR:?set by bats}"
  cd "${BATS_TEST_TMPDIR}" || return
  export PYTHONPATH="${PWD}" PYTHONBREAKPOINT=debugger.stop
}

# Checks that a debugger of `sys.settrace` saw the functions of stdin in turn,
# and then that one of `sys.monitoring` saw the same.
saw_twice() {
  local wanted
  wanted=$(cat)
  diff -u - seen <<<"${wanted}"$'\n'"${wanted}"
}

@test "a debugger sees the test, its stock and its atexit function, and nothing of purba" {
  run -0 --separate-stderr purba 'test_seen.py::test_holds'

  [[ -z "${stderr}" ]] || false
  saw_twice <<'SEEN'
test_seen.py test_holds in the case
test_seen.py count in the case
test_seen.py __eq__ in the case
test_seen.py count in the case
test_seen.py discard in the case
test_seen.py close in the case
SEEN
}

@test "a debugger sees nothing of a raises, but the text that match= reads" {
  run -0 --separate-stderr purba 'test_seen.py::test_raises'

  [[ -z "${stderr}" ]] || false
  saw_twice <<'SEEN'
test_seen.py test_raises in the case
test_seen.py drop in the case
test_seen.py __str__ in the case
test_seen.py discard in the case
SEEN
}

@test "a debugger sees nothing of a warns, but the text that match= reads" {
  run -0 --separate-stderr purba 'test_seen.py::test_warns'

  [[ -z "${stderr}" ]] || false
  saw_twice <<'SEEN'
test_seen.py test_warns in the case
test_seen.py bend in the case
test_seen.py __str__ in the case
test_seen.py discard in the case
SEEN
}

@test "a debugger sees nothing of purba after a test that raises" {
  run -4 --separate-stderr purba 'test_seen.py::test_raised'

  [[ -z "${stderr}" ]] || false
  saw_twice <<'SEEN'
test_seen.py test_raised in the case
test_seen.py drop in the case
test_seen.py discard in the case
SEEN
}

@test "a debugger sees the repr that a failed expectation shows, and nothing of purba" {
  run -1 --separate-stderr purba 'test_seen.py::test_fails'

  [[ -z "${stderr}" ]] || false
  saw_twice <<'SEEN'
test_seen.py test_fails in the case
test_seen.py __eq__ in the case
test_seen.py __repr__ in the case
test_seen.py discard in the case
SEEN
}

@test "a debugger that a fixture starts sees the fixture after it" {
  run -0 --separate-stderr purba 'test_starts.py::test_fixture'

  diff -u - seen <<'SEEN'
test_starts.py second in the case
test_starts.py test_fixture in the case
SEEN
}

@test "a debugger that a stock starts sees each later method of the stock" {
  run -0 --separate-stderr purba 'test_starts.py::test_marked'

  diff -u - seen <<'SEEN'
test_starts.py fingerprint in the case
test_starts.py checkpoint in the case
test_starts.py test_marked in the case
test_starts.py restore in the case
test_starts.py fingerprint in the case
SEEN
}

@test "a debugger that the load starts sees the case, and no replay" {
  run -0 --separate-stderr purba test_load.py

  # The case names its process in its first statement.
  diff -u - seen <<'SEEN'
test_load.py test_load elsewhere
test_load.py count in the case
test_load.py count in the case
SEEN
}

@test "a debugger that each load starts sees the case, and no replay" {
  run -0 --separate-stderr purba test_reload.py

  diff -u - seen <<'SEEN'
test_reload.py test_reload in the case
test_reload.py count in the case
SEEN
}

@test "a debugger does not see purba join a thread that the test leaves" {
  run -0 --separate-stderr purba 'test_starts.py::test_thread'

  diff -u - seen <<<'test_starts.py count in the case'
}

@test "a debugger sees nothing of purba after an interrupt, but the undo of the stock" {
  run -130 --separate-stderr purba 'test_starts.py::test_interrupt'

  diff -u - seen <<'SEEN'
test_starts.py test_interrupt in the case
test_starts.py discard in the case
SEEN
}

@test "a debugger that the test ends stays off, also in the undo of its stock" {
  run -0 --separate-stderr purba 'test_seen.py::test_ends'

  saw_twice <<'SEEN'
test_seen.py test_ends in the case
test_seen.py count in the case
SEEN
}

@test "a debugger that ends in the text that match= reads stays off" {
  run -0 --separate-stderr purba 'test_seen.py::test_ends_in_text'

  saw_twice <<'SEEN'
test_seen.py test_ends_in_text in the case
test_seen.py shut in the case
test_seen.py __str__ in the case
SEEN
}

@test "n of pdb goes from line to line of the test, across an expectation" {
  unset PYTHONBREAKPOINT
  run -0 --separate-stderr purba test_pdb.py <<<$'n\nn\nn\nc'

  local stops
  stops=$(grep -oE '[^/ ]+\([0-9]+\)[a-z_]+\(\)' <<<"${output}")
  # Before 3.13, `breakpoint()` stops at the line after its own:
  # https://docs.python.org/3.14/library/pdb.html#pdb.set_trace
  [[ "${stops}" == 'test_pdb.py(2)'* ]] || stops=$'test_pdb.py(2)test_pdb()\n'"${stops%$'\n'*}"
  diff -u - <(printf '%s\n' "${stops}") <<'STOPS'
test_pdb.py(2)test_pdb()
test_pdb.py(3)test_pdb()
test_pdb.py(4)test_pdb()
test_pdb.py(5)test_pdb()
STOPS
}

@test "breakpoint() stops once, though a replay runs the test for each later expectation" {
  run -0 --separate-stderr purba test_replay.py

  [[ "${output}" == $'test_replay.py::test_replay passed\n1 case: 1 passed' ]] || false
  diff -u - seen <<<'stopped in the case'
}

@test "breakpoint() in a later expectation stops once, though a process reads it alone" {
  run -0 --separate-stderr purba test_alone.py

  [[ "${output}" == $'test_alone.py::test_alone passed\n1 case: 1 passed' ]] || false
  diff -u - seen <<<'stopped in the case'
}

@test "breakpoint() in a later expectation stops once, though the test clears PYTHONBREAKPOINT" {
  run -0 --separate-stderr purba test_clears.py <<<$'c\nc'

  local stops
  stops=$(grep -cF 'test_clears.py(' <<<"${output}")
  [[ "${stops}" == 1 ]] || false
}

@test "breakpoint() does not stop in a replay that loads the module again" {
  run -0 --separate-stderr purba test_again.py

  # The first load of the module stops, then the load of the case.
  diff -u - seen <<'SEEN'
stopped elsewhere
stopped elsewhere
stopped in the case
SEEN
}

@test "a hook, a tracer, a child and a stand-in of the test read the same in each expectation" {
  run -0 --separate-stderr purba test_own.py

  [[ "${output}" == *'6 cases: 6 passed' ]] || false
}

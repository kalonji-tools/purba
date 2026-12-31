#   the decision:
# docs/decisions/a-test-that-does-not-repeat-is-a-breach-of-its-case.md
#
# A test that gives another reading when purba runs it again, in the modules of
# tests/not_repeatable. Each test runs a copy of that folder. A module counts its runs in
# the files `../*.runs`, and writes what it reads to `../log.txt`. Both sit outside the
# folder of the run, since purba charges a case with a file that it writes there. Each
# run matches the exit code and the whole stdout and stderr.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

setup() {
  cp -R "${BATS_TEST_DIRNAME}/not_repeatable" "${BATS_TEST_TMPDIR:?set by bats}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return
  export PYTHONPATH=.
  look=': look for a random value, a clock, a race or what the first run left behind'
}

# Whether `output` is the text on stdin, and stderr is empty.
prints() {
  diff -u - <(printf '%s\n' "${output}") && [[ -z "${stderr}" ]]
}

# Whether purba ran the test that counts in `../<name>.runs` <count> times.
ran() {
  local name=$1 count=$2 runs
  runs=$(wc -l <"../${name}.runs")
  [[ "${runs}" -eq "${count}" ]] || {
    echo "purba ran the test ${runs} times, and not ${count}"
    return 1
  }
}

@test "a case that does not repeat keeps its outcome, and a line under it names the breach" {
  run -1 --separate-stderr purba test_counts.py

  # The line quotes the first run that read otherwise, and not the last.
  local passes='assert runs == 1 holds, and reads 2 when purba runs the test again'
  local fails='assert runs == 2 does not hold, and holds when purba runs the test again'
  prints <<LINES || false
test_counts.py::test_passes passed
test_counts.py::test_passes project error: [not-repeatable] ${passes}${look}
test_counts.py::test_fails failed
    assert runs == 2
      expected  2
      reading   1
test_counts.py::test_fails project error: [not-repeatable] ${fails}${look}
2 cases: 1 passed, 1 failed; 2 project errors
rerun 1 failed, 2 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  # The case, the replay, and the first extra run, which reads in order.
  ran passes 3 || false
  # The third run reads as the case did. The fourth reads alone, and not as the replay.
  ran fails 4
}

@test "a case that passed and does not repeat exits 4, with a line to run it again" {
  run -4 --separate-stderr purba test_counts.py::test_passes

  local passes='assert runs == 1 holds, and reads 2 when purba runs the test again'
  prints <<LINES
test_counts.py::test_passes passed
test_counts.py::test_passes project error: [not-repeatable] ${passes}${look}
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "another run that raises gives its exception, and no hint" {
  run -1 --separate-stderr purba test_raises.py

  local raises='raises FileExistsError when purba runs the test again'
  prints <<LINES
test_raises.py::test_opens passed
test_raises.py::test_opens project error: [not-repeatable] assert money == 0 holds, and ${raises}
    FileExistsError: [Errno 17] File exists: 'till.lock'
    raised in open_till() at till.py:6
test_raises.py::test_closes failed
    assert money == 5
      expected  5
      reading   0
test_raises.py::test_closes project error: \
[not-repeatable] assert money == 5 does not hold, and ${raises}
    FileExistsError: [Errno 17] File exists: 'closed.lock'
    the till of an earlier run is closed
    raised in close_till() at till.py:12
test_raises.py::test_own passed
test_raises.py::test_own project error: [not-repeatable] assert names[0] == "Emma" holds, \
and raises IndexError when purba runs the test again
    IndexError: list index out of range
3 cases: 2 passed, 1 failed; 3 project errors
rerun 1 failed, 3 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "another run whose process ends before its reading counts as one that raised" {
  run -4 --separate-stderr purba test_ends.py

  local raises='assert runs == 1 holds, and raises when purba runs the test again'
  prints <<LINES || false
test_ends.py::test_ends passed
test_ends.py::test_ends project error: [not-repeatable] ${raises}
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  ran ends 3
}

@test "an extra run that reaches an assert names the expectation that reached it" {
  run -4 --separate-stderr purba test_asserts.py

  local again='when purba runs the test again'
  # An assert in the reading of an earlier expectation ends the run before its own.
  prints <<LINES
test_asserts.py::test_its_own project error: [assert-in-reading] assert second(runs) == 1 \
reaches an assert ${again}, and only an expectation asserts
test_asserts.py::test_one_before passed
test_asserts.py::test_one_before project error: \
[not-repeatable] assert len(SEEN) == 1 holds, and reads 0 ${again}${look}
2 cases: 1 passed, 1 blocked; 2 project errors
rerun 1 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "an expectation that is the cause gets six extra runs, in order or alone" {
  run -4 --separate-stderr purba test_order.py

  local differs='[readings-differ] assert second() == 1 holds after the expectations before it,'
  differs+=' and not when read alone'
  prints <<LINES || false
test_order.py::test_forked project error: ${differs}
test_order.py::test_replayed project error: ${differs}
test_order.py::test_cause project error: ${differs/second() == 1/len(seen) == 0}
3 cases: 3 blocked; 3 project errors
rerun 3 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  # The case, two replays, and six extra runs of the first expectation that differs.
  ran cause 9 || false
  # A fork of the first case reads each later expectation alone, and then the case
  # reads all three. A replay of the other case reads each one alone. Then come the
  # extra runs of each case, and none reads on after `second`.
  local log
  log=$(<../log.txt)
  diff -u - <(printf '%s\n' "${log#$'\n'}") <<'LINES'
run second third first second third
run first second
run second
run second
run first second
run first second
run second
run first second third
run second
run third
run first second
run second
run second
run first second
run first second
run second
LINES
}

@test "the line says that purba read it again where only a fork of the case read otherwise" {
  run -1 --separate-stderr purba test_forks.py

  prints <<LINES
test_forks.py::test_again passed
test_forks.py::test_again project error: [not-repeatable] assert count("again") == 2 \
holds, and reads 3 when purba runs the test again${look}
test_forks.py::test_holds failed
    assert shelf == []
      expected  []
      reading   ['Emma']
test_forks.py::test_holds project error: [not-repeatable] assert shelf == [] \
does not hold, and holds when purba reads it again${look}
test_forks.py::test_raises passed
test_forks.py::test_raises project error: [not-repeatable] assert shelf[0] == "Emma" \
holds, and raises when purba reads it again
test_forks.py::test_takes_no_repr passed
test_forks.py::test_takes_no_repr project error: [not-repeatable] assert price == 1 \
holds, and does not hold when purba reads it again${look}
4 cases: 3 passed, 1 failed; 4 project errors
rerun 1 failed, 4 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  # The fork whose price did not hold took no `repr` of it.
  [[ ! -e ../repr.txt ]]
}

@test "an extra run whose stock stops gives its error, and a row that says what it read" {
  run -4 --separate-stderr purba test_builds.py

  prints <<'LINES' || false
test_builds.py::test_third project error: Third.sample raised OSError: down in run 3
    as purba ran the test again, up to assert len(seen) == 0
    raised in sample() at tills.py:11
test_builds.py::test_fourth project error: Fourth.sample raised OSError: down in run 4
    as purba ran the test again, for assert len(seen) == 0 alone
    raised in sample() at tills.py:25
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  ran third 3 || false
  ran fourth 4
}

@test "no extra run follows one that left a stock changed" {
  run -4 --separate-stderr purba test_changes.py::test_writes

  local differs='[readings-differ] assert len(seen) == 0 holds after the expectations before it,'
  differs+=' and not when read alone'
  prints <<LINES || false
test_changes.py::test_writes project error: ${differs}
test_changes.py::test_writes project error: [stock-left-changed] Sloppy after restore at tills.py:46
    as purba ran the test again, up to assert len(seen) == 0
    expected  []
    reading   ['a']
1 case: 1 blocked; 2 project errors
rerun 1 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  ran sloppy 3
}

@test "an extra run that reads otherwise names the breach, though it left a stock changed" {
  run -4 --separate-stderr purba test_changes.py::test_leaves

  local reads='assert runs == 1 holds, and reads 2 when purba runs the test again'
  prints <<LINES
test_changes.py::test_leaves passed
test_changes.py::test_leaves project error: [stock-left-changed] Sloppy after restore at tills.py:46
    as purba ran the test again, up to assert runs == 1
    expected  []
    reading   ['a']
test_changes.py::test_leaves project error: [not-repeatable] ${reads}${look}
1 case: 1 passed; 2 project errors
rerun 2 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "the line of an all(), of a known failure, and of the first of two that differ" {
  run -4 --separate-stderr purba test_shapes.py

  local all='assert all(name == "Ada" for name in names)'
  local again='when purba runs the test again'
  prints <<LINES || false
test_shapes.py::test_all passed
test_shapes.py::test_all project error: \
[not-repeatable] ${all} holds, and does not hold ${again}${look}
test_shapes.py::test_known known failure: the count starts at 0
test_shapes.py::test_known project error: \
[not-repeatable] assert runs == 2 does not hold, and holds ${again}${look}
test_shapes.py::test_two passed
test_shapes.py::test_two project error: \
[not-repeatable] assert runs == 1 holds, and reads 2 ${again}${look}
3 cases: 2 passed, 1 known failure; 3 project errors
rerun 3 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  # The case, the replay of each later expectation, and one extra run.
  ran two 4
}

@test "a case with one expectation, one that raised and one that warned get no extra run" {
  run -4 --separate-stderr purba test_kept.py

  local warned='line 23 gave UserWarning: old (test_kept.py:23), and a test expects a'
  warned+=' warning by warns'
  prints <<LINES || false
test_kept.py::test_one passed
test_kept.py::test_raises raised: ValueError: invalid literal for int() with base 10: 'x'
test_kept.py::test_warns project error: [unexpected-warning] ${warned}
3 cases: 1 passed, 1 raised, 1 blocked; 1 project error
rerun 1 raised, 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  ran one 1 || false
  # The case, and the replay of each later expectation.
  ran raises 3 || false
  ran warns 2
}

@test "a suppressed breach of an earlier step lets purba run the test again" {
  run -4 --separate-stderr purba test_warns.py

  local warned='line 10 gave UserWarning: old (test_warns.py:10), and a test expects a'
  warned+=' warning by warns'
  local reads='assert runs == 1 holds, and reads 2 when purba runs the test again'
  prints <<LINES
test_warns.py::test_warns passed
    ⚠ suppressed [unexpected-warning] ${warned}
      reason: the shop warns
test_warns.py::test_warns project error: [not-repeatable] ${reads}${look}
1 case: 1 passed; 1 project error; 1 suppressed
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a suppressed breach is a warning with no rows, and a suppression is never unused" {
  run -0 --separate-stderr purba test_suppressed.py

  local again='when purba runs the test again'
  prints <<LINES || false
test_suppressed.py::test_counts passed
    ⚠ suppressed [not-repeatable] assert runs == 1 holds, and reads 2 ${again}${look}
      reason: the count lives on the disk
test_suppressed.py::test_opens passed
    ⚠ suppressed [not-repeatable] assert money == 0 holds, and raises FileExistsError ${again}
      reason: no run removes the lock
test_suppressed.py::test_repeats passed
3 cases: 3 passed; 2 suppressed
LINES
  ran suppressed 3
}

@test "a suppression of not-repeatable lets no expectation differ" {
  run -4 --separate-stderr purba test_suppressed_differs.py

  local differs='[readings-differ] assert len(seen) == 0 holds after the expectations before it,'
  differs+=' and not when read alone'
  prints <<LINES
test_suppressed_differs.py::test_differs project error: ${differs}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

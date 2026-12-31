#   the decisions, in docs/decisions: purba checks a stock's undo; fixtures undoes
#   stocks in reverse order; a replay undoes each stock. Each name is too long
#   for a line.
#
# The fingerprints around a reading, in the modules of tests/stock_reading. Each test
# runs a copy of that folder, and a stock writes its files beside the copy. Each case
# matches the exit code and the whole stdout and stderr.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

setup() {
  cp -R "${BATS_TEST_DIRNAME}/stock_reading" "${BATS_TEST_TMPDIR:?set by bats}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return
  export PYTHONPATH=.
  CHANGED='project error: [stock-changed-in-reading] the stock'
  WAY_OUT='change it in the act, and assert the result'
}

# Whether `output` is the text on stdin, and stderr is empty.
prints() {
  diff -u - <(printf '%s\n' "${output}") && [[ -z "${stderr}" ]]
}

# Whether the log of `Jobs.fingerprint` is the lines on stdin. A line holds the number of
# the process that took the fingerprint, and the items that the fingerprint read. The
# processes are numbered in the order of the log.
took() {
  local taken
  taken=$(awk '!($1 in seen) { seen[$1] = ++count } { $1 = seen[$1]; print }' ../log.txt)
  diff -u - <(printf '%s\n' "${taken}")
}

# Whether the test that counts its runs as <name> ran <count> times.
ran() {
  local name=$1 count=$2 runs
  runs=$(wc -l <"../${name}.runs")
  [[ "${runs}" -eq "${count}" ]] || {
    echo "${name} ran ${runs} times, and not ${count}"
    return 1
  }
}

# Whether a Ctrl-C in the first of the two tests of <module> stops the run. `bats --jobs`
# ignores SIGINT, and purba keeps that, so Python gives purba its default.
stops() {
  local module=$1
  local start='import os, signal, sys; signal.signal(signal.SIGINT, signal.SIG_DFL)'
  start+='; os.execvp("purba", ["purba", *sys.argv[1:]])'
  run -130 --separate-stderr python -c "${start}" "${module}"

  diff -u - <(printf '%s\n' "${output}") <<LINES || return
${module}::test_stops interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba ${module} --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == 'purba: interrupt: SIGINT; a second interrupt exits at once' ]]
}

@test "a stock that changes in a reading is a project error in place of the outcome" {
  run -4 --separate-stderr purba test_changed.py

  local jobs="${CHANGED} Jobs changed while purba read assert"
  local users="${CHANGED} Users changed while purba read assert"
  local nested="${CHANGED} Shop.Jobs changed while purba read assert"
  prints <<LINES
test_changed.py::test_the_only_one ${jobs} jobs.pop() == "mail"; ${WAY_OUT}
    before  ['mail']
    after   []
test_changed.py::test_the_first_of_two ${jobs} jobs.pop() == "mail"; ${WAY_OUT}
    before  ['mail', 'bill']
    after   ['bill']
test_changed.py::test_the_second_of_two ${jobs} jobs.pop() == "mail"; ${WAY_OUT}
    before  ['mail']
    after   []
test_changed.py::test_a_change_that_happens_once ${jobs} jobs.clear() == "cleared"; ${WAY_OUT}
    before  ['mail']
    after   []
test_changed.py::test_an_expectation_that_does_not_hold ${jobs} jobs.pop() == "bill"; ${WAY_OUT}
    before  ['mail']
    after   []
test_changed.py::test_a_checkpoint ${users} users.pop() == "ann"; ${WAY_OUT}
    before  ['ann']
    after   []
test_changed.py::test_a_checkpoint_in_the_first ${users} users.pop() == "ann"; ${WAY_OUT}
    before  ['ann', 'ben']
    after   ['ben']
test_changed.py::test_a_checkpoint_in_the_second ${users} users.pop() == "ann"; ${WAY_OUT}
    before  ['ann']
    after   []
test_changed.py::test_two_stocks ${jobs} pop_both(users, jobs) == ("ann", "mail"); ${WAY_OUT}
    before  ['mail']
    after   []
test_changed.py::test_the_later_of_two_stocks ${users} users.pop() == "ann"; ${WAY_OUT}
    before  ['ann']
    after   []
test_changed.py::test_a_repr_of_many_lines ${nested} jobs.pop() == "mail"; ${WAY_OUT}
    before  rows: mail
    after   rows:
test_changed.py::test_later passed
12 cases: 1 passed, 11 blocked; 11 project errors
rerun 11 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a fault that only a run again meets names that run on the row under its line" {
  run -4 --separate-stderr purba test_again.py

  local jobs="${CHANGED} Jobs changed while purba read assert"
  local users="${CHANGED} Users changed while purba read assert"
  local too='changes_too(jobs, run, case) == "case"'
  local late="project error: Late.fingerprint raised KeyError: 'rows'"
  prints <<LINES || false
test_again.py::test_a_replay_changes ${jobs} later_run(jobs, run) == "read"; ${WAY_OUT}
    as purba ran the test again, for assert later_run(jobs, run) == "read" alone
    before  ['mail']
    after   []
test_again.py::test_an_extra_run_changes ${jobs} ${too}; ${WAY_OUT}
    as purba ran the test again, up to assert ${too}
    before  ['mail']
    after   []
test_again.py::test_an_extra_run_changes_earlier ${jobs} later_run(jobs, run) == "read"; ${WAY_OUT}
    as purba ran the test again, up to assert reader(case) == "case"
    before  ['mail']
    after   []
test_again.py::test_a_fingerprint_raises_in_a_replay ${late}
    as purba ran the test again, for assert later_drop(rows, run) == "dropped" alone
    after purba read assert later_drop(rows, run) == "dropped"
    raised in fingerprint() at stocks.py:85
test_again.py::test_a_replay_undoes ${users} later_put(users, run) == "read"; ${WAY_OUT}
    as purba ran the test again, for assert later_put(users, run) == "read" alone
    before  []
    after   ['late']
test_again.py::test_later passed
test_again.py::test_a_raise_before project error: Gone.fingerprint raised KeyError: 'rows'
    as purba ran the test again, for assert "sold" in rows alone
    before purba read assert "sold" in rows
    raised in fingerprint() at stocks.py:85
7 cases: 1 passed, 6 blocked; 6 project errors
rerun 6 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  # On a fault, purba runs the test no more to find why the readings differ.
  ran extra 2
}

@test "a fingerprint that raises around a reading is a project error in place of the outcome" {
  run -4 --separate-stderr purba test_raises.py

  local late="project error: Late.fingerprint raised KeyError: 'rows'"
  local lazy='project error: Lazy.fingerprint at test_raises.py:37 gave a coroutine, and purba runs'
  lazy+=' no async method yet: make fingerprint return the value'
  local arrays="${CHANGED} Arrays changed while purba read assert"
  local exits="${CHANGED} Exits changed while purba read assert"
  # As after a restore, two fingerprints whose `!=` raises count as changed.
  prints <<LINES
test_raises.py::test_before ${late}
    before purba read assert len(rows) == 0
    raised in fingerprint() at stocks.py:85
test_raises.py::test_after ${late}
    after purba read assert drop(rows) == "dropped"
    raised in fingerprint() at stocks.py:85
test_raises.py::test_after_the_second ${late}
    after purba read assert drop(rows) == "dropped"
    raised in fingerprint() at stocks.py:85
test_raises.py::test_after_one_that_does_not_hold ${late}
    after purba read assert drop(rows) == "kept"
    raised in fingerprint() at stocks.py:85
test_raises.py::test_a_coroutine ${lazy}
    before purba read assert rows == [1]
test_raises.py::test_a_compare_that_raises ${arrays} rows == [1]; ${WAY_OUT}
    before  Array()
    after   Array()
test_raises.py::test_a_note project error: Noted.fingerprint raised ValueError: no table
    before purba read assert rows == [1]
    connect first
    raised in fingerprint() at test_raises.py:69
test_raises.py::test_an_interrupt project error: Breaks.fingerprint raised KeyboardInterrupt:
    before purba read assert rows == [1]
    raised in fingerprint() at test_raises.py:80
test_raises.py::test_a_compare_that_exits ${exits} rows == [1]; ${WAY_OUT}
    before  Ends()
    after   Ends()
9 cases: 9 blocked; 9 project errors
rerun 9 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "the process that reads takes both fingerprints, so a with that ends is no change" {
  run -0 --separate-stderr purba test_reads.py

  prints <<LINES || false
test_reads.py::test_a_with_writes_as_it_ends passed
1 case: 1 passed
LINES
  # Process 1 reads the second expectation alone, and process 2 is the case.
  took <<'LINES'
1 mail closed
1 mail closed
2 mail closed
2 mail closed
2 mail closed closed
2 mail closed closed
LINES
}

@test "a test that only reads its stocks passes" {
  run -0 --separate-stderr purba test_right.py

  prints <<LINES || false
test_right.py::test_two_stocks passed
test_right.py::test_an_open_connection passed
test_right.py::test_in_the_temporary_directory passed
3 cases: 3 passed
LINES
  # Two processes read one expectation alone each, and the case reads three.
  took <<'LINES'
1 mail
1 mail
2 mail
2 mail
3 mail
3 mail
3 mail
3 mail
3 mail
3 mail
LINES
}

@test "a fingerprint can assert, and Python closes a value once purba let go of it" {
  run -0 --separate-stderr purba test_outside.py

  prints <<LINES || false
test_outside.py::test_a_fingerprint_that_asserts passed
test_outside.py::test_a_value_that_closes passed
2 cases: 2 passed
LINES
  ran closed 1
}

@test "Python closes a value also when a replay stops before its test runs" {
  run -4 --separate-stderr purba test_unbuilt.py

  prints <<LINES || false
test_unbuilt.py::test_a_replay_that_stops project error: once raised ValueError: built already
    as purba ran the test again, for assert run + 1 == 2 alone
    raised in once() at test_unbuilt.py:9
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  ran closed 2
}

@test "a warning of a fingerprint names the fingerprint, and a warns is no way out" {
  run -4 --separate-stderr purba test_warns.py

  local warning='project error: [unexpected-warning]'
  local expects='and a test expects a warning by warns'
  prints <<LINES
test_warns.py::test_a_sample ${warning} line 10 of LoudJobs.fingerprint gave \
DeprecationWarning: old queue (test_warns.py:10)
test_warns.py::test_a_checkpoint ${warning} line 16 of LoudUsers.fingerprint gave \
DeprecationWarning: old table (test_warns.py:16)
test_warns.py::test_a_reading ${warning} line 38 gave \
DeprecationWarning: old call (test_warns.py:32), ${expects}
test_warns.py::test_a_compare ${warning} LoudRows.fingerprint gave \
DeprecationWarning: old compare (test_warns.py:44)
test_warns.py::test_a_thread ${warning} the call of the test gave \
DeprecationWarning: old thread (test_warns.py:64), ${expects}
test_warns.py::test_a_thread_of_its_own ${warning} Reads.fingerprint gave \
DeprecationWarning: old driver (test_warns.py:89)
6 cases: 6 blocked; 6 project errors
rerun 6 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a raise of the test's own signal handler in a fingerprint reaches the test" {
  run -4 --separate-stderr purba test_handler.py

  prints <<LINES
test_handler.py::test_before raised: TooLate: too late
    raised in ring() at test_handler.py:11
test_handler.py::test_after raised: TooLate: too late
    raised in ring() at test_handler.py:11
test_handler.py::test_compared raised: TooLate: too late
    raised in ring() at test_handler.py:11
test_handler.py::test_shown raised: TooLate: too late
    raised in ring() at test_handler.py:11
4 cases: 4 raised
rerun 4 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a child that the test forks takes no fingerprint" {
  run -0 --separate-stderr purba test_fork.py

  prints <<LINES || false
test_fork.py::test_forks passed
1 case: 1 passed
LINES
  took <<'LINES'
1 mail
1 mail
LINES
}

@test "after the first fault purba takes no fingerprint, and forks no more" {
  run -4 --separate-stderr purba test_stops.py

  local jobs="${CHANGED} Jobs changed while purba read assert"
  prints <<LINES || false
test_stops.py::test_after_a_change ${jobs} jobs.pop() == "mail"; ${WAY_OUT}
    before  ['mail']
    after   []
test_stops.py::test_after_a_raise project error: Counted.fingerprint raised KeyError: 'rows'
    after purba read assert drop(rows) == "dropped"
    raised in fingerprint() at stocks.py:85
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ ! -e ../third.runs ]] || false
  ran taken 4 || false
  took <<'LINES'
1 mail
1
LINES
}

@test "after the first fault purba runs the test no more" {
  run -4 --separate-stderr purba test_stops_replays.py

  local jobs="${CHANGED} Jobs changed while purba read assert"
  prints <<LINES || false
test_stops_replays.py::test_no_replay ${jobs} jobs.pop() == "mail"; ${WAY_OUT}
    before  ['mail']
    after   []
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  ran replays 1 || false
  took <<'LINES'
1 mail
1
LINES
}

@test "a reading that raises keeps its outcome, and no fingerprint follows it" {
  run -4 --separate-stderr purba test_reading_raises.py

  local raised="raised: ValueError: invalid literal for int() with base 10: 'mail'"
  prints <<LINES || false
test_reading_raises.py::test_the_value ${raised}
test_reading_raises.py::test_the_comparison raised: ValueError: no mail to compare
    raised in __eq__() at test_reading_raises.py:16
test_reading_raises.py::test_an_item_of_an_all ${raised}
3 cases: 3 raised
rerun 3 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  took <<'LINES'
1 mail
2 mail
3 1 mail
LINES
}

@test "a changed stock beats another breach, a known failure and a death, and is undone" {
  run -4 --separate-stderr purba test_beside.py

  local jobs="${CHANGED} Jobs changed while purba read assert"
  local kept="${CHANGED} Kept changed while purba read assert"
  local left='[stock-left-changed] Kept after restore at test_beside.py:46'
  prints <<LINES
test_beside.py::test_an_earlier_breach ${jobs} same.pop() == "mail"; ${WAY_OUT}
    before  ['mail']
    after   []
test_beside.py::test_a_known_failure ${jobs} jobs.pop() == "bill"; ${WAY_OUT}
    before  ['mail']
    after   []
test_beside.py::test_dies_after_the_change ${jobs} jobs.pop() == "mail"; ${WAY_OUT}
    before  ['mail']
    after   []
test_beside.py::test_stays_changed ${kept} kept.pop() == "one"; ${WAY_OUT}
    before  ['one', 'two']
    after   ['two']
test_beside.py::test_stays_changed project error: ${left}
    expected  []
    reading   ['two']
test_beside.py::test_later blocked: test_beside.py::test_stays_changed left Kept changed
5 cases: 5 blocked; 5 project errors
rerun 5 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a Ctrl-C in the fingerprint before a reading stops the run, and the undo still runs" {
  stops test_stopped.py
  # The case never reads its expectation, and the restore takes its row out.
  [[ ! -e ../read && -e ../users.txt && ! -s ../users.txt ]]
}

@test "a Ctrl-C in the fingerprint after a reading stops the run, and the undo still runs" {
  stops test_stopped_after.py
  # One process read the second expectation alone, and the case never reads it.
  ran second 1 || false
  [[ -e ../users.txt && ! -s ../users.txt ]]
}

@test "a Ctrl-C as purba compares two fingerprints stops the run, and the undo still runs" {
  stops test_stopped_compared.py
  ran second 1 || false
  [[ -e ../users.txt && ! -s ../users.txt ]]
}

@test "a Ctrl-C as purba shows two fingerprints stops the run, and the undo still runs" {
  stops test_stopped_shown.py
  ran second 1 || false
  [[ -e ../users.txt && ! -s ../users.txt ]]
}

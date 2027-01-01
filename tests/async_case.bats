#   the decisions, in docs/decisions: purba runs an async case on a loop of its
#   own; purba runs an async test, and designs it before version 1; purba cancels
#   and names each task that an async case leaves, and the case keeps its outcome;
#   execution refuses an async fixture in a sync test. Some names are too long for a line.
#
# An async test, its inputs and their undo, in the modules of tests/async_case. Each test runs
# a copy of that folder, and a module writes the log of its calls to `../log.txt`. Each case
# but the last matches the exit code, the whole stderr, and stdout but for its rerun lines.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

setup() {
  cp -R "${BATS_TEST_DIRNAME}/async_case" "${BATS_TEST_TMPDIR:?set by bats}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return
}

# Checks that purba printed the lines of stdin above the line `rerun`, and nothing to stderr.
prints() {
  local above
  above=$(sed -E '/^(rerun|--random-seed) /d' <<<"${output}") || return 1
  diff -u - <(printf '%s\n' "${above}") && [[ -z "${stderr}" ]]
}

# Runs the test <test>, which stops purba by SIGTERM or by <signal>, and checks that purba
# prints it as interrupted, and that the log holds the lines of stdin. `bats --jobs` ignores
# SIGINT, and purba keeps that, so Python gives purba its default.
stops() {
  local signal=${2:-SIGTERM} code
  code=$((128 + $(kill -l "${signal}")))
  local start='import os, signal, sys; signal.signal(signal.SIGINT, signal.SIG_DFL)'
  start+='; os.execvp("purba", ["purba", *sys.argv[1:]])'
  STOP=${signal} run "-${code}" --separate-stderr python -c "${start}" "test_stops.py::$1"

  diff -u - <(printf '%s\n' "${output}") <<LINES || return 1
test_stops.py::$1 interrupted
1 case: 1 interrupted
rerun: purba test_stops.py::$1 --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "purba: interrupt: ${signal}; a second interrupt exits at once" ]] || return 1
  diff -u - ../log.txt
}

@test "one loop and one task run the inputs, the test and the undo, in the order of a sync case" {
  run -0 --separate-stderr purba test_one_task.py

  prints <<'LINES' || false
test_one_task.py::test_one_task passed
1 case: 1 passed
LINES
  diff -u - ../log.txt <<'LINES'
shop there
sign there
Rows there
open there
fingerprint there
checkpoint there
test there
fingerprint there
fingerprint there
restore there
fingerprint there
LINES
}

@test "each later expectation reads in a run of its own, with new inputs" {
  run -1 --separate-stderr purba test_later.py

  prints <<'LINES' || false
test_later.py::test_later failed
    assert books[-1] == "b"
      expected  'b'
      reading   'shop'
1 case: 1 failed
LINES
  local one=$'shop\nBooks.open\nBooks.checkpoint\ntest\nBooks.restore [\'a\']'
  diff -u - ../log.txt <<<"${one}"$'\n'"${one}"$'\n'"${one}"
}

@test "a test asks a server that its stock starts on the loop, in each expectation" {
  run -0 --separate-stderr purba test_server.py

  prints <<'LINES'
test_server.py::test_asks_a_server passed
1 case: 1 passed
LINES
}

@test "an async test passes, fails, raises, is skipped and is refused as a sync test does" {
  run -1 --separate-stderr purba test_outcomes.py

  local changed='project error: [stock-changed-in-reading] the stock Books changed while purba'
  changed+=' read assert books.append("b") is None; change it in the act, and assert the result'
  local other='project error: [stock-changed-in-reading] the stock More changed while purba read'
  other+=' assert more.append("b") is None; change it in the act, and assert the result'
  local warned='gave UserWarning: a bent page (test_outcomes.py:66), and a test expects a warning'
  warned+=' by warns'
  local missed="the raises at line 60 expects ValueError matching 'below', and the statement did"
  missed+=' not raise it'
  prints <<LINES
test_outcomes.py::test_passes passed
test_outcomes.py::test_fails failed
    assert got == 5
      expected  5
      reading   4
    assert len(books) == 2
      expected  2
      reading   1
test_outcomes.py::test_raises raised: ValueError: below zero
    raised in double() at own.py:32
test_outcomes.py::test_awaits_in_expectations raised: ValueError: below zero
    raised in double() at own.py:32
test_outcomes.py::test_reads_in_order failed
    assert any(book == "b" for book in books)
      none of 1 item holds  book == "b"
      [0]  'a'
test_outcomes.py::test_changes_in_reading ${changed}
    before  ('a',)
    after   ('a', 'b')
test_outcomes.py::test_doubles::one passed
test_outcomes.py::test_doubles::two failed
    assert got == want
      expected  5
      reading   4
test_outcomes.py::test_expects_a_raise passed
test_outcomes.py::test_misses_a_raise failed
    ${missed}
test_outcomes.py::test_expects_a_warning passed
test_outcomes.py::test_warns_alone project error: [unexpected-warning] line 75 ${warned}
test_outcomes.py::test_warns_in_a_task project error: [unexpected-warning] the call of the \
test ${warned}
test_outcomes.py::test_undo_raises passed
test_outcomes.py::test_undo_raises project error: Falls.discard raised OSError: the shelf fell
    raised in discard() at test_outcomes.py:87
test_outcomes.py::test_fingerprint_raises project error: Blurs.fingerprint raised OSError: no \
print
    before purba read assert notes == []
    raised in fingerprint() at test_outcomes.py:93
test_outcomes.py::test_second_stock_changes ${other}
    before  ('a',)
    after   ('a', 'b')
test_outcomes.py::test_fingerprints_assert passed
test_outcomes.py::test_wrapped failed
    assert got == 5
      expected  5
      reading   4
    ⚠ suppressed [foreign-decorator] the decorator wrapped is not purba's, and purba cannot \
see what it does
      reason: the wrapper gives the coroutine of the test
test_outcomes.py::test_skipped skipped: the shop is closed
test_outcomes.py::test_known_failure known failure: the shop rounds down
20 cases: 6 passed, 1 skipped, 5 failed, 2 raised, 1 known failure, 5 blocked; 6 project \
errors; 1 suppressed
LINES
}

@test "an async with reads inside and after it, and its entry and its cleanup get their lines" {
  run -1 --separate-stderr purba test_with.py

  local group='ExceptionGroup: unhandled errors in a TaskGroup (1 sub-exception)'
  prints <<LINES
test_with.py::test_reads_inside_and_after passed
test_with.py::test_fails_inside failed
    assert shop.open is False
      expected  is False
      reading   True
test_with.py::test_entry_raises failed
    the entry of the with at line 57 raised OSError: the door jams
test_with.py::test_cleanup_raises failed
    the cleanup of the with at line 63 raised OSError: the door sticks
test_with.py::test_swallows_a_reading failed
    assert await double(-1) == 1
      raised ValueError: below zero
      raised in double() at own.py:32
      the with at line 69 swallowed it
test_with.py::test_group_raises failed
    the cleanup of the with at line 74 raised ${group}
test_with.py::test_stack passed
test_with.py::test_timeout passed
test_with.py::test_body_raises passed
test_with.py::test_entry_is_a_generator passed
test_with.py::test_entry_gives_no_awaitable raised: TypeError: 'async with' received an object \
from __aenter__ that does not implement __await__: int
test_with.py::test_cleanup_asserts passed
test_with.py::test_helper passed
test_with.py::test_helper_of_a_sync_test passed
test_with.py::test_helper_of_a_sync_test_catches passed
15 cases: 9 passed, 5 failed, 1 raised
LINES
}

@test "a test that ends, stops or breaks the loop, or leaves a task, gets its outcome and undo" {
  run -4 --separate-stderr purba test_leaves.py

  prints <<LINES || false
test_leaves.py::test_exits_in_a_task raised: SystemExit: 3
    raised in exits() at test_leaves.py:14
test_leaves.py::test_stops_the_loop raised: RuntimeError: Event loop stopped before Future \
completed.
test_leaves.py::test_breaks_the_loop raised: ValueError: the queue is gone
    raised in select() at test_leaves.py:34
test_leaves.py::test_cancels_itself raised: CancelledError:
test_leaves.py::test_cancels_itself_late passed
test_leaves.py::test_leaves_a_task passed
test_leaves.py::test_leaves_a_task project error: [task-left-pending] test_leaves.py:61 \
started a task of ticks, which was pending when the test returned and is cancelled
test_leaves.py::test_leaves_one_that_goes_on passed
test_leaves.py::test_leaves_one_that_goes_on project error: [task-left-pending] \
test_leaves.py:68 started a task of goes_on, which was pending when the test returned and did not \
end when cancelled
test_leaves.py::test_runs_a_thread passed
test_leaves.py::test_leaves_a_generator passed
test_leaves.py::test_breaks_the_loop_beside_a_task raised: ValueError: the queue is gone
    raised in select() at test_leaves.py:34
test_leaves.py::test_breaks_the_loop_beside_a_task project error: [task-left-pending] \
test_leaves.py:102 started a task of goes_on, which was pending when the test returned and did not \
end when cancelled
test_leaves.py::test_interrupts_in_a_task raised: KeyboardInterrupt:
    raised in interrupts() at test_leaves.py:108
test_leaves.py::test_breaks_the_loop_twice raised: ValueError: the queue is gone
    raised in select() at test_leaves.py:125
test_leaves.py::test_breaks_the_loop_twice project error: [task-left-pending] \
test_leaves.py:132 started a task of goes_on, which was pending when the test returned and did \
not end when cancelled
test_leaves.py::test_exits_in_a_callback_beside_a_task raised: SystemExit: 3
test_leaves.py::test_exits_in_a_callback_beside_a_task project error: [task-left-pending] \
test_leaves.py:140 started a task of goes_on, which was pending when the test returned and is \
cancelled
test_leaves.py::test_exits_in_a_task_by_its_class raised: SystemExit: 3
    raised in exits() at test_leaves.py:14
test_leaves.py::test_exits_in_a_gather raised: SystemExit: 3
    raised in exits_at() at test_leaves.py:155
test_leaves.py::test_exits_in_a_callback_as_the_check_waits raised: SystemExit: 3
16 cases: 5 passed, 11 raised; 5 project errors
LINES
  diff -u - ../log.txt <<'LINES'
Notes.discard ['exits']
Notes.discard ['stops']
Notes.discard ['cancels']
Notes.discard ['late']
ticks ends
Notes.discard ['leaves']
goes_on goes on
Notes.discard ['goes on']
Notes.discard ['a generator']
rows ends
closed
LINES
}

@test "a task that is pending as the test returns, or after the undo, is cancelled and named" {
  run -1 --separate-stderr purba test_pending.py

  local returned='which was pending when the test returned'
  local ended='was pending at the end of the case'
  local hangs="started a task of hangs, ${returned} and is cancelled"
  local left='project error: [task-left-pending]'
  prints <<LINES || false
test_pending.py::test_raises_late passed
test_pending.py::test_raises_late ${left} test_pending.py:22 started a task of raises_late, \
${returned}, is cancelled, and raised \
RuntimeError: not closed
    raised in raises_late() at ends_late.py:14
test_pending.py::test_exits_late passed
test_pending.py::test_exits_late ${left} test_pending.py:29 started a task of exits_late, \
${returned}, is cancelled, and raised \
SystemExit: 3
    raised in exits_late() at ends_late.py:22
test_pending.py::test_ends_in_the_undo passed
test_pending.py::test_ends_in_the_undo ${left} test_pending.py:41 started a task of writes, \
${returned} and is cancelled
test_pending.py::test_starts_in_a_task passed
test_pending.py::test_starts_in_a_task ${left} test_pending.py:47 ${hangs}
test_pending.py::test_fails failed
    assert got == 2
      expected  2
      reading   1
test_pending.py::test_fails ${left} test_pending.py:57 ${hangs}
test_pending.py::test_raises raised: ValueError: invalid literal for int() with base 10: 'x'
test_pending.py::test_raises ${left} test_pending.py:64 ${hangs}
test_pending.py::test_each_expectation passed
test_pending.py::test_each_expectation ${left} test_pending.py:72 ${hangs}
test_pending.py::test_many passed
test_pending.py::test_many ${left} test_pending.py:83 ${hangs}
test_pending.py::test_first_of_many passed
test_pending.py::test_first_of_many ${left} test_pending.py:91 ${hangs}
test_pending.py::test_of_a_fixture passed
test_pending.py::test_of_a_fixture ${left} test_pending.py:99 started a task of hangs, \
which ${ended} and is cancelled
test_pending.py::test_never_starts project error: refuses raised ConnectionError: refused
    raised in refuses() at test_pending.py:110
test_pending.py::test_never_starts ${left} test_pending.py:109 started a task of hangs, \
which ${ended} and is cancelled
test_pending.py::test_interrupts_late passed
test_pending.py::test_interrupts_late ${left} test_pending.py:119 \
started a task of interrupts_late, ${returned}, is cancelled, and raised \
KeyboardInterrupt:
    raised in interrupts_late() at ends_late.py:70
test_pending.py::test_raises_in_the_undo passed
test_pending.py::test_raises_in_the_undo ${left} test_pending.py:126 \
started a task of raises_at, ${returned} and did not end when cancelled
test_pending.py::test_starts_one_by_its_class_last passed
test_pending.py::test_starts_one_by_its_class_last ${left} \
test_pending.py:136 started a task of hangs, which ${ended} and is cancelled
test_pending.py::test_starts_one_by_its_class_last ${left} \
a task of hangs ${ended} and is cancelled
test_pending.py::test_raises_late_and_a_callback_reads_it passed
test_pending.py::test_raises_late_and_a_callback_reads_it ${left} test_pending.py:148 \
started a task of raises_late, ${returned}, is cancelled, and raised \
RuntimeError: not closed
    raised in raises_late() at ends_late.py:14
test_pending.py::test_exits_in_the_last_run passed
test_pending.py::test_exits_in_the_last_run ${left} test_pending.py:99 \
started a task of hangs, which ${ended} and is cancelled
test_pending.py::test_waits_for_one passed
test_pending.py::test_waits_for_one ${left} test_pending.py:165 \
started a task of wait_for, ${returned} and is cancelled
test_pending.py::test_waits_for_a_step passed
test_pending.py::test_waits_for_a_step ${left} test_pending.py:171 \
started a task of wait_for, ${returned} and is cancelled
test_pending.py::test_waits_at_a_semaphore passed
test_pending.py::test_waits_at_a_semaphore ${left} test_pending.py:179 \
started a task of Job.runs, ${returned} and is cancelled
test_pending.py::test_forgets_an_await project error: [unexpected-warning] \
the call of the test gave RuntimeWarning: coroutine 'closes' was never awaited (ends_late.py:107), \
and a test expects a warning by warns
test_pending.py::test_forgets_an_await ${left} test_pending.py:187 \
started a task of forgets, ${returned} and is cancelled
test_pending.py::test_forgets_an_await ${left} test_pending.py:189 \
started a task of wait_for, ${returned} and is cancelled
test_pending.py::test_fails_and_a_callback_exits failed
    assert got == 2
      expected  2
      reading   1
test_pending.py::test_fails_and_a_callback_exits ${left} \
test_pending.py:196 ${hangs}
test_pending.py::test_swallows_and_a_callback_exits failed
    assert int("x") == 1
      raised ValueError: invalid literal for int() with base 10: 'x'
      the with at line 205 swallowed it
test_pending.py::test_swallows_and_a_callback_exits ${left} \
test_pending.py:203 ${hangs}
test_pending.py::test_misses_and_a_callback_exits failed
    the try at line 212 expects ValueError, and the statement did not raise it
test_pending.py::test_misses_and_a_callback_exits ${left} \
test_pending.py:210 ${hangs}
23 cases: 16 passed, 4 failed, 1 raised, 2 blocked; 27 project errors
LINES
  diff -u - ../log.txt <<<'Notes.discard []'
}

@test "a task that raised what nothing read is named, and a replay adds no second line for a task" {
  run -4 --separate-stderr purba test_raised.py

  # Python writes a raise that it drops too, with the folder of the run.
  output=$(sed '/^    wrote:$/,/^      RuntimeError: no room$/d' <<<"${output}")
  prints <<LINES || false
test_raised.py::test_raised passed
test_raised.py::test_raised project error: [task-raised] test_raised.py:15 \
started a task of boom, which raised RuntimeError: no room, and nothing awaited it
    raised in boom() at test_raised.py:11
test_raised.py::test_raised_and_kept passed
test_raised.py::test_raised_and_kept project error: [task-raised] test_raised.py:23 \
started a task of boom, which raised RuntimeError: no room, and nothing awaited it
    raised in boom() at test_raised.py:11
test_raised.py::test_raises_then_hangs passed
test_raised.py::test_raises_then_hangs project error: [task-raised] test_raised.py:31 \
started a task of races, which raised RuntimeError: raced, and nothing awaited it
    raised in races() at ends_late.py:30
test_raised.py::test_hangs_then_raises passed
test_raised.py::test_hangs_then_raises project error: [task-left-pending] test_raised.py:40 \
started a task of races, which was pending when the test returned and is cancelled
test_raised.py::test_raised_in_a_cycle passed
test_raised.py::test_raised_in_a_cycle project error: [task-raised] ends_late.py:60 \
started a task of Server.serves, which raised RuntimeError: no room, and nothing awaited it
    raised in serves() at ends_late.py:63
test_raised.py::test_raised_with_no_words passed
test_raised.py::test_raised_with_no_words project error: [task-raised] test_raised.py:61 \
started a task of raises_no_words, which raised ValueError, and nothing awaited it
    raised in raises_no_words() at test_raised.py:57
test_raised.py::test_raised_with_a_colon_last passed
test_raised.py::test_raised_with_a_colon_last project error: [task-raised] test_raised.py:72 \
started a task of raises_a_colon, which raised ValueError: bad: , and nothing awaited it
    raised in raises_a_colon() at test_raised.py:68
7 cases: 7 passed; 7 project errors
LINES
  # One line for each process of a case.
  diff -u - ../log.txt <<<$'raises\nraises\nhangs\nhangs'
}

@test "a task that the test cancelled is cancelled once, and the check waits 100 ms for a cleanup" {
  run -4 --separate-stderr purba test_cancelled.py

  local returned='which was pending when the test returned'
  local left='project error: [task-left-pending]' raised='project error: [task-raised]'
  prints <<LINES || false
test_cancelled.py::test_goes_on passed
test_cancelled.py::test_goes_on ${left} test_cancelled.py:19 started a task of goes_on, \
${returned} and did not end when cancelled
test_cancelled.py::test_raises passed
test_cancelled.py::test_raises ${raised} test_cancelled.py:27 started a task of raises_late, \
which raised RuntimeError: not closed, and nothing awaited it
    raised in raises_late() at ends_late.py:14
test_cancelled.py::test_closes passed
test_cancelled.py::test_exits raised: SystemExit: 3
    raised in exits_late() at ends_late.py:22
test_cancelled.py::test_leaves_one_that_closes passed
test_cancelled.py::test_leaves_one_that_closes ${left} test_cancelled.py:53 started a task of \
closes, ${returned} and is cancelled
test_cancelled.py::test_leaves_one_that_closes_in_2_s passed
test_cancelled.py::test_leaves_one_that_closes_in_2_s ${left} test_cancelled.py:60 started a \
task of closes_in_2_s, ${returned} and did not end when cancelled
test_cancelled.py::test_leaves_one_that_exits_and_one_that_closes passed
test_cancelled.py::test_leaves_one_that_exits_and_one_that_closes ${left} test_cancelled.py:68 \
started a task of exits_late, ${returned}, is cancelled, and raised SystemExit: 3
    raised in exits_late() at ends_late.py:22
test_cancelled.py::test_leaves_one_that_exits_and_one_that_closes ${left} test_cancelled.py:69 \
started a task of closes, ${returned} and is cancelled
test_cancelled.py::test_leaves_one_that_stops_three_times passed
test_cancelled.py::test_leaves_one_that_stops_three_times ${left} test_cancelled.py:76 \
started a task of stops_three_times, ${returned} and is cancelled
test_cancelled.py::test_leaves_four_that_end_the_loop_and_one_that_closes passed
test_cancelled.py::test_leaves_four_that_end_the_loop_and_one_that_closes ${left} \
test_cancelled.py:85 started a task of exits_late, ${returned}, is cancelled, and raised \
SystemExit: 3
    raised in exits_late() at ends_late.py:22
test_cancelled.py::test_leaves_four_that_end_the_loop_and_one_that_closes ${left} \
test_cancelled.py:85 started a task of blocks_then_exits, ${returned}, is cancelled, and raised \
SystemExit: 3
    raised in blocks_then_exits() at ends_late.py:90
test_cancelled.py::test_leaves_four_that_end_the_loop_and_one_that_closes ${left} \
test_cancelled.py:85 started a task of interrupts_late, ${returned}, is cancelled, and raised \
KeyboardInterrupt:
    raised in interrupts_late() at ends_late.py:70
test_cancelled.py::test_leaves_four_that_end_the_loop_and_one_that_closes ${left} \
test_cancelled.py:85 started a task of closes, ${returned} and is cancelled
test_cancelled.py::test_leaves_one_as_the_clock_stands_still passed
test_cancelled.py::test_leaves_one_as_the_clock_stands_still ${left} test_cancelled.py:92 \
started a task of closes_in_2_s, ${returned} and did not end when cancelled
10 cases: 9 passed, 1 raised; 12 project errors
LINES
  diff -u - ../log.txt <<<$'goes_on goes on\nclosed\nclosed\nclosed\nclosed\nclosed'
}

@test "a cleanup hides no forgotten await and no exit, and a cancel brings no warning of its own" {
  run -1 --separate-stderr purba test_cleans_up.py

  local returned='which was pending when the test returned'
  local left='project error: [task-left-pending]'
  local warned='project error: [unexpected-warning] the call of the test gave RuntimeWarning:'
  local expects='and a test expects a warning by warns'
  # CPython 3.12 does not warn of a step of an async generator.
  local reads="${warned} coroutine method 'aclose' of 'rows' was never awaited (cleans_up.py:21)"
  reads+=", ${expects}"
  local cases='11 cases: 6 passed, 1 failed, 1 raised, 3 blocked; 14 project errors'
  local purba
  purba=$(command -v purba)
  if "${purba%/*}/python" -c 'import sys; sys.exit(sys.version_info >= (3, 13))'; then
    reads=passed
    cases='11 cases: 7 passed, 1 failed, 1 raised, 2 blocked; 13 project errors'
  fi
  prints <<LINES || false
test_cleans_up.py::test_reads ${reads}
test_cleans_up.py::test_reads ${left} test_cleans_up.py:23 started a task of reads, \
${returned} and is cancelled
test_cleans_up.py::test_awaits_then_forgets ${warned} \
coroutine 'double' was never awaited (cleans_up.py:33), ${expects}
test_cleans_up.py::test_awaits_then_forgets ${left} test_cleans_up.py:30 \
started a task of awaits_then_forgets, ${returned} and is cancelled
test_cleans_up.py::test_keeps_what_a_task_clears ${warned} \
coroutine 'hangs' was never awaited (cleans_up.py:41), ${expects}
test_cleans_up.py::test_keeps_what_a_task_clears ${left} test_cleans_up.py:38 \
started a task of clears, ${returned} and is cancelled
test_cleans_up.py::test_awaits_each passed
test_cleans_up.py::test_awaits_each ${left} test_cleans_up.py:46 \
started a task of awaits_each, ${returned} and is cancelled
test_cleans_up.py::test_holds passed
test_cleans_up.py::test_holds ${left} test_cleans_up.py:53 \
started a task of holds, ${returned} and did not end when cancelled
test_cleans_up.py::test_fails_and_its_task_exits failed
    assert got == 2
      expected  2
      reading   1
test_cleans_up.py::test_fails_and_its_task_exits project error: [task-raised] \
test_cleans_up.py:61 started a task of closes_then_exits, which raised SystemExit: 3, \
and nothing awaited it
    raised in closes_then_exits() at cleans_up.py:65
test_cleans_up.py::test_waits_on_its_own_clock passed
test_cleans_up.py::test_waits_on_its_own_clock ${left} test_cleans_up.py:70 \
started a task of waits_on_its_own_clock, ${returned} and is cancelled
test_cleans_up.py::test_gathers_one_that_exits passed
test_cleans_up.py::test_gathers_one_that_exits ${left} test_cleans_up.py:78 \
started a task of gathers, ${returned}, is cancelled, and raised SystemExit: 3
    raised in closes_then_exits() at cleans_up.py:65
test_cleans_up.py::test_gathers_a_task_of_a_stock passed
test_cleans_up.py::test_gathers_a_task_of_a_stock ${left} \
test_cleans_up.py:101 started a task of gathers, ${returned}, is cancelled, \
and raised SystemExit: 3
    raised in closes_then_exits() at cleans_up.py:65
test_cleans_up.py::test_gathers_a_task_by_its_class passed
test_cleans_up.py::test_gathers_a_task_by_its_class ${left} \
test_cleans_up.py:108 started a task of gathers, ${returned}, is cancelled, \
and raised SystemExit: 3
    raised in closes_then_exits() at cleans_up.py:65
test_cleans_up.py::test_exits_beside_a_left_task raised: SystemExit: 3
    raised in exits_at() at cleans_up.py:88
test_cleans_up.py::test_exits_beside_a_left_task ${left} test_cleans_up.py:119 \
started a task of rings, ${returned} and is cancelled
${cases}
LINES
  diff -u - ../log.txt <<<'Notes.discard []'
}

@test "a raise and an undo hide no forgotten await, and a cancel spares what a task was to await" {
  run -4 --separate-stderr purba test_holds_work.py

  # Python warns from a line of its own library, which differs by version. It also logs each
  # raise with its traceback, which purba prints under `wrote:`. A warning there stays.
  local library='s#\(/[^ ]*/asyncio/[^ ]*\)#(asyncio)#' log='/never awaited/!{/^      /d;}'
  output=$(sed -E -e "${library}" -e '/^    wrote:$/d' -e "${log}" <<<"${output}")
  local warned='project error: [unexpected-warning]'
  local forgot="RuntimeWarning: coroutine 'double' was never awaited"
  local of_test="the call of the test gave ${forgot} (asyncio), "
  of_test+='and a test expects a warning by warns'
  local left='project error: [task-left-pending]' raised='project error: [task-raised]'
  local returned='which was pending when the test returned'
  prints <<LINES
test_holds_work.py::test_raises_before_it_awaits ${warned} ${of_test}
test_holds_work.py::test_raises_before_it_awaits ${raised} test_holds_work.py:12 started a task \
of counts, which raised ValueError: invalid literal for int() with base 10: 'one', \
and nothing awaited it
    raised in counts() at holds_work.py:12
test_holds_work.py::test_wraps_the_raise ${warned} ${of_test}
test_holds_work.py::test_wraps_the_raise ${raised} test_holds_work.py:20 started a task \
of wraps, which raised RuntimeError: no count, and nothing awaited it
    raised in wraps() at holds_work.py:20
test_holds_work.py::test_hands_on_its_raise passed
test_holds_work.py::test_hands_on_its_raise ${raised} test_holds_work.py:29 started a task \
of wait_for, which raised ValueError: below zero, and nothing awaited it
    raised in double() at own.py:32
test_holds_work.py::test_hands_on_its_raise ${left} test_holds_work.py:30 started a task \
of answers, ${returned} and is cancelled
test_holds_work.py::test_raises_as_it_closes passed
test_holds_work.py::test_raises_as_it_closes ${left} test_holds_work.py:38 started a task \
of raises_as_it_closes, ${returned}, is cancelled, and raised RuntimeError: not closed
    raised in raises_as_it_closes() at holds_work.py:37
test_holds_work.py::test_two_tasks_hold_one_coroutine passed
test_holds_work.py::test_two_tasks_hold_one_coroutine ${left} test_holds_work.py:47 \
started a task of awaits_each, ${returned} and is cancelled
test_holds_work.py::test_a_function_holds_it passed
test_holds_work.py::test_a_function_holds_it ${left} test_holds_work.py:54 started a task \
of calls, ${returned} and is cancelled
test_holds_work.py::test_a_pool_holds_it passed
test_holds_work.py::test_a_pool_holds_it ${left} test_holds_work.py:64 started a task \
of Server.runs, ${returned} and is cancelled
test_holds_work.py::test_gives_back_what_the_check_took ${warned} line 81 of Still.discard gave \
${forgot} (holds_work.py:81)
test_holds_work.py::test_gives_back_what_the_check_took ${left} test_holds_work.py:71 \
started a task of awaits_each, ${returned} and is cancelled
8 cases: 5 passed, 3 blocked; 12 project errors
LINES
}

@test "a cancel warns only of work that the code forgot, whoever keeps the task" {
  run -4 --separate-stderr purba --timeout 10s test_keeps_tasks.py

  # Python warns from a line of the program of purba, which differs by version. It also logs the
  # raise that nothing read, which purba prints under `wrote:`. A warning there stays.
  local program='s#\(/[^ ]*/purba:[0-9]+\)#(purba)#' log='/never awaited/!{/^      /d;}'
  output=$(sed -E -e "${program}" -e '/^    wrote:$/d' -e "${log}" <<<"${output}")
  local left='project error: [task-left-pending]' warned='project error: [unexpected-warning]'
  local returned='which was pending when the test returned'
  local of_test="${warned} the call of the test gave RuntimeWarning:"
  local expects='was never awaited (purba), and a test expects a warning by warns'
  prints <<LINES
test_keeps_tasks.py::test_gathers passed
test_keeps_tasks.py::test_gathers ${left} test_keeps_tasks.py:23 started a task of waits, \
${returned} and is cancelled
test_keeps_tasks.py::test_a_stock_keeps_the_task passed
test_keeps_tasks.py::test_a_stock_keeps_the_task ${left} test_keeps_tasks.py:30 started a task \
of wait_for, ${returned} and is cancelled
test_keeps_tasks.py::test_a_stock_keeps_its_children passed
test_keeps_tasks.py::test_a_stock_keeps_its_children ${left} test_keeps_tasks.py:37 started \
a task of keeps_each, ${returned} and is cancelled
test_keeps_tasks.py::test_one_of_two_ends_in_the_undo passed
test_keeps_tasks.py::test_one_of_two_ends_in_the_undo ${left} test_keeps_tasks.py:47 started \
a task of takes, ${returned} and is cancelled
test_keeps_tasks.py::test_one_of_two_ends_in_the_undo ${left} test_keeps_tasks.py:47 started \
a task of takes, ${returned} and did not end when cancelled
test_keeps_tasks.py::test_raises_in_the_undo passed
test_keeps_tasks.py::test_raises_in_the_undo ${left} test_keeps_tasks.py:55 started a task \
of raises_at, ${returned} and did not end when cancelled
test_keeps_tasks.py::test_a_stock_forgets ${warned} line 20 of Kept.discard gave \
RuntimeWarning: coroutine 'double' was never awaited (keeps_tasks.py:20)
test_keeps_tasks.py::test_a_stock_forgets ${left} test_keeps_tasks.py:66 started a task \
of counts, ${returned} and is cancelled
test_keeps_tasks.py::test_a_stock_forgets ${left} test_keeps_tasks.py:67 started a task \
of holds, ${returned} and did not end when cancelled
test_keeps_tasks.py::test_a_cleanup_forgets ${of_test} coroutine 'double' ${expects}
test_keeps_tasks.py::test_a_cleanup_forgets ${left} test_keeps_tasks.py:74 started a task \
of forgets, ${returned} and is cancelled
test_keeps_tasks.py::test_a_cleanup_forgets ${left} test_keeps_tasks.py:75 started a task \
of holds, ${returned} and did not end when cancelled
test_keeps_tasks.py::test_cancels_it_itself ${of_test} coroutine 'hangs' ${expects}
test_keeps_tasks.py::test_collects_as_purba_reads passed
test_keeps_tasks.py::test_collects_as_purba_reads project error: [task-raised] \
keeps_tasks.py:87 started a task of breaks, which raised ValueError: broken, \
and nothing awaited it
    raised in breaks() at keeps_tasks.py:81
test_keeps_tasks.py::test_collects_as_purba_reads ${left} test_keeps_tasks.py:91 started a task \
of raises_as_it_closes, ${returned}, is cancelled, and raised Collects: collects
    raised in raises_as_it_closes() at keeps_tasks.py:77
9 cases: 6 passed, 3 blocked; 15 project errors
LINES
}

@test "each task has a line of its own, which names the line of the tester that started it" {
  mkdir ../site-packages
  cat >../site-packages/cachelib.py <<'PY'
import asyncio


def later(coroutine):
    return asyncio.create_task(coroutine)
PY
  PYTHONPATH="${BATS_TEST_TMPDIR}/site-packages" run -4 --separate-stderr purba test_named.py

  local returned='which was pending when the test returned'
  local left='project error: [task-left-pending]' raised='project error: [task-raised]'
  local ended='was pending at the end of the case'
  prints <<LINES || false
test_named.py::test_leaves_three passed
test_named.py::test_leaves_three ${left} test_named.py:17 started a task of hangs, ${returned} \
and is cancelled
test_named.py::test_leaves_three ${left} test_named.py:18 started a task of goes_on, ${returned} \
and did not end when cancelled
test_named.py::test_leaves_three ${raised} test_named.py:19 started a task of boom, which raised \
RuntimeError: no room, and nothing awaited it
    raised in boom() at test_named.py:13
test_named.py::test_only_a_replay_leaves_it passed
test_named.py::test_only_a_replay_leaves_it ${left} test_named.py:26 started a task of \
hangs_later, ${returned} and is cancelled
    as purba ran the test again, for assert got > 0 alone
test_named.py::test_a_fixture_starts_one_that_raises passed
test_named.py::test_a_fixture_starts_one_that_raises ${raised} test_named.py:34 started a task \
of boom, which raised RuntimeError: no room, and nothing awaited it
    raised in boom() at test_named.py:13
test_named.py::test_a_fixture_leaves_three passed
test_named.py::test_a_fixture_leaves_three ${left} test_named.py:45 started a task of hangs, \
which ${ended} and is cancelled
test_named.py::test_a_fixture_leaves_three ${left} test_named.py:46 started a task of goes_on, \
which ${ended} and did not end when cancelled
test_named.py::test_a_fixture_leaves_three ${left} test_named.py:47 started a task of sleep, \
which ${ended} and is cancelled
test_named.py::test_a_library_starts_it passed
test_named.py::test_a_library_starts_it ${left} test_named.py:57 started a task of hangs, \
${returned} and is cancelled
test_named.py::test_of_a_method passed
test_named.py::test_of_a_method ${left} test_named.py:69 started a task of Shop.sells, \
${returned} and is cancelled
test_named.py::test_ends_as_it_starts passed
test_named.py::test_ends_as_it_starts ${raised} test_named.py:77 started a task of boom, which \
raised RuntimeError: no room, and nothing awaited it
    raised in boom() at test_named.py:13
test_named.py::test_after_others_that_ended passed
test_named.py::test_after_others_that_ended ${left} test_named.py:86 started a task of hangs, \
${returned} and is cancelled
test_named.py::test_by_its_class passed
test_named.py::test_by_its_class ${left} a task of hangs ${ended} and is cancelled
test_named.py::test_sets_a_factory passed
test_named.py::test_sets_a_factory ${left} test_named.py:109 started a task of hangs, \
${returned} and is cancelled
10 cases: 10 passed; 14 project errors
LINES
  # `starts` comes from the two processes of one case. asyncio asks the factory of the test for
  # two tasks of its own as the loop closes.
  grep -v '^makes BaseEventLoop' ../log.txt >../log_of_tests.txt
  diff -u - ../log_of_tests.txt <<'LINES'
goes_on goes on
starts
starts
goes_on goes on
makes hangs
LINES
}

@test "a test that leaves no task of its own gets no line, also beside a server that keeps one" {
  run -0 --separate-stderr purba test_leaves_none.py

  prints <<'LINES' || false
test_leaves_none.py::test_closes_its_client passed
test_leaves_none.py::test_reads_the_raise passed
test_leaves_none.py::test_cancels_its_task passed
test_leaves_none.py::test_sets_a_handler passed
test_leaves_none.py::test_sets_a_factory passed
test_leaves_none.py::test_a_callback_raises passed
6 cases: 6 passed
LINES
  diff -u - ../log.txt <<<$'Library.discard\nthe task of the server ends'
}

@test "a test that the time limit or an interrupt cuts gets the line of its task" {
  local words='started a task of hangs, which was pending when the test returned and is cancelled'
  run -4 --separate-stderr purba --timeout 1s test_stops.py::test_past_the_limit

  prints <<LINES || false
test_stops.py::test_past_the_limit timed out: 1 s
    in hangs() at own.py:37
    in test_past_the_limit() at test_stops.py:114
test_stops.py::test_past_the_limit project error: [task-left-pending] test_stops.py:113 ${words}
1 case: 1 timed out; 1 project error
LINES

  STOP=SIGTERM run -143 --separate-stderr purba test_stops.py::test_leaves_a_task

  stderr=${stderr#purba: interrupt: SIGTERM; a second interrupt exits at once}
  prints <<LINES
test_stops.py::test_leaves_a_task interrupted
test_stops.py::test_leaves_a_task project error: [task-left-pending] test_stops.py:107 ${words}
1 case: 1 interrupted; 1 project error
rerun: purba test_stops.py::test_leaves_a_task --random-seed 81
LINES
}

@test "a process that an async test forks ends with the call, and undoes nothing" {
  run -0 --separate-stderr purba 'test_forks.py::test_forks'

  prints <<'LINES' || false
test_forks.py::test_forks passed
1 case: 1 passed
LINES
  diff -u - ../log.txt <<'LINES'
the child exits 0
Notes.discard ['parent']
LINES
}

# Checks that the test <test> passes, and that the log holds the lines of stdin.
passes() {
  rm -f ../log.txt
  run -0 --separate-stderr purba --timeout 10s "test_forks.py::$1"

  prints <<LINES || return 1
test_forks.py::$1 passed
1 case: 1 passed
LINES
  diff -u - ../log.txt
}

# Checks that the process that an input forks builds the later inputs, and undoes those alone.
goes_on_after_a_fork() {
  local name books=$'Books.open\nBooks.checkpoint\nBooks.restore [\'a\']'
  for name in test_input_forks test_async_input_forks; do
    passes "${name}" <<LINES
${books}
the child exits 0
${books}
Notes.discard []
LINES
  done
}

@test "a process that an input forks builds the later inputs, and undoes those alone" {
  goes_on_after_a_fork
}

# Runs <command> where a fork closes the queue of each loop, or the descriptor of the queue.
closing() {
  local what=$1
  shift
  CLOSES=${what} PYTHONPATH=${PWD}/closed_queue "$@"
}

@test "where a fork closes the queue of the loop, the process builds the later inputs" {
  closing queue goes_on_after_a_fork
  closing descriptor goes_on_after_a_fork
}

@test "where a fork closes that queue, a call that awaits after it ends in the forked process" {
  local what
  for what in queue descriptor; do
    # The forked process builds no later input, and undoes nothing.
    closing "${what}" passes test_input_awaits_after_its_fork <<'LINES'
the child exits 0
Books.open
Books.checkpoint
Books.restore ['a']
Notes.discard []
LINES
    closing "${what}" passes test_expectation_awaits_after_its_fork <<'LINES'
the child exits 0
Notes.discard []
LINES
  done
}

@test "a process that a test forks runs its finally when its handler raises a TimeoutError" {
  [[ "${OSTYPE:-}" == linux* ]] || skip "only Linux leaves the queue of the loop open there"
  passes test_handler_raises_in_a_fork <<'LINES'
the child cleans up
the child exits 0
LINES
}

@test "an interrupt in an await of the test ends it there, and each undo runs" {
  stops test_call <<'LINES'
Books.open
Books.checkpoint
finally
Notes.discard ['call']
Books.restore ['a']
LINES
}

@test "an interrupt in an async input ends it, and the test never starts" {
  stops test_input <<<'Notes.discard []'
}

@test "an interrupt as purba hands the task the call of the test starts no test" {
  stops test_between <<<'Notes.discard []'
}

@test "an interrupt in an expectation that awaits ends it, and the undo runs" {
  stops test_reading <<<"Notes.discard ['reading']"
}

@test "an interrupt in an async fingerprint ends it, and the undo runs" {
  stops test_fingerprint <<'LINES'
Notes.discard ['fingerprint']
Notes.discard []
LINES
}

@test "an interrupt in an async undo ends it alone, and each other undo runs" {
  stops test_undo <<'LINES'
SlowNotes.discard starts
Notes.discard ['undo']
LINES
}

@test "a test that holds the loop hears an interrupt at its next await" {
  stops test_blocks <<'LINES'
the sleep ends
Notes.discard ['blocks']
LINES
}

@test "a Ctrl-C raises nothing in a test that holds the loop" {
  stops test_blocks SIGINT <<'LINES'
the sleep ends
Notes.discard ['blocks']
LINES
}

@test "a test that catches the cancel of an interrupt is interrupted all the same" {
  stops test_catches <<'LINES'
caught
Notes.discard ['catches']
LINES
}

@test "each way to start a coroutine keeps the test to one path, and a fixture's task does not" {
  run -4 --separate-stderr purba test_paths.py

  local path='and the lines before the first expectation take one path'
  local one="which went one way only, ${path}" none="which did not run, ${path}"
  # The words after the name of the test at <line>, which reaches line 9 of picks.
  picks() {
    printf '%s' "[second-path] line $1 reaches line 9 of picks, ${one}; [second-path] line $1" \
      " reaches line 11 of picks, ${none}"
  }
  local await_words deep_words task_words group_words run_words
  await_words=$(picks 32)
  deep_words=$(picks 37)
  task_words=$(picks 42)
  group_words=$(picks 48)
  run_words=$(picks 63)
  prints <<LINES
test_paths.py::test_await project error: ${await_words}
test_paths.py::test_await_of_an_await project error: ${deep_words}
test_paths.py::test_task project error: ${task_words}
test_paths.py::test_group project error: ${group_words}
test_paths.py::test_with project error: [second-path] line 53 reaches line 20 of opened, ${one}
test_paths.py::test_for project error: [second-path] line 58 reaches line 26 of numbers, ${one}; \
[second-path] line 58 reaches line 27 of numbers, ${none}
test_paths.py::test_run project error: ${run_words}
test_paths.py::test_both_ways passed
test_paths.py::test_task_of_a_fixture passed
test_paths.py::test_stack project error: [second-path] line 84 reaches line 20 of opened, ${one}
10 cases: 2 passed, 8 blocked; 8 project errors
LINES
}

@test "an async test that purba cannot read is refused, and one that forgets an await is named" {
  run -4 --separate-stderr purba test_refused.py

  local all='[not-one-comparison] line 14 is an all() with an await, and an all() takes one for,'
  all+=' no if'
  local loop='a loop inside the loop of the case: await the coroutine instead'
  local forgot="[unexpected-warning] line 35 gave RuntimeWarning: coroutine 'double' was never"
  forgot+=' awaited (test_refused.py:35), and a test expects a warning by warns'

  local returned='[returned-value] the test returns a value, and purba does not read it'
  prints <<LINES
test_refused.py::test_generator project error: the test is a generator, and purba does not \
iterate it
test_refused.py::test_awaits_in_all project error: ${all}
test_refused.py::test_returns project error: ${returned}
test_refused.py::test_runs_a_loop_in_an_input project error: nested raised RuntimeError: \
asyncio.run at test_refused.py:22 opens ${loop}
    raised in nested() at test_refused.py:22
test_refused.py::test_runs_a_loop raised: RuntimeError: asyncio.run at test_refused.py:30 opens \
${loop}
test_refused.py::test_forgets_an_await project error: ${forgot}
test_refused.py::test_runs_the_loop_of_the_case raised: RuntimeError: loop.run_until_complete at \
test_refused.py:40 runs ${loop}
7 cases: 2 raised, 5 blocked; 5 project errors
LINES
}

@test "a type checker reads what an async fixture and an async stock give, from the wheel" {
  local purelib
  # ty 0.0.113 finds no site-packages in a free-threaded Python that is no
  # venv. ty reads an empty venv instead, and finds purba on the search path.
  purelib=$(python -c 'import sysconfig; print(sysconfig.get_path("purelib"))')
  python -m venv ../empty

  run -0 ty check --python ../empty --extra-search-path "${purelib}" typed.py
  run -1 ty check --output-format concise --python ../empty --extra-search-path "${purelib}" \
    mistyped.py

  [[ "${output}" == *'mistyped.py:5:'*'error[invalid-parameter-default]'* ]] || false
  [[ "${output}" == *'mistyped.py:8:'*'error[no-matching-overload]'* ]] || false
  [[ "${output}" == *'Found 2 diagnostics'* ]]
}

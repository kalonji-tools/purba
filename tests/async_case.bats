#   the decisions, in docs/decisions: purba runs an async case on a loop of its
#   own; purba runs an async test, and designs it before version 1; execution
#   refuses an async fixture in a sync test. Some names are too long for a line.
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
    raised in double() at own.py:30
test_outcomes.py::test_awaits_in_expectations raised: ValueError: below zero
    raised in double() at own.py:30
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
      raised in double() at own.py:30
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
    raised in exits() at test_leaves.py:12
test_leaves.py::test_stops_the_loop raised: RuntimeError: Event loop stopped before Future \
completed.
test_leaves.py::test_breaks_the_loop raised: ValueError: the queue is gone
    raised in select() at test_leaves.py:32
test_leaves.py::test_cancels_itself raised: CancelledError:
test_leaves.py::test_cancels_itself_late passed
test_leaves.py::test_leaves_a_task passed
test_leaves.py::test_leaves_one_that_goes_on passed
test_leaves.py::test_runs_a_thread passed
test_leaves.py::test_leaves_a_generator passed
9 cases: 5 passed, 4 raised
LINES
  diff -u - ../log.txt <<'LINES'
Notes.discard ['exits']
Notes.discard ['stops']
Notes.discard ['cancels']
Notes.discard ['late']
Notes.discard ['leaves']
ticks ends
Notes.discard ['goes on']
goes_on goes on
Notes.discard ['a generator']
rows ends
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

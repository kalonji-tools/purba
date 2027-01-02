#   the decision:
# docs/decisions/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md
#   the decision:  docs/decisions/a-case-may-run-for-60-s-by-default.md
#   the decision:  docs/decisions/purba-stops-a-test-that-runs-past-a-time-limit.md
#   the decision:  docs/decisions/purba-waits-in-one-loop-and-the-guard-holds-the-clock.md
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0
load held_output.sh
load terminal.sh

# What the line adds when purba killed the process.
setup() {
  KILLED='; it went on when asked to stop, so purba killed it'
}

# Runs each module of tests/timeout beside the others, and three of them in one run, since a
# process that purba kills takes 12 seconds. The modules that share a library go in one run
# too. The starts are apart, so that no load runs past the limit on a slow machine.
setup_file() {
  local module
  for module in "${BATS_TEST_DIRNAME}"/timeout/test_*.py; do
    module=$(basename "${module}" .py)
    [[ "${module}" != test_library_* ]] || continue
    runs "${module}" "${module}.py" 3>&- &
    sleep 0.3
  done
  runs three_modules 'test_atexit.py | test_load.py | test_signals.py' 3>&- &
  runs library \
    'test_library_a.py | test_library_b.py | test_library_c.py | test_library_d.py' 3>&- &
  wait
}

# Runs `purba <query>` in a copy of tests/timeout, where the limit is 2 seconds. The folder
# <name> then also holds what purba wrote, in `out` and `err`, its exit `code`, the whole
# seconds that it `took`, and the folder `tmp` for temporary files.
#
#   runs <name> <query>
runs() {
  local folder="${BATS_FILE_TMPDIR:?set by bats}/$1"
  mkdir -p "${folder}/tmp" "${folder}/home"
  cp -R "${BATS_TEST_DIRNAME}/timeout" "${folder}/run"
  cd "${folder}/run" || return
  # `pdb` runs each line of a `.pdbrc` in the home folder.
  export TMPDIR="${folder}/tmp" HOME="${folder}/home"
  local code=0
  SECONDS=0
  if [[ "$1" == test_side_by_side ]]; then
    export PURBA_CASES_AT_ONCE=3
  fi
  if [[ "$1" == test_debugger* ]]; then
    PAUSE=3 typing 'c c c' purba "$2" >../out 2>../err || code=$?
  else
    bounded "$2" >../out 2>../err || code=$?
  fi
  echo "${code}" >../code
  echo "${SECONDS}" >../took
}

# Runs purba, which gets a SIGALRM after a minute. The guard then ends the rest of the run.
bounded() {
  local purba
  purba=$(command -v purba)
  # `bats --jobs` ignores the signal.
  "${purba%/*}/python" -c 'import os, signal, sys
signal.signal(signal.SIGALRM, signal.SIG_DFL)
signal.alarm(60)
os.execv(sys.argv[1], sys.argv[1:])' "${purba}" "$@"
}

# Checks that the run <name> exited with <code>, that it printed the lines of stdin above
# the line `rerun`, and that it left no temporary file.
#
#   printed <name> <code>
printed() {
  local folder="${BATS_FILE_TMPDIR}/$1" out
  out=$(sed -E '/^(rerun|--random-seed) /d; s/\(pid [0-9]+:/(pid N:/' "${folder}/out") || return 1
  diff -u - <(printf '%s\n' "${out}") || return 1
  diff -u /dev/null "${folder}/err" || return 1
  rmdir "${folder}/tmp" || return 1
  [[ "$(<"${folder}/code")" == "$2" ]]
}

# Makes a project whose settings are the lines <setting>, and `test_it.py`, whose one test
# runs for 1.5 seconds. The lines of stdin stand above the test.
project() {
  mkdir "${BATS_TEST_TMPDIR:?set by bats}/project"
  cd "${BATS_TEST_TMPDIR}/project" || return
  printf '%s\n' '[tool.purba]' "$@" >pyproject.toml
  {
    printf '%s\n' 'import time'
    cat
    printf '%s\n' 'def test_waits():' '    time.sleep(1.5)' '    assert 1 == 1'
  } >test_it.py
}

# Checks that purba stops before any test, with <stderr> alone.
refuses() {
  local words=$1
  shift
  run -3 --separate-stderr "$@"
  diff -u - <(printf '%s\n' "${stderr}") <<<"${words}" || return 1
  [[ -z "${output}" ]]
}

# Runs `purba test_stands.py`, whose lines are stdin, under a limit of 2 seconds. Once the
# file `../marker` exists, it stops the run for 4 seconds with a Ctrl-Z, or with `alone` it
# stops purba alone. When the file `../ended` exists after them, it makes the file
# `../ended-before`.
stands() {
  mkdir "${BATS_TEST_TMPDIR:?set by bats}/project"
  cd "${BATS_TEST_TMPDIR}/project" || return
  printf '%s\n' '[tool.purba]' 'timeout = "2 s"' >pyproject.toml
  cat >test_stands.py
  local purba
  purba=$(command -v purba)
  "${purba%/*}/python" - "${purba}" "$@" <<'PY'
import os, signal, subprocess, sys, time

purba, *alone = sys.argv[1:]
child = subprocess.Popen([purba, "test_stands.py"], process_group=0)
deadline = time.monotonic() + 20
while not os.path.exists("../marker"):
    if time.monotonic() > deadline:
        os.killpg(child.pid, signal.SIGKILL)
        sys.exit("the test never wrote the marker")
    time.sleep(0.01)
if alone:
    os.kill(child.pid, signal.SIGSTOP)
else:
    os.killpg(child.pid, signal.SIGTSTP)
time.sleep(4)
if os.path.exists("../ended"):
    open("../ended-before", "w").close()
os.killpg(child.pid, signal.SIGCONT)
try:
    sys.exit(child.wait(30))
except subprocess.TimeoutExpired:
    os.killpg(child.pid, signal.SIGKILL)
    sys.exit("purba lived 30 seconds after the SIGCONT")
PY
}

@test "a test, an input, a catch and a loop past the time limit end at the ask, and the undo runs" {
  printed test_asks 4 <<'LINES'
test_asks.py::test_sleeps timed out: 2 s
    in test_sleeps() at test_asks.py:10
test_asks.py::test_takes_the_rows passed
test_asks.py::test_input timed out: 2 s
    in slow_input() at own.py:39
test_asks.py::test_catches timed out: 2 s
    in catches() at own.py:51
    in test_catches() at test_asks.py:23
test_asks.py::test_computes timed out: 2 s
    in test_computes() at test_asks.py:29
test_asks.py::test_ends passed
6 cases: 2 passed, 4 timed out
LINES
  [[ "$(<"${BATS_FILE_TMPDIR}/test_asks/caught")" == KeyboardInterrupt ]]
}

@test "each case that runs side by side has a clock of its own, and its own lines" {
  printed test_side_by_side 4 <<'LINES'
test_side_by_side.py::test_hangs timed out: 2 s
    in hangs() at test_side_by_side.py:16
    in test_hangs() at test_side_by_side.py:23
    wrote:
      the first one
      the cleanup of the first one
test_side_by_side.py::test_ends passed
test_side_by_side.py::test_hangs_too timed out: 2 s
    in hangs() at test_side_by_side.py:16
    in test_hangs_too() at test_side_by_side.py:33
    wrote:
      the second one
      the cleanup of the second one
test_side_by_side.py::test_starts_later passed
4 cases: 2 passed, 2 timed out
LINES
  # Each of the two that hang started before the limit of either passed.
  diff -u - "${BATS_FILE_TMPDIR}/test_side_by_side/seen" < <(printf '%s\n' starts starts ends ends)
}

@test "a test that fails or raises after the ask is timed out, and no except Exception catches it" {
  printed test_then 4 <<'LINES'
test_then.py::test_fails_after_the_ask timed out: 2 s
    in catches() at own.py:51
    in test_fails_after_the_ask() at test_then.py:7
test_then.py::test_raises_after_the_ask timed out: 2 s
    in catches() at own.py:51
    in test_raises_after_the_ask() at test_then.py:11
test_then.py::test_catches_each_exception timed out: 2 s
    in test_catches_each_exception() at test_then.py:19
3 cases: 3 timed out
LINES
}

@test "an async test past the time limit ends at the ask in each place, and its undo runs" {
  printed test_async 4 <<'LINES'
test_async.py::test_awaits timed out: 2 s
    in sleeps() at test_async.py:12
    in test_awaits() at test_async.py:20
test_async.py::test_holds_the_loop timed out: 2 s
    in test_holds_the_loop() at test_async.py:33
test_async.py::test_starts_a_task_that_holds_the_loop timed out: 2 s
    in holds() at test_async.py:41
test_async.py::test_input timed out: 2 s
    in sleeps() at test_async.py:12
test_async.py::test_group timed out: 2 s
    in test_group() at test_async.py:55
test_async.py::test_fingerprint timed out: 2 s
    in sleeps() at test_async.py:12
    in fingerprint() at test_async.py:69
    in test_fingerprint() at test_async.py:74
test_async.py::test_undoes_late timed out: 2 s
    in discard() at test_async.py:80
test_async.py::test_for timed out: 2 s
    in sleeps() at test_async.py:12
    in numbers() at test_async.py:93
    in test_for() at test_async.py:97
test_async.py::test_waits_as_a_callback_holds_the_loop timed out: 2 s
    in spins() at test_async.py:102
test_async.py::test_takes_the_rows passed
10 cases: 1 passed, 9 timed out
LINES
  # What a cleanup or an undo leaves as its last await ends.
  local left
  for left in cleaned let_go discarded undone; do
    [[ -e "${BATS_FILE_TMPDIR}/test_async/${left}" ]] || return 1
  done
}

@test "an async test that catches the cancel and goes on is killed 10 seconds later" {
  printed test_async_goes_on 4 <<LINES
test_async_goes_on.py::test_goes_on timed out: 2 s${KILLED}
    in goes_on() at test_async_goes_on.py:7
    in test_goes_on() at test_async_goes_on.py:13
test_async_goes_on.py::test_ends passed
2 cases: 1 passed, 1 timed out
LINES
}

@test "the rerun line of a run counts each case that timed out, and .purba/failed.q names it" {
  local folder="${BATS_FILE_TMPDIR}/test_goes_on"

  run -0 tail -n 2 "${folder}/out"
  diff -u - <(printf '%s\n' "${output}") <<'LINES'
rerun 1 timed out, 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  diff -u - "${folder}/run/.purba/failed.q" <<'LINES'
test_goes_on.py::test_goes_on | test_goes_on.py::test_takes_the_rows
LINES
}

@test "a test that goes on after the ask is killed 10 seconds later, and its stock is unchecked" {
  printed test_goes_on 4 <<LINES
test_goes_on.py::test_goes_on timed out: 2 s${KILLED}
    in goes_on() at own.py:61
    in test_goes_on() at test_goes_on.py:9
test_goes_on.py::test_takes_the_rows blocked: test_goes_on.py::test_goes_on left Rows unchecked
test_goes_on.py::test_ends passed
3 cases: 1 passed, 1 timed out, 1 blocked
LINES
  (($(<"${BATS_FILE_TMPDIR}/test_goes_on/took") >= 11))
}

@test "a test that is killed leaves no shared stock unchecked, and the next test takes it" {
  printed test_goes_on_shared 4 <<LINES
test_goes_on_shared.py::test_goes_on timed out: 2 s${KILLED}
    in goes_on() at own.py:61
    in test_goes_on() at test_goes_on_shared.py:22
test_goes_on_shared.py::test_goes_on project error: [stock-left-changed] Rows after the case: give \
test_goes_on a stock of its own on Rows, which undoes the change
    expected  ''
    reading   'left by test_goes_on'
test_goes_on_shared.py::test_takes_the_rows passed
2 cases: 1 passed, 1 timed out; 1 project error
LINES
}

@test "a test in C code past the time limit is killed, and the line names its calls" {
  printed test_c_code 4 <<LINES
test_c_code.py::test_runs_c_code timed out: 2 s${KILLED}
    in runs_c_code() at own.py:45
    in test_runs_c_code() at test_c_code.py:5
1 case: 1 timed out
LINES
}

@test "a SIGUSR1 ends the test that sends it, and one that blocks it is killed with no call" {
  printed test_blocks 4 <<LINES
test_blocks.py::test_sends_itself_the_signal raised: its process died by SIGUSR1
test_blocks.py::test_blocks_the_signal timed out: 2 s${KILLED}
2 cases: 1 raised, 1 timed out
LINES
}

@test "a module's own handler of SIGUSR1 hears its signals, and a test past the limit is killed" {
  printed test_handles 4 <<LINES
test_handles.py::test_hears_its_own_signal passed
test_handles.py::test_sleeps timed out: 2 s${KILLED}
2 cases: 1 passed, 1 timed out
LINES
}

@test "an undo at work at the ask runs to its end, and one that never ends is killed" {
  printed test_undo 4 <<LINES
test_undo.py::test_undoes_late timed out: 2 s
    in restore() at own.py:29
test_undo.py::test_undo_hangs timed out: 2 s${KILLED}
    in runs_c_code() at own.py:45
    in restore() at own.py:35
test_undo.py::test_takes_the_stuck_rows blocked: \
test_undo.py::test_undo_hangs left StuckRows unchecked
test_undo.py::test_takes_the_rows passed
4 cases: 1 passed, 2 timed out, 1 blocked
LINES
  [[ ! -s "${BATS_FILE_TMPDIR}/test_undo/rows" ]]
}

@test "a load past the time limit is a project error, and blocks each test of the module" {
  printed test_load 4 <<'LINES'
test_load.py project error: its load ran past 2 s
    in <module>() at test_load.py:3
test_load.py::test_never_runs blocked: test_load.py did not load
1 case: 1 blocked; 1 project error
LINES
}

@test "a case, a load and an end past the time limit show what each wrote, also after the ask" {
  steady <"${BATS_FILE_TMPDIR}/test_writes/out" >"${BATS_FILE_TMPDIR}/test_writes/steady"
  mv "${BATS_FILE_TMPDIR}/test_writes/steady" "${BATS_FILE_TMPDIR}/test_writes/out"
  printed test_writes 4 <<LINES || false
test_writes.py::test_waits timed out: 2 s
    in test_waits() at test_writes.py:11
    wrote:
      before the ask
test_writes.py::test_waits_in_a_del timed out: 2 s
    in __del__() at test_writes.py:6
    in test_waits_in_a_del() at test_writes.py:19
    wrote:
      before the ask
      Exception ignored …
      KeyboardInterrupt: purba stopped this at its time limit
      after the ask
test_writes.py::test_goes_on timed out: 2 s${KILLED}
    in test_goes_on() at test_writes.py:30
    wrote:
      before the ask
      after the ask: purba stopped this at its time limit
test_writes.py::test_passes passed
4 cases: 1 passed, 3 timed out
LINES
  printed test_writes_in_the_load 4 <<'LINES' || false
test_writes_in_the_load.py project error: its load ran past 2 s
    in <module>() at test_writes_in_the_load.py:4
    wrote:
      of the load
test_writes_in_the_load.py::test_passes blocked: test_writes_in_the_load.py did not load
1 case: 1 blocked; 1 project error
LINES
  printed test_writes_at_the_end 4 <<'LINES'
test_writes_at_the_end.py::test_passes passed
test_writes_at_the_end.py project error: Python's exit ran past 2 s
    in ends() at test_writes_at_the_end.py:8
    wrote:
      of the end
1 case: 1 passed; 1 project error
LINES
}

@test "a load in C code past the time limit is killed" {
  printed test_load_c 4 <<LINES
test_load_c.py project error: its load ran past 2 s${KILLED}
    in runs_c_code() at own.py:45
    in <module>() at test_load_c.py:3
test_load_c.py::test_never_runs blocked: test_load_c.py did not load
1 case: 1 blocked; 1 project error
LINES
}

@test "a load that catches the ask and ends is a project error too" {
  printed test_load_catches 4 <<'LINES'
test_load_catches.py project error: its load ran past 2 s
    in catches() at own.py:51
    in <module>() at test_load_catches.py:3
test_load_catches.py::test_never_runs blocked: test_load_catches.py did not load
1 case: 1 blocked; 1 project error
LINES
}

# A holder that loads the library waits for the limit too, and then the load of the module does.
@test "a library past the time limit is a project error of its module, and no later case stops" {
  printed library 4 <<LINES || false
test_library_a.py::test_passes passed
test_library_b.py project error: its load ran past 2 s
    in <module>() at catches.py:6
    in <module>() at test_library_b.py:2
test_library_b.py::test_never_runs blocked: test_library_b.py did not load
test_library_c.py project error: its load ran past 2 s${KILLED}
    in <module>() at goes_on.py:7
    in <module>() at test_library_c.py:2
test_library_c.py::test_never_runs blocked: test_library_c.py did not load
test_library_d.py::test_passes passed
4 cases: 2 passed, 2 blocked; 2 project errors
LINES
  diff -u - "${BATS_FILE_TMPDIR}/library/loads" <<'LINES'
first
catches
catches
goes_on
goes_on
LINES
}

# The library blocks the signal of the limit, so its import ends. Only the clock shows that it
# ran past the limit.
@test "modules share no library whose import ended past the time limit" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' '[tool.purba]' 'timeout = "1 s"' >pyproject.toml
  printf '%s\n' 'import signal, time' \
    'signal.pthread_sigmask(signal.SIG_BLOCK, [signal.SIGUSR1])' 'time.sleep(1.5)' >masks.py
  printf '%s\n' 'import masks' 'def test_one():' '    assert masks.__name__ == "masks"' |
    tee test_a.py >test_b.py

  run -4 --separate-stderr purba --random-seed 81

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_a.py project error: its load ran past 1 s
test_a.py::test_one blocked: test_a.py did not load
test_b.py project error: its load ran past 1 s
test_b.py::test_one blocked: test_b.py did not load
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "one clock covers the input and the body of a test, and a replay and a reading have others" {
  printed test_clocks 4 <<'LINES'
test_clocks.py::test_input_and_body timed out: 2 s
    in test_input_and_body() at test_clocks.py:16
test_clocks.py::test_case_and_replay passed
test_clocks.py::test_case_and_reading passed
3 cases: 2 passed, 1 timed out
LINES
}

@test "a load in the process of a test has the time limit of the run, and the test then a new one" {
  printed test_reload 0 <<'LINES'
test_reload.py::test_with_a_comment passed
test_reload.py::test_waits_after_the_load passed
2 cases: 2 passed
LINES
}

@test "after a load and an end past the time limit, the next module runs" {
  printed three_modules 4 <<'LINES'
test_atexit.py::test_ends passed
test_atexit.py project error: Python's exit ran past 2 s
    in flush() at test_atexit.py:11
test_load.py project error: its load ran past 2 s
    in <module>() at test_load.py:3
test_load.py::test_never_runs blocked: test_load.py did not load
test_signals.py::test_starts_a_program_that_the_signal_ends passed
test_signals.py::test_registers_faulthandler_for_the_signal passed
4 cases: 3 passed, 1 blocked; 2 project errors
LINES
}

@test "a test whose own process loads the module past the time limit is timed out" {
  printed test_load_again 4 <<'LINES'
test_load_again.py::test_never_runs timed out: 2 s
    in <module>() at test_load_again.py:11
    wrote:
      the second load waits
1 case: 1 timed out
LINES
}

@test "an atexit function of a module past the time limit is a project error of the module" {
  printed test_atexit 4 <<'LINES'
test_atexit.py::test_ends passed
test_atexit.py project error: Python's exit ran past 2 s
    in flush() at test_atexit.py:11
1 case: 1 passed; 1 project error
LINES
}

@test "an atexit function of a module in C code past the time limit is killed" {
  printed test_atexit_c 4 <<LINES
test_atexit_c.py::test_ends passed
test_atexit_c.py project error: Python's exit ran past 2 s${KILLED}
    in runs_c_code() at own.py:45
    in flush() at test_atexit_c.py:12
1 case: 1 passed; 1 project error
LINES
}

@test "a test whose thread or atexit function runs past the time limit is timed out with no call" {
  printed test_after 4 <<'LINES'
test_after.py::test_leaves_a_thread timed out: 2 s
test_after.py::test_leaves_an_atexit_function timed out: 2 s
test_after.py::test_ends passed
3 cases: 1 passed, 2 timed out
LINES
}

@test "a replay past the time limit ends its test, and the line names the expectation" {
  printed test_replay 4 <<LINES
test_replay.py::test_replay_sleeps timed out: 2 s
    as purba ran the test again, for assert sleeps(run == 2) == 1 alone
    in sleeps() at test_replay.py:8
    in test_replay_sleeps() at test_replay.py:21
test_replay.py::test_replay_goes_on timed out: 2 s${KILLED}
    as purba ran the test again, for assert catches_each(run == 2) == 1 alone
    in goes_on() at own.py:61
    in catches_each() at test_replay.py:14
    in test_replay_goes_on() at test_replay.py:27
test_replay.py::test_replay_under_a_comment timed out: 1 s
    as purba ran the test again, for assert sleeps(run == 2) == 1 alone
    in sleeps() at test_replay.py:8
    in test_replay_under_a_comment() at test_replay.py:34
test_replay.py::test_extra_run_sleeps timed out: 2 s
    as purba ran the test again, up to assert len(seen) + sleeps(run == 3) == 1
    in sleeps() at test_replay.py:8
    in test_extra_run_sleeps() at test_replay.py:42
4 cases: 4 timed out
LINES
}

@test "a reading alone past the time limit ends its test, and the line names the expectation" {
  printed test_reader 4 <<LINES
test_reader.py::test_reader_sleeps timed out: 2 s
    as purba read assert got() == 1 alone
    in got() at test_reader.py:15
    in test_reader_sleeps() at test_reader.py:19
test_reader.py::test_reader_goes_on timed out: 2 s${KILLED}
    as purba read assert got() == 1 alone
    in goes_on() at own.py:61
    in got() at test_reader.py:27
    in test_reader_goes_on() at test_reader.py:31
test_reader.py::test_takes_the_rows passed
test_reader.py::test_reader_under_a_comment timed out: 1 s
    as purba read assert got() == 1 alone
    in got() at test_reader.py:45
    in test_reader_under_a_comment() at test_reader.py:49
4 cases: 1 passed, 3 timed out
LINES
}

@test "a fork hook of a module past the time limit ends its test" {
  printed test_hooks 4 <<'LINES'
test_hooks.py::test_never_starts timed out: 2 s
    in hook() at test_hooks.py:14
test_hooks.py::test_reads_two timed out: 2 s
    as purba read assert n == 1 alone
    in hook() at test_hooks.py:14
    in test_reads_two() at test_hooks.py:26
test_hooks.py::test_ends passed
3 cases: 1 passed, 2 timed out
LINES
}

@test "a comment gives its test a longer or a shorter time limit than the run has" {
  printed test_comment 4 <<'LINES'
test_comment.py::test_may_run_longer passed
test_comment.py::test_writes_no_space passed
test_comment.py::test_may_run_less::none passed
test_comment.py::test_may_run_less::minute timed out: 1 s
    in test_may_run_less() at test_comment.py:20
test_comment.py::test_may_run_less::hour timed out: 1 s
    in test_may_run_less() at test_comment.py:20
test_comment.py::test_has_the_limit_of_the_run timed out: 2 s
    in test_has_the_limit_of_the_run() at test_comment.py:30
6 cases: 3 passed, 3 timed out
LINES
}

@test "a known failure past the time limit is timed out" {
  printed test_known 4 <<'LINES'
test_known.py::test_known_failure timed out: 2 s
    in test_known_failure() at test_known.py:6
1 case: 1 timed out
LINES
}

@test "the calls of a timed out test print in Unicode, and only the 100 innermost" {
  local row deep=''
  for ((row = 1; row < 100; row++)); do
    deep+=$'    in deep() at test_rows.py:17\n'
  done

  printed test_rows 4 <<LINES
test_rows.py::test_calls_a_name_beyond_ascii timed out: 2 s
    in wärtet() at test_rows.py:5
    in test_calls_a_name_beyond_ascii() at test_rows.py:10
test_rows.py::test_goes_deep timed out: 2 s
    in deep() at test_rows.py:15
${deep}2 cases: 2 timed out
LINES
}

@test "a SIGUSR1 that a test sends to a program or to its own handler arrives" {
  printed test_signals 0 <<'LINES'
test_signals.py::test_starts_a_program_that_the_signal_ends passed
test_signals.py::test_registers_faulthandler_for_the_signal passed
2 cases: 2 passed
LINES
}

@test "a program that a timed out test waits for ends, by the test or by purba" {
  printed test_children 4 <<LINES
test_children.py::test_run timed out: 2 s
    in test_run() at test_children.py:5
test_children.py::test_popen timed out: 2 s
    in test_popen() at test_children.py:9
test_children.py::test_popen project error: [process-left-alive] the case left a process alive \
(pid N: sleep 62), which is ended
2 cases: 2 timed out; 1 project error
LINES
}

@test "a test that calls a debugger has no time limit from then on, and the next test has one" {
  run -0 grep -E '^(4 cases|    in |test_.* timed out)' "${BATS_FILE_TMPDIR}/test_debugger/out"
  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_debugger.py::test_calls_no_debugger timed out: 2 s
    in test_calls_no_debugger() at test_debugger.py:33
4 cases: 3 passed, 1 timed out
LINES
}

@test "after a load that calls a debugger, no test of the module has a time limit" {
  run -0 tail -n 1 "${BATS_FILE_TMPDIR}/test_debugger_load/out"
  [[ "${output}" == '1 case: 1 passed' ]]
}

@test "a debugger that starts before purba takes the time limit from each test" {
  project 'timeout = "1 s"' </dev/null
  local purba
  purba=$(command -v purba)

  # `pdb` looks for the file of a breakpoint on `sys.path`.
  run -0 env PYTHONPATH=. "${purba%/*}/python" -m pdb -c 'break test_it.py:3' -c continue \
    "${purba}" <<'PDB'
continue
quit
PDB
  [[ "${output}" == *'test_it.py(3)test_waits()'*'1 case: 1 passed'* ]] || false

  # The debugger of this folder replaces `os.fork`.
  run -0 env PYTHONPATH="${BATS_TEST_DIRNAME}/debugger/follower" purba
  [[ "${output}" == *'1 case: 1 passed' ]]
}

@test "a debugger of the tester's own has no time limit, also where purba has no terminal" {
  printed test_own_debugger 0 <<'LINES'
test_own_debugger.py::test_waits_longer_than_the_limit passed
1 case: 1 passed
LINES
}

@test "a breakpoint() that PYTHONBREAKPOINT=0 switches off keeps the time limit" {
  printed test_no_debugger 4 <<'LINES'
test_no_debugger.py::test_breakpoint_that_does_nothing timed out: 2 s
    in test_breakpoint_that_does_nothing() at test_no_debugger.py:10
1 case: 1 timed out
LINES
}

@test "the time that a Ctrl-Z holds a run does not count" {
  run -0 --separate-stderr stands <<'PY'
import time
from pathlib import Path


def test_naps():
    Path("../marker").touch()
    # On macOS, a sleep of 0.01 seconds can take 0.045 seconds.
    for _ in range(5):
        time.sleep(0.1)
    assert 1 == 1
PY

  [[ "${output}" == $'test_stands.py::test_naps passed\n1 case: 1 passed' ]] || false
  [[ -z "${stderr}" ]]
}

@test "the time that a test waits for purba to take its result does not count" {
  run -1 --separate-stderr stands alone <<'PY'
import time
from pathlib import Path


def test_hands_in():
    Path("../marker").touch()
    time.sleep(0.3)
    assert "a" * 400_000 == "b"
PY

  [[ "${lines[0]}" == 'test_stands.py::test_hands_in failed' ]] || false
  [[ -z "${stderr}" ]]
}

@test "a test that hangs as purba stands still ends at its time limit" {
  run -4 --separate-stderr stands alone <<'PY'
import time
from pathlib import Path


def test_sleeps():
    Path("../marker").touch()
    try:
        time.sleep(60)
    finally:
        Path("../ended").touch()
    assert 1 == 1
PY

  [[ "${lines[0]}" == 'test_stands.py::test_sleeps timed out: 2 s' ]] || false
  [[ -z "${stderr}" ]] || false
  [[ -e "${BATS_TEST_TMPDIR}/ended-before" ]]
}

@test "a comment beats the flag, which beats the variable, which beats the project's file" {
  project 'timeout = "1 s"' </dev/null
  local late=$'test_it.py::test_waits timed out: 1 s\n    in test_waits() at test_it.py:3'

  run -4 purba
  [[ "${output}" == "${late}"* ]] || false
  run -0 env PURBA_TIMEOUT=60s purba
  run -4 env PURBA_TIMEOUT= purba
  run -4 env PURBA_TIMEOUT=60s purba --timeout 1s
  [[ "${output}" == "${late}"* ]] || false
  run -0 env PURBA_TIMEOUT=1s purba test_it.py --timeout=60s

  cd ..
  rm -r project
  project <<<'# purba: timeout[60 s]'
  run -0 purba --timeout 1s
}

@test "a wrong time limit on the command line or in the environment is an invocation error" {
  project </dev/null
  local error='purba: invocation error:'
  local must='must be a whole number of seconds, 1 or more, with its unit' wrong

  for wrong in 0 0s 1.5s 1m -1s abc; do
    refuses "${error} --timeout ${must}, not ${wrong}: pass --timeout 60s" \
      purba --timeout "${wrong}"
    refuses "${error} PURBA_TIMEOUT ${must}, not ${wrong}: set PURBA_TIMEOUT=60s" \
      env PURBA_TIMEOUT="${wrong}" purba
  done
  refuses "${error} --timeout ${must}, not 90: pass --timeout 90s" purba --timeout=90
  refuses "${error} --timeout ${must}: pass --timeout 60s" purba --timeout
  refuses "${error} PURBA_TIMEOUTS is no variable of purba; the nearest is PURBA_TIMEOUT" \
    env PURBA_TIMEOUTS=60s purba
  local usage='usage: purba [--random-seed <number>] [--timeout <number>s] '
  usage+='[--cases-at-once <number>] [--passed-output] [<query>]'
  refuses "${error} ${usage}" purba --timeout 1s --timeout 1s
}

@test "a wrong time limit in the project's file is a project error, and no test runs" {
  local must='must be a whole number of seconds, 1 or more, with its unit' wrong shown meant
  project </dev/null

  while read -r wrong shown meant; do
    printf '%s\n' '[tool.purba]' "timeout = ${wrong//_/ }" >pyproject.toml
    run -4 --separate-stderr purba
    diff -u - <(printf '%s\n' "${output}") <<LINES
pyproject.toml project error: timeout under [tool.purba] ${must}, not ${shown//_/ }: \
write timeout = "${meant} s"
0 cases; 1 project error
LINES
    [[ -z "${stderr}" ]] || false
  done <<'VALUES'
90 90 90
"90" "90" 90
0 0 60
"0_s" "0_s" 60
1.5 1.5 60
"1_min" "1_min" 60
true a_boolean 60
[60] a_list 60
VALUES
}

@test "a wrong time limit above a test refuses that test, and the others run" {
  project <<'PY'
# purba: timeout[5 min]
def test_refused():
    assert 1 == 1


PY

  run -4 --separate-stderr purba

  local words='timeout at line 2 must be a whole number of seconds, 1 or more, with its unit, '
  words+='not 5 min: write # purba: timeout[60 s]'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_it.py::test_refused project error: ${words}
test_it.py::test_waits passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "an interrupted run names the typed --timeout in its rerun line" {
  project <<'PY'
import os
import signal

PURBA = os.getppid()


def test_interrupts():
    os.kill(PURBA, signal.SIGTERM)
    time.sleep(1)
    assert 1 == 1


PY

  # SIGTERM, since `bats --jobs` ignores SIGINT.
  run -143 --separate-stderr purba --timeout 30s test_it.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_it.py::test_interrupts interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_it.py --timeout 30s --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

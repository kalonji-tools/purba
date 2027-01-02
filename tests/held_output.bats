#   the decisions, in docs/decisions: purba hides what a case wrote; what a case wrote prints
#   under its line; a test's stdout and stderr are never a terminal. Each name is too long
#   for a line.
#
# What purba shows of the text of a case or of a load, in the modules of tests/held_output.
# The word HIDDEN stands in each text that never prints. Each case but the last
# matches the exit code and the whole stdout and stderr.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0
load held_output.sh
load terminal.sh

setup() {
  cp -R "${BATS_TEST_DIRNAME}/held_output" "${BATS_TEST_TMPDIR:?set by bats}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return
  repeats='--random-seed 81 repeats any random values of this run'
  struck='purba: interrupt: SIGTERM; a second interrupt exits at once'
}

@test "a case that counts against the run shows its text last, and each other case hides it" {
  run -1 --separate-stderr purba test_counts.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_counts.py::test_passes passed
test_counts.py::test_fails failed
    assert got == 2
      expected  2
      reading   1
    wrote:
      to stdout first
      to stderr second
      to stdout third
      from a child
test_counts.py::test_known_failure known failure: the shop rounds down
test_counts.py::test_raises raised: ValueError: no
    wrote:
      before the raise
test_counts.py::test_states_nothing project error: [no-expectation] no expectation stated
    wrote:
      before the end
test_counts.py::test_dies raised: its process exited 3 before its outcome
    ⚠ line 40 reads the private name _exit
    wrote:
      before the exit
6 cases: 1 passed, 1 failed, 2 raised, 1 known failure, 1 blocked; 1 project error
rerun 1 failed, 2 raised, 1 blocked: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

@test "a pass and a known failure show their whole text where CPython itself wrote in it" {
  run -0 --separate-stderr purba test_cpython.py

  local warned='made.py:1: SyntaxWarning: "is" with '\''int'\'' literal. Did you mean "=="?'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_cpython.py::test_passes passed
    wrote:
      before the source
      ${warned}
test_cpython.py::test_known_failure known failure: the shop rounds down
    wrote:
      ${warned}
test_cpython.py::test_passes_later passed
3 cases: 2 passed, 1 known failure
LINES
  [[ -z "${stderr}" ]]
}

@test "a pass beside a project error shows its text after the line of that error" {
  run -4 --separate-stderr purba test_beside.py

  screen_is <<LINES || false
test_beside.py::test_passes passed
test_beside.py::test_passes project error: thread worker raised OSError: disk full
    wrote:
      before the thread
      Exception in thread worker:
      OSError: disk full
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

# `cat -e` shows `\r` as `^M`, the escape as `^[`, the byte 0xff as `M-^?`, and each end of a
# line as `$`.
@test "each byte prints as it is, set in after a carriage return, and a colour ends with it" {
  run -4 --separate-stderr purba test_bytes.py

  output=$(LC_ALL=C cat -e <<<"${output}")
  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_bytes.py::test_leaves_a_colour_on raised: ValueError: no$
    wrote:$
      ^[[31mred, with no newline^[[0m$
test_bytes.py::test_writes_carriage_returns raised: ValueError: no$
    wrote:$
      row 1^M      row 2^M      row 3$
      $
      test_bytes.py::test_other passed$
test_bytes.py::test_writes_no_utf_8 raised: ValueError: no$
    wrote:$
      M-^?$
3 cases: 3 raised$
rerun 3 raised: purba @.purba/failed.q --random-seed 81$
--random-seed 81 repeats any random values of this run$
LINES
  [[ -z "${stderr}" ]]
}

@test "a test reads an empty stdin, and writes to no terminal, in a terminal and out of one" {
  # This test alone goes first, since a test that reads a terminal waits for a line.
  run -0 typing '' purba test_streams.py::test_no_stream_is_a_terminal

  local passed
  passed=$'test_streams.py::test_no_stream_is_a_terminal passed\n'
  passed+=$'test_streams.py::test_stdin_is_empty passed\n2 cases: 2 passed'

  run -0 typing '' purba test_streams.py

  diff -u - <(printf '%s\n' "${output}") <<<"${passed}" || false

  run -0 --separate-stderr purba test_streams.py <<<'a line for the test'

  diff -u - <(printf '%s\n' "${output}") <<<"${passed}" || false
  [[ -z "${stderr}" ]]
}

@test "a replay and a process that reads an expectation alone print nothing" {
  run -1 --separate-stderr purba test_reads_again.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_reads_again.py::test_reads_alone failed
    assert loud("third") == 2
      expected  2
      reading   1
    wrote:
      first
      second
      third
test_reads_again.py::test_replays failed
    assert loud("second") == 2
      expected  2
      reading   1
    wrote:
      the act
      first
      second
2 cases: 2 failed
rerun 2 failed: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

@test "the text of a load that fails stands under the line of its module" {
  run -4 --separate-stderr purba test_load_fails.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_load_fails.py project error: RuntimeError: no database
    at test_load_fails.py:5
    wrote:
      before the load fails
      as the module's process ends
test_load_fails.py::test_one blocked: test_load_fails.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_load_thread.py

  screen_is <<LINES || false
test_load_thread.py project error: thread loader raised OSError: disk full
    wrote:
      before the thread
      Exception in thread loader:
      OSError: disk full
test_load_thread.py::test_one passed
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

@test "the text of a load that passes prints alone where CPython wrote in it, and else hides" {
  run -0 --separate-stderr purba test_load_warns.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
the module says this
made.py:1: SyntaxWarning: "is" with 'int' literal. Did you mean "=="?
test_load_warns.py::test_one passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]] || false

  run -1 --separate-stderr purba test_load_passes.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_load_passes.py::test_passes passed
test_load_passes.py::test_fails failed
    assert got == 2
      expected  2
      reading   1
    wrote:
      of the case
2 cases: 1 passed, 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

@test "a load that a test's own process runs again adds nothing to the text of the test" {
  run -1 --separate-stderr purba test_load_again.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_load_again.py::test_fails failed
    assert got == 2
      expected  2
      reading   1
    wrote:
      of the case
1 case: 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

@test "a load that a test's own process runs again shows its text only where it fails" {
  run -0 --separate-stderr purba test_load_again_warns.py

  # CPython writes the warning in each load, and the text of the first one prints.
  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
made.py:1: SyntaxWarning: "is" with 'int' literal. Did you mean "=="?
test_load_again_warns.py::test_passes passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_load_again_fails.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_load_again_fails.py::test_one project error: RuntimeError: no database
    at test_load_again_fails.py:8
    wrote:
      before the load fails
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

@test "an interrupt shows the text of a load that a test's own process runs again" {
  run -143 --separate-stderr purba test_load_again_struck.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_load_again_struck.py::test_never_runs interrupted
    wrote:
      the second load waits
1 case: 1 interrupted
rerun: purba test_load_again_struck.py --random-seed 81
${repeats}
LINES
  [[ "${stderr}" == "${struck}" ]]
}

@test "a load that a test's own process runs again empties no file of the module's own" {
  printf 'before the run\n' >../app.log
  run -0 --separate-stderr purba test_load_own_stdout.py

  [[ "${output}" == $'test_load_own_stdout.py::test_passes passed\n1 case: 1 passed' ]] || false
  [[ -z "${stderr}" ]] || false
  diff -u - ../app.log <<'LINES'
before the run
of a load
of a load
LINES
}

@test "it shows no text of that load, also where the load points both streams at a file" {
  run -1 --separate-stderr purba test_load_leaves_both.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_load_leaves_both.py::test_fails failed
    assert got == 2
      expected  2
      reading   1
1 case: 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a load reads an empty stdin, and writes to no terminal, in a terminal and out of one" {
  local passed
  passed=$'test_load_streams.py::test_no_stream_is_a_terminal passed\n'
  passed+=$'test_load_streams.py::test_stdin_is_empty passed\n2 cases: 2 passed'

  run -0 typing '' purba test_load_streams.py

  diff -u - <(printf '%s\n' "${output}") <<<"${passed}" || false

  run -0 --separate-stderr purba test_load_streams.py <<<'a line for the load'

  diff -u - <(printf '%s\n' "${output}") <<<"${passed}" || false
  [[ -z "${stderr}" ]]
}

@test "what a module's own process writes as it ends prints alone where CPython wrote in it" {
  run -0 --separate-stderr purba test_module_ends.py

  local folder shown
  folder=$(pwd -P)
  # CPython words the first line of an ignored exception differently in each version.
  shown=$(sed -E 's/^(Exception ignored) .*/\1 …/' <<<"${output}")
  diff -u - <(printf '%s\n' "${shown}") <<LINES || false
test_module_ends.py::test_one passed
saving
Exception ignored …
Traceback (most recent call last):
  File "${folder}/test_module_ends.py", line 6, in save
    raise OSError("disk full")
OSError: disk full
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "what a module's own process writes as it ends hides, where CPython wrote nothing" {
  run -0 --separate-stderr purba test_module_prints.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_module_prints.py::test_one passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a known failure hides its text but under --passed-output, and one that holds shows it" {
  local holds hidden='of the known failure'
  holds='test_known_failures.py::test_holds failed: a known failure passed, so remove its mark'
  holds+=$'\n    wrote:\n      of the one that holds\n2 cases: 1 failed, 1 known failure'
  local line='test_known_failures.py::test_does_not_hold known failure: the shop rounds down'

  run -1 --separate-stderr purba test_known_failures.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${line}
${holds}
rerun 1 failed: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]] || false

  run -1 --separate-stderr purba --passed-output test_known_failures.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${line}
    wrote:
      ${hidden}
${holds}
rerun 1 failed: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

@test "an interrupt shows the text of the case that it lands in, and that of a load alone" {
  run -143 --separate-stderr purba test_interrupted.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_interrupted.py::test_one interrupted
    wrote:
      connecting
1 case: 1 interrupted
rerun: purba test_interrupted.py --random-seed 81
${repeats}
LINES
  [[ "${stderr}" == "${struck}" ]] || false

  run -143 --separate-stderr purba test_load_interrupted.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
connecting
1 case: 1 unreached
rerun: purba test_load_interrupted.py --random-seed 81
${repeats}
LINES
  [[ "${stderr}" == "${struck}" ]]
}

@test "a second interrupt shows the text of the case that runs under its line, or of the load" {
  run -143 --separate-stderr purba test_struck_twice.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_struck_twice.py::test_one interrupted
    wrote:
      connecting
      closing
1 case: 1 interrupted
rerun: purba test_struck_twice.py --random-seed 81
${repeats}
LINES
  [[ "${stderr}" == "${struck}" ]] || false

  run -143 --separate-stderr purba test_load_struck_twice.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
connecting
closing
1 case: 1 unreached
rerun: purba test_load_struck_twice.py --random-seed 81
${repeats}
LINES
  [[ "${stderr}" == "${struck}" ]]
}

# The reader reads nothing before the second signal is 2 seconds old. purba gives up after 1.
@test "a second interrupt ends a purba whose text nobody reads" {
  run -0 --separate-stderr bash -c '
    { purba test_struck_unread.py; echo "$?" >../ended; } | {
      for ((tries = 0; tries < 100; tries++)); do
        [[ -e ../struck ]] && break
        sleep 0.1
      done
      sleep 2
      cat ../ended
    }'

  [[ "${output}" == 143 ]]
}

# The parent masks SIGALRM, so the 1 s that a second interrupt gives purba never runs out there.
@test "a third interrupt ends a purba whose text nobody reads" {
  local purba
  purba=$(command -v purba)
  run -0 --separate-stderr "${purba%/*}/python" - "${purba}" <<'PY'
import os, signal, subprocess, sys, time
purba = subprocess.Popen(
    [sys.argv[1], "test_struck_unread.py"],
    stdout=subprocess.PIPE,
    preexec_fn=lambda: signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGALRM}),
)
while not os.path.exists("../struck"):
    time.sleep(0.01)
time.sleep(0.5)
purba.terminate()
print(purba.wait(10))
PY

  [[ "${output}" == -15 ]]
}

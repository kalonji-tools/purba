#   the decision:
# docs/decisions/a-debugger-stops-only-in-the-testers-code-and-in-the-process-of-the-case.md
#
# A debugger of the test writes each function that starts under it to `../seen`,
# and `breakpoint()` writes each stop there. purba charges a case with a file that it
# writes in the folder of the run.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0
load terminal.sh

setup() {
  cp -R "${BATS_TEST_DIRNAME}/debugger" "${BATS_TEST_TMPDIR:?set by bats}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return
  export PYTHONBREAKPOINT=debugger.stop
  # `pdb` runs each line of a `.pdbrc` in the home folder.
  export HOME="${BATS_TEST_TMPDIR}/home"
}

# Checks that a debugger of `sys.settrace` saw the functions of stdin in turn,
# and then that one of `sys.monitoring` saw the same.
saw_twice() {
  local wanted
  wanted=$(cat)
  diff -u - ../seen <<<"${wanted}"$'\n'"${wanted}"
}

# Whether `output` is the text on stdin, but for what differs from one Python to the next: the
# folder of a module, and the line that pdb shows as it stops, with its number.
stops() {
  local screen
  screen=$(sed -E -e 's#^> .*/([a-z_]+\.py)\([0-9]+\)(.*)\(\)$#> \1 \2#' -e '/^-> /d' \
    <<<"${output}")
  diff -u - <(printf '%s\n' "${screen}")
}

# Whether two tests print the same with no debugger, and with one whose os.fork ends with
# the line <last> in the zygote. purba stops as the zygote forks, and a helper process lets
# it go on 0.4 seconds later. So the frame of `test_long` fills the pipe, and the test's
# process still writes it as <last> runs.
same_when_late() {
  local last=$1
  mkdir late
  cat >late/sitecustomize.py <<PY
import os, signal, time
fork, purba = os.fork, os.getpid()
def late():
    if os.getpid() == purba:
        return fork()
    os.kill(purba, signal.SIGSTOP)
    if fork() == 0:
        time.sleep(0.4)
        os.kill(purba, signal.SIGCONT)
        os._exit(0)
    child = fork()
    if child:
        time.sleep(0.2)
        ${last}
    return child
os.fork = late
PY
  printf '%s\n' 'def test_long():' '    raise ValueError("x" * 300_000)' 'def test_two():' \
    '    assert 1 == 1' >test_late.py
  run -4 --separate-stderr purba test_late.py
  local plain=${output}

  PYTHONPATH="${PWD}/late" run -4 --separate-stderr purba test_late.py

  [[ -z "${stderr}" ]] || return 1
  diff -u <(printf '%s\n' "${plain}") <(printf '%s\n' "${output}")
}

@test "a debugger sees the test, its stock and its atexit function, and nothing of purba" {
  run -0 --separate-stderr purba 'test_seen.py::test_holds'

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_seen.py::test_holds::holds_traced passed
test_seen.py::test_holds::holds_monitored passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]] || false
  saw_twice <<'SEEN'
test_seen.py test_holds in the case
test_seen.py count in the case
test_seen.py fingerprint in the case
test_seen.py fingerprint in the case
test_seen.py fingerprint in the case
test_seen.py __eq__ in the case
test_seen.py fingerprint in the case
test_seen.py fingerprint in the case
test_seen.py count in the case
test_seen.py fingerprint in the case
test_seen.py discard in the case
test_seen.py close in the case
SEEN
}

@test "a debugger sees nothing of a raises, but the text that match= reads" {
  run -0 --separate-stderr purba 'test_seen.py::test_raises'

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_seen.py::test_raises::raises_traced passed
test_seen.py::test_raises::raises_monitored passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]] || false
  saw_twice <<'SEEN'
test_seen.py test_raises in the case
test_seen.py drop in the case
test_seen.py __str__ in the case
test_seen.py fingerprint in the case
test_seen.py fingerprint in the case
test_seen.py discard in the case
SEEN
}

@test "a debugger sees nothing of a warns, but the text that match= reads" {
  run -0 --separate-stderr purba 'test_seen.py::test_warns'

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_seen.py::test_warns::warns_traced passed
test_seen.py::test_warns::warns_monitored passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]] || false
  saw_twice <<'SEEN'
test_seen.py test_warns in the case
test_seen.py bend in the case
test_seen.py __str__ in the case
test_seen.py fingerprint in the case
test_seen.py fingerprint in the case
test_seen.py discard in the case
SEEN
}

@test "a debugger sees nothing of purba after a test that raises" {
  run -4 --separate-stderr purba 'test_seen.py::test_raised'

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_seen.py::test_raised::raised_traced raised: Lost: no book
    raised in drop() at test_seen.py:41
test_seen.py::test_raised::raised_monitored raised: Lost: no book
    raised in drop() at test_seen.py:41
2 cases: 2 raised
rerun 2 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false
  saw_twice <<'SEEN'
test_seen.py test_raised in the case
test_seen.py drop in the case
test_seen.py discard in the case
SEEN
}

@test "a debugger sees the repr that a failed expectation shows, and nothing of purba" {
  run -1 --separate-stderr purba 'test_seen.py::test_fails'

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_seen.py::test_fails::fails_traced failed
    assert shelf == 4
      expected  4
      reading   Shelf
test_seen.py::test_fails::fails_monitored failed
    assert shelf == 4
      expected  4
      reading   Shelf
2 cases: 2 failed
rerun 2 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false
  saw_twice <<'SEEN'
test_seen.py test_fails in the case
test_seen.py fingerprint in the case
test_seen.py __eq__ in the case
test_seen.py fingerprint in the case
test_seen.py __repr__ in the case
test_seen.py discard in the case
SEEN
}

@test "a debugger sees an async test and its stock, asyncio, and nothing of purba" {
  run -0 --separate-stderr purba 'test_async.py::test_counts'

  [[ -z "${stderr}" ]] || false
  # `sys.settrace` also gives a call as a function goes on after an await.
  run -0 grep -vE '^(base_events|events|selector_events|selectors|tasks)\.py ' ../seen
  diff -u - <(printf '%s\n' "${output}") <<'SEEN'
test_async.py test_counts in the case
test_async.py count in the case
test_async.py test_counts in the case
test_async.py count in the case
test_async.py fingerprint in the case
test_async.py count in the case
test_async.py test_counts in the case
test_async.py count in the case
test_async.py fingerprint in the case
test_async.py discard in the case
test_async.py test_counts in the case
test_async.py count in the case
test_async.py fingerprint in the case
test_async.py count in the case
test_async.py fingerprint in the case
test_async.py discard in the case
SEEN
}

@test "a debugger sees asyncio tell its handler of a raise, and not purba read which handler" {
  run -0 --separate-stderr purba 'test_async.py::test_drops_a_raise'

  [[ -z "${stderr}" ]] || false
  run -0 grep exception_handler ../seen
  diff -u - <(printf '%s\n' "${output}") <<'SEEN'
base_events.py set_exception_handler in the case
base_events.py call_exception_handler in the case
base_events.py set_exception_handler in the case
base_events.py call_exception_handler in the case
SEEN
}

@test "a debugger that a fixture starts sees the fixture after it" {
  run -0 --separate-stderr purba 'test_starts.py::test_fixture'

  diff -u - ../seen <<'SEEN'
test_starts.py second in the case
test_starts.py test_fixture in the case
SEEN
}

@test "a debugger that a stock starts sees each later method of the stock" {
  run -0 --separate-stderr purba 'test_starts.py::test_marked'

  diff -u - ../seen <<'SEEN'
test_starts.py fingerprint in the case
test_starts.py checkpoint in the case
test_starts.py test_marked in the case
test_starts.py fingerprint in the case
test_starts.py fingerprint in the case
test_starts.py restore in the case
test_starts.py fingerprint in the case
SEEN
}

@test "a debugger that the load starts sees the case, and no replay" {
  run -0 --separate-stderr purba test_load.py

  # The case names its process in its first statement.
  diff -u - ../seen <<'SEEN'
test_load.py test_load elsewhere
test_load.py count in the case
test_load.py count in the case
SEEN
}

@test "a debugger sees of a draw from random only what Python itself runs" {
  run -0 --separate-stderr purba test_draws.py

  # Python gives the shared generator a new seed in the child of a fork.
  run -0 grep -vE '^(threading|_weakrefset)\.py ' ../seen
  diff -u - <(printf '%s\n' "${output}") <<'SEEN'
test_draws.py test_draws elsewhere
random.py __init__ in the case
random.py seed in the case
random.py seed in the case
own.py fork in the case
random.py seed elsewhere
SEEN
}

@test "a debugger sees a module that the test imports, and nothing of purba" {
  run -0 --separate-stderr purba test_imports.py

  # What Python runs to import a module differs from one Python to the next.
  run -0 grep -v '^<frozen ' ../seen
  diff -u - <(printf '%s\n' "${output}") <<'SEEN'
late.py <module> in the case
late.py value in the case
SEEN
}

@test "a debugger that each load starts sees the case, and no replay" {
  run -0 --separate-stderr purba test_reload.py

  diff -u - ../seen <<'SEEN'
test_reload.py test_reload in the case
test_reload.py count in the case
SEEN
}

@test "a debugger does not see purba join a thread that the test leaves" {
  run -0 --separate-stderr purba 'test_starts.py::test_thread'

  diff -u - ../seen <<<'test_starts.py count in the case'
}

@test "a debugger sees nothing of purba after an interrupt, but the undo of the stock" {
  run -130 --separate-stderr purba 'test_starts.py::test_interrupt'

  diff -u - ../seen <<'SEEN'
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

# Whether pdb of this Python stops at the line of the call that starts it.
own_line() {
  local purba
  purba=$(command -v purba)
  "${purba%/*}/python" -c 'import sys; sys.exit(sys.version_info < (3, 13))'
}

@test "n of pdb goes from line to line of the test, across an expectation" {
  unset PYTHONBREAKPOINT
  run -0 typing 'n n n c' purba test_pdb.py

  local stops
  stops=$(grep -oE '[^/ ]+\([0-9]+\)[a-z_]+\(\)' <<<"${output}")
  # Before 3.13, `breakpoint()` stops at the line after its own:
  # https://docs.python.org/3.14/library/pdb.html#pdb.set_trace
  if ! own_line; then
    stops=$'test_pdb.py(2)test_pdb()\n'"${stops%$'\n'*}"
  fi
  diff -u - <(printf '%s\n' "${stops}") <<'STOPS'
test_pdb.py(2)test_pdb()
test_pdb.py(3)test_pdb()
test_pdb.py(4)test_pdb()
test_pdb.py(5)test_pdb()
STOPS
  # Only the call of `breakpoint()` gets the line that names the case.
  [[ "${lines[0]}" == *'in the debugger' ]] || false
  stops=$(grep 'in the debugger$' <<<"${output}")
  [[ "${stops}" == 'test_pdb.py::test_pdb in the debugger' ]]
}

@test "n of pdb goes from line to line of an async test, across an await and an expectation" {
  unset PYTHONBREAKPOINT
  run -0 typing 'n n n n c' purba 'test_async.py::test_pdb'

  local stops
  stops=$(grep -oE '[^/ ]+\([0-9]+\)[a-z_]+\(\)' <<<"${output}")
  if ! own_line; then
    # The fourth `n` ends the test there, and pdb stops at no frame of purba.
    stops=$'test_async.py(46)test_pdb()\n'"${stops}"
  fi
  diff -u - <(printf '%s\n' "${stops}") <<'STOPS'
test_async.py(46)test_pdb()
test_async.py(47)test_pdb()
test_async.py(48)test_pdb()
test_async.py(49)test_pdb()
test_async.py(50)test_pdb()
STOPS
}

@test "a Pdb of the test's own stops at the line of its call" {
  unset PYTHONBREAKPOINT
  run -0 typing 'c' purba test_own_pdb.py

  local line=7
  if own_line; then line=6; fi
  [[ "${output}" == *"test_own_pdb.py(${line})add()"* ]] || false
}

@test "a Pdb stops at the line of its call where other tools leave two tool ids free" {
  unset PYTHONBREAKPOINT
  run -0 typing 'c' purba test_two_free.py

  local line=11
  if own_line; then line=10; fi
  [[ "${output}" == *"test_two_free.py(${line})test_two_free()"* ]] || false
}

@test "a run goes on where other tools leave only the tool id that purba watches with" {
  run -0 --separate-stderr purba test_one_free.py

  [[ "${output}" == $'test_one_free.py::test_one_free passed\n1 case: 1 passed' ]] || false
}

@test "a test finds each tool id free but the one that purba watches with" {
  run -0 --separate-stderr purba test_ids.py

  [[ "${output}" == $'test_ids.py::test_ids passed\n1 case: 1 passed' ]] || false
}

@test "breakpoint() stops once, though a replay runs the test for each later expectation" {
  run -0 --separate-stderr purba test_replay.py

  [[ "${output}" == $'test_replay.py::test_replay passed\n1 case: 1 passed' ]] || false
  diff -u - ../seen <<<'stopped in the case'
}

@test "breakpoint() in a later expectation stops once, though a process reads it alone" {
  run -0 --separate-stderr purba test_alone.py

  [[ "${output}" == $'test_alone.py::test_alone passed\n1 case: 1 passed' ]] || false
  diff -u - ../seen <<<'stopped in the case'
}

@test "breakpoint() in a later expectation stops once, though the test clears PYTHONBREAKPOINT" {
  run -0 typing 'c c' purba test_clears.py

  local stops
  stops=$(grep -cF 'test_clears.py(' <<<"${output}")
  [[ "${stops}" == 1 ]] || false
}

@test "breakpoint() does not stop in a replay that loads the module again" {
  run -0 --separate-stderr purba test_again.py

  # The first load of the module stops, then the load of the case.
  diff -u - ../seen <<'SEEN'
stopped elsewhere
stopped elsewhere
stopped in the case
SEEN
}

@test "a hook, a tracer, a child and a stand-in of the test read the same in each expectation" {
  run -0 --separate-stderr purba test_own.py

  [[ "${output}" == *'6 cases: 6 passed' ]] || false
}

# What purba prints when the debugger of `follower` refuses a fork.
REFUSAL='project error: purba cannot fork: BlockingIOError: '

# Puts the debugger of `follower` in each Python that starts, before purba runs.
follow() {
  export PYTHONPATH="${PWD}/follower"
}

@test "a debugger that replaces os.fork follows the zygote and the case, and no reader" {
  follow
  run -0 --separate-stderr purba test_alone.py

  [[ "${output}" == $'test_alone.py::test_alone passed\n1 case: 1 passed' ]] || false
  [[ -z "${stderr}" ]] || false
  diff -u - ../seen <<'SEEN'
follows the zygote
follows the case
stopped in the case
SEEN
}

@test "a debugger that replaces os.fork follows the load of each library" {
  follow
  mkdir library
  printf '%s\n' 'from sitecustomize import NAMES' 'with open("../loaded", "a") as loaded:' \
    '    loaded.write(f"{NAMES[0]}\n")' >library/says.py
  printf '%s\n' 'import says' 'def test_one():' '    assert says.__name__ == "says"' |
    tee library/test_a.py >library/test_b.py

  run -0 --separate-stderr purba library

  [[ "${output}" == *$'\n2 cases: 2 passed' ]] || false
  diff -u - ../loaded <<<$'zygote\nzygote'
}

@test "a debugger that replaces os.fork follows no replay" {
  follow
  run -0 --separate-stderr purba test_replay.py

  [[ "${output}" == $'test_replay.py::test_replay passed\n1 case: 1 passed' ]] || false
  [[ -z "${stderr}" ]] || false
  diff -u - ../seen <<'SEEN'
follows the zygote
follows the case
stopped in the case
SEEN
}

@test "a debugger that replaces os.fork answers in each process while a test runs" {
  follow
  run -0 --separate-stderr purba test_answers.py

  [[ "${output}" == $'test_answers.py::test_answers passed\n1 case: 1 passed' ]] || false
}

@test "a debugger that refuses the fork of the zygote gives the module a project error" {
  follow
  REFUSED=zygote run -4 --separate-stderr purba test_alone.py

  [[ "${output}" == "test_alone.py ${REFUSAL}"* ]] || false
}

@test "a debugger that refuses the fork of the case gives the test a project error" {
  follow
  REFUSED=case run -4 --separate-stderr purba test_alone.py

  [[ "${output}" == "test_alone.py::test_alone ${REFUSAL}"* ]] || false
}

@test "a debugger that replaces os.fork answers in purba and the zygote while a module loads" {
  follow
  run -0 --separate-stderr purba test_answers_load.py

  [[ "${output}" == *'1 case: 1 passed' ]] || false
}

@test "a debugger that replaces os.fork answers in the zygote while it waits for a test" {
  follow
  # purba waits in its write of the long line, so the zygote waits for purba,
  # until `cat` reads.
  purba test_long.py | {
    read -rN 1 _
    touch ../asked
    for _ in {1..100}; do
      [[ -e '../zygote answers' ]] && break
      sleep 0.01
    done
    ls .. >../answered
    cat >/dev/null
  } || true

  grep -x 'zygote answers' ../answered
}

@test "a debugger that replaces os.fork follows each zygote of a module that loads twice" {
  follow
  run -0 --separate-stderr purba test_again.py

  diff -u - ../seen <<'SEEN'
follows the zygote
stopped elsewhere
follows the zygote
follows the case
stopped elsewhere
stopped in the case
SEEN
}

@test "an os.fork that a module replaces does not fork the case" {
  run -0 --separate-stderr purba test_replaces.py

  [[ "${output}" == *'1 case: 1 passed' ]] || false
}

@test "an os.fork that forks nothing gives a project error" {
  mkdir forks_nothing
  printf '%s\n' 'import os' 'os.fork = lambda: 0' >forks_nothing/sitecustomize.py
  printf '%s\n' 'def test_one():' '    assert 1 == 2' >test_unforked.py

  PYTHONPATH="${PWD}/forks_nothing" run -4 --separate-stderr purba test_unforked.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_unforked.py project error: its process exited 0 before its load ended
test_unforked.py::test_one blocked: test_unforked.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
}

@test "an os.fork that forks the zygote alone gives each test a project error" {
  mkdir forks_once
  printf '%s\n' 'import os' 'forks = [os.fork]' \
    'os.fork = lambda: forks.pop()() if forks else 0' >forks_once/sitecustomize.py
  printf '%s\n' 'def test_one():' '    assert 1 == 2' 'def test_two():' '    assert 1 == 1' \
    >test_unforked.py

  PYTHONPATH="${PWD}/forks_once" run -4 --separate-stderr purba test_unforked.py

  local reaped="project error: [reaped] a wait in the module took the test's process"
  reaped+=" that purba forked; leave purba's children unwaited"
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_unforked.py::test_one ${reaped}
test_unforked.py::test_two ${reaped}
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "an os.fork that gives 0 for a zygote that runs changes no line" {
  mkdir gives_0
  # The first call is purba's own fork, of the zygote.
  printf '%s\n' 'import os' 'fork, calls = os.fork, []' 'def gives():' '    calls.append(1)' \
    '    child = fork()' '    return child if calls[1:] else 0' 'os.fork = gives' \
    >gives_0/sitecustomize.py
  printf '%s\n' 'def test_one():' '    assert 1 == 2' 'def test_two():' '    assert 1 == 1' \
    >test_unnamed.py
  run -1 --separate-stderr purba test_unnamed.py
  local plain=${output}

  PYTHONPATH="${PWD}/gives_0" run -1 --separate-stderr purba test_unnamed.py

  diff -u <(printf '%s\n' "${plain}") <(printf '%s\n' "${output}")
}

@test "a zygote that dies as it forks leaves the case its outcome under a debugger" {
  follow
  printf '%s\n' 'import os, signal' 'from functools import partial' \
    'os.register_at_fork(after_in_parent=partial(os.kill, os.getpid(), signal.SIGKILL))' \
    'def test_one():' '    assert 1 == 1' >test_dies.py

  run -0 --separate-stderr purba test_dies.py

  [[ "${output}" == $'test_dies.py::test_one passed\n1 case: 1 passed' ]] || false
}

@test "a debugger whose os.fork returns late in the zygote changes no line" {
  same_when_late 'return child'
}

@test "a debugger whose os.fork raises late in the zygote changes no line" {
  same_when_late 'raise OSError("cannot attach")'
}

@test "a SIGTERM as a module loads ends the run by SIGTERM, though a debugger replaces os.fork" {
  follow
  run -143 --separate-stderr purba test_term.py
}

@test "a line that a module prints prints once, though a debugger replaces os.fork" {
  follow
  run -0 --separate-stderr purba test_prints.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
loaded
made.py:1: SyntaxWarning: "is" with 'int' literal. Did you mean "=="?
test_prints.py::test_prints passed
1 case: 1 passed
LINES
}

@test "a test records its DeprecationWarning, though a debugger replaces os.fork" {
  follow
  run -0 --separate-stderr purba test_deprecated.py

  [[ "${output}" == *'1 case: 1 passed' ]] || false
}

@test "a debugger that fails in the zygote or in the case stops neither" {
  follow
  local child
  for child in zygote case; do
    LOST="${child}" run -0 --separate-stderr purba 'test_starts.py::test_fixture'

    [[ "${output}" == $'test_starts.py::test_fixture passed\n1 case: 1 passed' ]] || false
  done
}

@test "a debugger that raises after it forked the zygote or the case stops neither" {
  follow
  local child
  for child in zygote case; do
    RAISED="${child}" run -0 --separate-stderr purba 'test_starts.py::test_fixture'

    [[ "${output}" == $'test_starts.py::test_fixture passed\n1 case: 1 passed' ]] || false
    [[ -z "${stderr}" ]] || false
  done
}

@test "a debugger whose os.fork gives None for the zygote or the case stops neither" {
  follow
  local child
  for child in zygote case; do
    UNNAMED="${child}" run -0 --separate-stderr purba 'test_starts.py::test_fixture'

    [[ "${output}" == $'test_starts.py::test_fixture passed\n1 case: 1 passed' ]] || false
    [[ -z "${stderr}" ]] || false
  done
}

@test "a debugger that replaces os.fork answers in the case while a process reads alone" {
  follow
  run -0 --separate-stderr purba test_answers_alone.py

  [[ "${output}" == *'1 case: 1 passed' ]] || false
}

@test "a SIGTERM as a debugger attaches to the zygote stops the load" {
  follow
  STRUCK=zygote run -143 --separate-stderr purba test_prints.py

  [[ "${output}" == '1 case: 1 unreached' ]]
}

@test "a SIGTERM as a debugger attaches to the case stops the test" {
  follow
  STRUCK=case run -143 --separate-stderr purba test_alone.py

  diff -u - ../seen <<'SEEN'
follows the zygote
follows the case
SEEN
}

@test "a SIGTERM as a debugger attaches to the case stops the load of the case" {
  follow
  STRUCK=case run -143 --separate-stderr purba test_again.py

  diff -u - ../seen <<'SEEN'
follows the zygote
stopped elsewhere
follows the zygote
follows the case
SEEN
}

@test "breakpoint() shows in the terminal what the case wrote, and the next case is held again" {
  unset PYTHONBREAKPOINT
  run -1 typing 'c' purba test_stops.py

  stops <<'LINES'
test_stops.py::test_quiet passed
test_stops.py::test_stops in the debugger
before the stop
> test_stops.py test_stops
(Pdb) c
after the stop
test_stops.py::test_stops passed
test_stops.py::test_after failed
    assert got == 2
      expected  2
      reading   1
    wrote:
      held again
3 cases: 2 passed, 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "pdb.set_trace() stops once at each call of the test, though purba reads each again" {
  run -0 typing 'c c c c c c' purba test_set_trace.py

  stops <<'LINES'
test_set_trace.py::test_in_the_act in the debugger
> test_set_trace.py count
(Pdb) c
test_set_trace.py::test_in_the_act passed
test_set_trace.py::test_in_later_expectations in the debugger
> test_set_trace.py count
(Pdb) c
test_set_trace.py::test_in_later_expectations in the debugger
> test_set_trace.py count
(Pdb) c
test_set_trace.py::test_in_later_expectations passed
2 cases: 2 passed
LINES
}

@test "a load that stops shows its text in the terminal, and each case is held again" {
  unset PYTHONBREAKPOINT
  run -1 typing 'c c' purba test_load_stops.py

  stops <<'LINES'
before the stop
> test_load_stops.py <module>
(Pdb) c
after the stop
test_load_stops.py::test_one failed
    assert got == 2
      expected  2
      reading   1
    wrote:
      held
test_load_stops.py::test_two in the debugger
before its own stop
> test_load_stops.py test_two
(Pdb) c
test_load_stops.py::test_two passed
2 cases: 1 passed, 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

# A holder loads the library first, and its stop shows no prompt there.
@test "a breakpoint() in a library stops once for each module that imports it" {
  unset PYTHONBREAKPOINT
  mkdir library
  printf '%s\n' 'with open("../loads", "a") as loads: loads.write("one load\n")' \
    'breakpoint()' 'TWO = 2' >library/breaks.py
  printf '%s\n' 'import breaks' 'def test_one():' '    got = breaks.TWO' \
    '    assert got == 2' | tee library/test_a.py >library/test_b.py

  run -0 typing 'c c' purba library

  stops <<'LINES' || false
> breaks.py <module>
(Pdb) c
library/test_a.py::test_one passed
> breaks.py <module>
(Pdb) c
library/test_b.py::test_one passed
2 cases: 2 passed
LINES
  diff -u - ../loads <<<$'one load\none load\none load'
}

# The streams of purba then stay those of the terminal, so no holder could see that the library
# prints. The condition of the breakpoint is false, so pdb watches and never stops.
@test "under a pdb that starts before purba, and watches, each module loads its libraries" {
  local purba
  purba=$(command -v purba)
  mkdir library
  printf '%s\n' 'print("one load")' 'TWO = 2' >library/prints.py
  printf '%s\n' 'import prints' 'def test_one():' '    got = prints.TWO' \
    '    assert got == 2' | tee library/test_a.py >library/test_b.py

  run -0 typing q "${purba%/*}/python" -m pdb -c "break ${PWD}/library/prints.py:2, False" \
    -c continue "${purba}" library

  grep -Fxq '2 cases: 2 passed' <<<"${output}" || false
  local loads
  loads=$(grep -Fxc 'one load' <<<"${output}")
  [[ "${loads}" == 2 ]]
}

@test "a hook of the tester's own gets the terminal" {
  PYTHONBREAKPOINT=debugger.ask run -0 typing 'Ada' purba test_own_hook.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_own_hook.py::test_own_hook in the debugger
before the hook
name? Ada
the hook heard Ada
test_own_hook.py::test_own_hook passed
1 case: 1 passed
LINES
}

@test "a hook that starts pdb gets one line, and a later stop gets a line of its own" {
  PYTHONBREAKPOINT=hook.enter run -0 typing 'c c' purba test_hook_then_pdb.py

  stops <<'LINES'
test_hook_then_pdb.py::test_hook_then_pdb in the debugger
> test_hook_then_pdb.py test_hook_then_pdb
(Pdb) c
between the stops
test_hook_then_pdb.py::test_hook_then_pdb in the debugger
> test_hook_then_pdb.py test_hook_then_pdb
(Pdb) c
test_hook_then_pdb.py::test_hook_then_pdb passed
1 case: 1 passed
LINES
}

@test "a hook that starts no debugger gets the line, and so does the stop after it" {
  PYTHONBREAKPOINT=debugger.ask run -0 typing 'Ada c' purba test_hook_then_pdb.py

  stops <<'LINES'
test_hook_then_pdb.py::test_hook_then_pdb in the debugger
name? Ada
the hook heard Ada
between the stops
test_hook_then_pdb.py::test_hook_then_pdb in the debugger
> test_hook_then_pdb.py test_hook_then_pdb
(Pdb) c
test_hook_then_pdb.py::test_hook_then_pdb passed
1 case: 1 passed
LINES
}

@test "a stop in another function gets the line, after a hook that a function called ended" {
  PYTHONBREAKPOINT=hook.note run -0 typing 'c' purba test_hook_in_turn.py

  stops <<'LINES'
test_hook_in_turn.py::test_in_turn in the debugger
the hook starts nothing
test_hook_in_turn.py::test_in_turn in the debugger
> test_hook_in_turn.py desk
(Pdb) c
test_hook_in_turn.py::test_in_turn passed
1 case: 1 passed
LINES
}

@test "a hook that calls pdb.set_trace() gets one line at each breakpoint()" {
  PYTHONBREAKPOINT=hook.trace run -0 typing 'c c' purba test_twice.py

  stops <<'LINES'
test_twice.py::test_twice in the debugger
before the first stop
> hook.py trace
(Pdb) c
the hook goes on
between the stops
test_twice.py::test_twice in the debugger
> hook.py trace
(Pdb) c
the hook goes on
test_twice.py::test_twice passed
1 case: 1 passed
LINES
}

@test "a hook in sys.breakpointhook gets the terminal, and the line at each breakpoint()" {
  unset PYTHONBREAKPOINT
  run -0 typing 'Ada Bob' purba test_sys_hook.py

  stops <<'LINES'
test_sys_hook.py::test_sys_hook in the debugger
before the first stop
name? Ada
the hook heard Ada
between the stops
test_sys_hook.py::test_sys_hook in the debugger
name? Bob
the hook heard Bob
test_sys_hook.py::test_sys_hook passed
1 case: 1 passed
LINES
}

@test "a hook gets no line in a process that reads an expectation alone, or in a replay" {
  unset PYTHONBREAKPOINT
  run -0 typing '' purba test_hook_again.py

  stops <<'LINES'
test_hook_again.py::test_alone in the debugger
the hook starts nothing
test_hook_again.py::test_alone in the debugger
the hook starts nothing
test_hook_again.py::test_alone passed
test_hook_again.py::test_replays in the debugger
the hook starts nothing
test_hook_again.py::test_replays in the debugger
the hook starts nothing
test_hook_again.py::test_replays passed
2 cases: 2 passed
LINES
}

@test "PYTHONBREAKPOINT=0 and doctest stop nowhere, so the text of the case stays hidden" {
  PYTHONBREAKPOINT=0 run -0 typing '' purba test_stops.py::test_stops

  [[ "${output}" == $'test_stops.py::test_stops passed\n1 case: 1 passed' ]] || false

  run -0 typing '' purba test_doctest.py

  [[ "${output}" == $'test_doctest.py::test_doctest passed\n1 case: 1 passed' ]] || false
}

@test "a case that stops writes to the terminal, where purba's own stdout is a file" {
  unset PYTHONBREAKPOINT
  run -0 typing 'c' sh -c 'purba test_stops.py::test_stops >../out.txt'

  stops <<'LINES' || false
test_stops.py::test_stops in the debugger
before the stop
> test_stops.py test_stops
(Pdb) c
after the stop
LINES
  diff -u - ../out.txt <<'LINES'
test_stops.py::test_stops passed
1 case: 1 passed
LINES
}

@test "a stop leaves the act to run once, whatever the expectations after it" {
  unset PYTHONBREAKPOINT
  run -0 typing 'c' purba test_counts_acts.py

  stops <<'LINES' || false
test_counts_acts.py::test_acts in the debugger
> test_counts_acts.py act
(Pdb) c
test_counts_acts.py::test_acts passed
1 case: 1 passed
LINES
  diff -u - ../acts <<<'act'
}

@test "a stop empties no file of the case's own" {
  unset PYTHONBREAKPOINT
  printf 'before the run\n' >../app.log
  run -0 typing 'c' purba test_own_stdout.py

  stops <<'LINES' || false
test_own_stdout.py::test_stops in the debugger
> test_own_stdout.py test_stops
(Pdb) c
test_own_stdout.py::test_stops passed
1 case: 1 passed
LINES
  diff -u - ../app.log <<<$'before the run\nto the log'
}

@test "a stop keeps no pipe open that the case writes its stdout or its stderr to" {
  unset PYTHONBREAKPOINT
  run -0 typing 'c c' purba test_captures.py

  stops <<'LINES'
test_captures.py::test_reads_what_it_wrote::stdout in the debugger
> test_captures.py written
(Pdb) c
test_captures.py::test_reads_what_it_wrote::stdout passed
test_captures.py::test_reads_what_it_wrote::stderr in the debugger
> test_captures.py written
(Pdb) c
test_captures.py::test_reads_what_it_wrote::stderr passed
2 cases: 2 passed
LINES
}

@test "the line prints above what the case wrote at its first breakpoint(), and below it later" {
  unset PYTHONBREAKPOINT
  run -0 typing 'c c' purba test_twice.py

  stops <<'LINES'
test_twice.py::test_twice in the debugger
before the first stop
> test_twice.py test_twice
(Pdb) c
between the stops
test_twice.py::test_twice in the debugger
> test_twice.py test_twice
(Pdb) c
test_twice.py::test_twice passed
1 case: 1 passed
LINES
}

@test "a text with no line end shows before the line of the next stop" {
  unset PYTHONBREAKPOINT
  run -0 typing 'c c' purba test_no_line_end.py

  stops <<'LINES'
test_no_line_end.py::test_no_line_end in the debugger
> test_no_line_end.py test_no_line_end
(Pdb) c
no line end, test_no_line_end.py::test_no_line_end in the debugger
> test_no_line_end.py test_no_line_end
(Pdb) c
test_no_line_end.py::test_no_line_end passed
1 case: 1 passed
LINES
}

@test "a second stop shows its prompt, though the case put its stdout back after the first" {
  unset PYTHONBREAKPOINT
  run -0 typing 'c c' purba test_stops_again.py

  stops <<'LINES'
test_stops_again.py::test_stops_again in the debugger
> test_stops_again.py act
(Pdb) c
between the stops
test_stops_again.py::test_stops_again in the debugger
> test_stops_again.py test_stops_again
(Pdb) c
test_stops_again.py::test_stops_again passed
1 case: 1 passed
LINES
}

@test "a second pdb.set_trace() shows its prompt too, after the case put its stdout back" {
  run -0 typing 'c c' purba test_set_trace_again.py

  stops <<'LINES'
test_set_trace_again.py::test_set_trace_again in the debugger
> test_set_trace_again.py act
(Pdb) c
between the stops
test_set_trace_again.py::test_set_trace_again in the debugger
> test_set_trace_again.py test_set_trace_again
(Pdb) c
test_set_trace_again.py::test_set_trace_again passed
1 case: 1 passed
LINES
}

@test "a Pdb that the load made gets the terminal in a test" {
  run -0 typing 'c' purba test_each_pdb.py::test_pdb_of_the_load

  stops <<'LINES'
test_each_pdb.py::test_pdb_of_the_load in the debugger
before the stop
> test_each_pdb.py test_pdb_of_the_load
(Pdb) c
test_each_pdb.py::test_pdb_of_the_load passed
1 case: 1 passed
LINES
}

@test "a Pdb of the test's own gets the line at each stop" {
  run -0 typing 'c c' purba test_each_pdb.py::test_own_pdb

  stops <<'LINES'
test_each_pdb.py::test_own_pdb in the debugger
> test_each_pdb.py test_own_pdb
(Pdb) c
between the stops
test_each_pdb.py::test_own_pdb in the debugger
> test_each_pdb.py test_own_pdb
(Pdb) c
test_each_pdb.py::test_own_pdb passed
1 case: 1 passed
LINES
}

@test "a class that inherits from Pdb gets the line at each stop" {
  run -0 typing 'c c' purba test_each_pdb.py::test_subclass

  stops <<'LINES'
test_each_pdb.py::test_subclass in the debugger
> test_each_pdb.py test_subclass
(Pdb) c
between the stops
test_each_pdb.py::test_subclass in the debugger
> test_each_pdb.py test_subclass
(Pdb) c
test_each_pdb.py::test_subclass passed
1 case: 1 passed
LINES
}

@test "a Pdb gets the line as it stops, and none as it starts" {
  run -0 typing 'c c' purba test_two_pdbs.py

  stops <<'LINES'
before the first stop
test_two_pdbs.py::test_two_pdbs in the debugger
> test_two_pdbs.py test_two_pdbs
(Pdb) c
between the stops
test_two_pdbs.py::test_two_pdbs in the debugger
> test_two_pdbs.py test_two_pdbs
(Pdb) c
test_two_pdbs.py::test_two_pdbs passed
1 case: 1 passed
LINES
}

@test "a Pdb that the load made stops in neither a replay nor a process that reads alone" {
  run -0 typing 'c c c' purba test_load_pdb_again.py

  stops <<'LINES'
test_load_pdb_again.py::test_alone in the debugger
> test_load_pdb_again.py count
(Pdb) c
test_load_pdb_again.py::test_alone in the debugger
> test_load_pdb_again.py count
(Pdb) c
test_load_pdb_again.py::test_alone passed
test_load_pdb_again.py::test_replays in the debugger
> test_load_pdb_again.py count
(Pdb) c
test_load_pdb_again.py::test_replays passed
2 cases: 2 passed
LINES
}

@test "pdb.post_mortem() gets the line at each call" {
  run -0 typing 'c c' purba test_each_pdb.py::test_post_mortem

  stops <<'LINES'
test_each_pdb.py::test_post_mortem in the debugger
caught one
> test_each_pdb.py test_post_mortem
(Pdb) c
caught two
test_each_pdb.py::test_post_mortem in the debugger
> test_each_pdb.py test_post_mortem
(Pdb) c
test_each_pdb.py::test_post_mortem passed
1 case: 1 passed
LINES
}

@test "the line names the case in a fixture, in a child of the test, and as its process ends" {
  unset PYTHONBREAKPOINT
  run -0 typing 'c c c' purba test_stops_elsewhere.py

  stops <<'LINES'
test_stops_elsewhere.py::test_fixture in the debugger
> test_stops_elsewhere.py numbers
(Pdb) c
test_stops_elsewhere.py::test_fixture passed
test_stops_elsewhere.py::test_child in the debugger
> test_stops_elsewhere.py stop
(Pdb) c
after the stop
test_stops_elsewhere.py::test_child passed
test_stops_elsewhere.py::test_end in the debugger
> test_stops_elsewhere.py stop
(Pdb) c
after the stop
test_stops_elsewhere.py::test_end passed
3 cases: 3 passed
LINES
}

@test "a load that the process of each test repeats gets the line of that test" {
  unset PYTHONBREAKPOINT
  run -0 typing 'c c c' purba test_each_loads.py

  stops <<'LINES'
> test_each_loads.py <module>
(Pdb) c
test_each_loads.py::test_one in the debugger
> test_each_loads.py <module>
(Pdb) c
test_each_loads.py::test_one passed
test_each_loads.py::test_two in the debugger
> test_each_loads.py <module>
(Pdb) c
test_each_loads.py::test_two passed
2 cases: 2 passed
LINES
}

@test "a load that puts its stdout back after a stop stops once" {
  unset PYTHONBREAKPOINT
  run -1 typing 'c' purba test_load_puts_back.py

  stops <<'LINES'
> test_load_puts_back.py <module>
(Pdb) c
test_load_puts_back.py::test_fails failed
    assert got == 2
      expected  2
      reading   1
    wrote:
      of the test
1 case: 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "under a pdb that starts before purba, a case stops at a breakpoint, and no text is held" {
  local purba
  purba=$(command -v purba)

  # `pdb` looks for the file of a breakpoint on `sys.path`.
  run -0 typing 'c q' env PYTHONPATH=. "${purba%/*}/python" -m pdb \
    -c 'break test_outer.py:4' -c continue "${purba}" test_outer.py

  output=$(sed -e '/^Breakpoint 1 at /d' -e '/^The program exited /,$d' <<<"${output}")
  stops <<'LINES'
of the test
> test_outer.py test_stops
(Pdb) c
test_outer.py::test_stops passed
of the next test
test_outer.py::test_goes_on passed
2 cases: 2 passed
LINES
}

@test "under a pdb that starts before purba, each breakpoint() gets the line below the text" {
  unset PYTHONBREAKPOINT
  local purba
  purba=$(command -v purba)

  run -0 typing 'c c c q' env PYTHONPATH=. "${purba%/*}/python" -m pdb \
    -c 'break test_twice.py:2' -c continue "${purba}" test_twice.py

  output=$(sed -e '/^Breakpoint 1 at /d' -e '/^The program exited /,$d' <<<"${output}")
  stops <<'LINES'
> test_twice.py test_twice
(Pdb) c
before the first stop
test_twice.py::test_twice in the debugger
> test_twice.py test_twice
(Pdb) c
between the stops
test_twice.py::test_twice in the debugger
> test_twice.py test_twice
(Pdb) c
test_twice.py::test_twice passed
1 case: 1 passed
LINES
}

@test "a test that runs purba itself gets one line at each stop, and so does the inner run" {
  unset PYTHONBREAKPOINT
  run -0 typing 'c c c c' purba test_runs_a_stop.py

  stops <<'LINES'
test_runs_a_stop.py::test_runs_a_stop in the debugger
> test_runs_a_stop.py test_runs_a_stop
(Pdb) c
test_twice.py::test_twice in the debugger
before the first stop
> test_twice.py test_twice
(Pdb) c
between the stops
test_twice.py::test_twice in the debugger
> test_twice.py test_twice
(Pdb) c
test_twice.py::test_twice passed
1 case: 1 passed
test_runs_a_stop.py::test_runs_a_stop in the debugger
> test_runs_a_stop.py test_runs_a_stop
(Pdb) c
test_runs_a_stop.py::test_runs_a_stop passed
1 case: 1 passed
LINES
}

@test "a run of purba in a test under a debugger empties no text of that test" {
  run -0 --separate-stderr purba --passed-output test_runs_purba.py

  [[ "${output}" == *$'    wrote:\n      before the run\n'* ]]
}

@test "with no terminal, breakpoint() reads an empty stdin, and the text shows what pdb said" {
  unset PYTHONBREAKPOINT
  run -4 --separate-stderr purba test_stops.py::test_stops <<<'c'

  # CPython 3.14 asks whether to quit, and then ends the process by SystemExit.
  [[ "${lines[0]}" == 'test_stops.py::test_stops raised: '* ]] || false
  diff -u - <(printf '%s\n' "${lines[@]:1:2}") <<<$'    wrote:\n      before the stop' || false
  grep -Fxq '      (Pdb) ' <<<"${output}" || false
  [[ "${output}" != *'in the debugger'* ]] || false
  [[ -z "${stderr}" ]]
}

@test "what the terminal showed prints once, also where its case or its load fails" {
  unset PYTHONBREAKPOINT
  run -1 typing 'c' purba test_stops_and_fails.py

  stops <<'LINES' || false
test_stops_and_fails.py::test_fails in the debugger
before the stop
> test_stops_and_fails.py test_fails
(Pdb) c
after the stop
test_stops_and_fails.py::test_fails failed
    assert got == 2
      expected  2
      reading   1
test_stops_and_fails.py::test_after failed
    assert got == 2
      expected  2
      reading   1
    wrote:
      held again
2 cases: 2 failed
rerun 2 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES

  run -1 typing 'c' purba --passed-output test_stops.py

  stops <<'LINES' || false
test_stops.py::test_quiet passed
    wrote:
      HIDDEN of a pass
test_stops.py::test_stops in the debugger
before the stop
> test_stops.py test_stops
(Pdb) c
after the stop
test_stops.py::test_stops passed
test_stops.py::test_after failed
    assert got == 2
      expected  2
      reading   1
    wrote:
      held again
3 cases: 2 passed, 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES

  run -4 typing 'c' purba test_load_stops_and_fails.py

  stops <<'LINES'
before the stop
> test_load_stops_and_fails.py <module>
(Pdb) c
after the stop
test_load_stops_and_fails.py project error: RuntimeError: no database
    at test_load_stops_and_fails.py:4
test_load_stops_and_fails.py::test_one blocked: test_load_stops_and_fails.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a second interrupt after a stop prints nothing that the terminal showed" {
  unset PYTHONBREAKPOINT
  # `typing` gives 256 less the number of SIGTERM.
  run -241 typing 'c' purba test_struck_after_a_stop.py

  stops <<'LINES'
test_struck_after_a_stop.py::test_one in the debugger
before the stop
> test_struck_after_a_stop.py test_one
(Pdb) c
purba: interrupt: SIGTERM; a second interrupt exits at once
closing
test_struck_after_a_stop.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_struck_after_a_stop.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a second interrupt at the prompt of a debugger prints the line and the count" {
  unset PYTHONBREAKPOINT
  # The prompt is there before the first signal, however slow the machine is.
  run -241 typing 'strike()' purba test_struck_at_the_prompt.py

  # The prompt may not show again between two signals.
  last=$(tail -n 4 <<<"${output}")
  diff -u - <(printf '%s\n' "${last##*(Pdb) }") <<'LINES'
test_struck_at_the_prompt.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_struck_at_the_prompt.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "one case at a time has the debugger, and the lines of the others wait for it to end" {
  unset PYTHONBREAKPOINT
  # Each prompt stands for longer than the time limit of the case that waits for its turn.
  PAUSE=2.5 run -1 typing 'c c c' purba --cases-at-once 2 test_turns.py

  stops <<'LINES'
test_turns.py::test_first in the debugger
> test_turns.py test_first
(Pdb) c
between the stops
test_turns.py::test_first in the debugger
> test_turns.py test_first
(Pdb) c
test_turns.py::test_before passed
test_turns.py::test_first passed
test_turns.py::test_fails failed
    assert got == 2
      expected  2
      reading   1
    wrote:
      what it wrote
test_turns.py::test_second in the debugger
what the second one wrote
> test_turns.py test_second
(Pdb) c
test_turns.py::test_second passed
test_turns.py::test_last passed
5 cases: 4 passed, 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "the debugger goes next to the case that asked first" {
  unset PYTHONBREAKPOINT
  run -0 typing 'c c c' purba --cases-at-once 3 test_asks_in_turn.py

  stops <<'LINES'
test_asks_in_turn.py::test_first in the debugger
> test_asks_in_turn.py test_first
(Pdb) c
test_asks_in_turn.py::test_first passed
test_asks_in_turn.py::test_third in the debugger
> test_asks_in_turn.py test_third
(Pdb) c
test_asks_in_turn.py::test_second in the debugger
> test_asks_in_turn.py test_second
(Pdb) c
test_asks_in_turn.py::test_second passed
test_asks_in_turn.py::test_third passed
3 cases: 3 passed
LINES
}

@test "a case that runs alone leaves the debugger to one case at a time after it" {
  unset PYTHONBREAKPOINT
  run -0 typing 'c c c c' purba --cases-at-once 2 test_turn_after_alone.py

  stops <<'LINES'
test_turn_after_alone.py::test_alone in the debugger
> test_turn_after_alone.py test_alone
(Pdb) c
test_turn_after_alone.py::test_alone passed
test_turn_after_alone.py::test_first in the debugger
> test_turn_after_alone.py test_first
(Pdb) c
test_turn_after_alone.py::test_first in the debugger
> test_turn_after_alone.py test_first
(Pdb) c
test_turn_after_alone.py::test_first passed
test_turn_after_alone.py::test_second in the debugger
> test_turn_after_alone.py test_second
(Pdb) c
test_turn_after_alone.py::test_second passed
3 cases: 3 passed
LINES
}

@test "an interrupt ends a case that waits for the debugger of another, and it gets no prompt" {
  unset PYTHONBREAKPOINT
  # `typing` gives 256 less the number of SIGTERM.
  run -241 typing 'strike() c c' purba --cases-at-once 2 test_struck_in_turn.py

  # pdb says in other words on each Python that the signal ended `strike()`.
  last=$(tail -n 7 <<<"${output}")
  diff -u - <(printf '%s\n' "${last##*(Pdb) c?}") <<'LINES'
test_struck_in_turn.py::test_first interrupted
test_struck_in_turn.py::test_waits interrupted
    wrote:
      the cleanup of the one that waits
2 cases: 2 interrupted
rerun: purba test_struck_in_turn.py --cases-at-once 2 --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  run -1 grep -F 'test_waits in the debugger' <<<"${output}"
}

@test "pdb.set_trace() stops once, though a replay runs the test for each later expectation" {
  run -0 typing 'c c c' purba test_set_trace_replays.py

  stops <<'LINES'
test_set_trace_replays.py::test_replays in the debugger
> test_set_trace_replays.py count
(Pdb) c
test_set_trace_replays.py::test_replays passed
1 case: 1 passed
LINES
}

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
test_seen.py fingerprint in the case
test_seen.py __eq__ in the case
test_seen.py fingerprint in the case
test_seen.py __repr__ in the case
test_seen.py discard in the case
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
  run -0 --separate-stderr purba test_pdb.py <<<$'n\nn\nn\nc'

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
}

@test "a Pdb of the test's own stops at the line of its call" {
  unset PYTHONBREAKPOINT
  run -0 --separate-stderr purba test_own_pdb.py <<<'c'

  local line=7
  if own_line; then line=6; fi
  [[ "${output}" == *"test_own_pdb.py(${line})add()"* ]] || false
}

@test "a Pdb stops at the line of its call where other tools leave two tool ids free" {
  unset PYTHONBREAKPOINT
  run -0 --separate-stderr purba test_two_free.py <<<'c'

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
  run -0 --separate-stderr purba test_clears.py <<<$'c\nc'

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

  [[ -z "${stderr}" ]] || false
  diff -u - ../seen <<'SEEN'
follows the zygote
follows the case
stopped in the case
SEEN
}

@test "a debugger that replaces os.fork follows no replay" {
  follow
  run -0 --separate-stderr purba test_replay.py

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

  [[ "${output}" == $'loaded\ntest_prints.py::test_prints passed\n1 case: 1 passed' ]] || false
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

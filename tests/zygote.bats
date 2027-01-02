#   the decision:  docs/decisions/each-test-runs-in-a-process-of-its-own.md
#   the decision:  docs/decisions/a-worker-loads-each-module-once.md
#   the decision:  docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0
load held_output.sh

# A test that builds its module in its own folder runs it from that folder, the root.
setup() {
  # Beside `run`, a test keeps each file that a case writes: purba charges the case with one
  # in the folder of the run.
  mkdir "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '[tool.purba]\n' >"${BATS_TEST_TMPDIR}/run/pyproject.toml"
}

@test "a global that a test changes keeps the value of the import in the next test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' \
    'value = "import"' \
    'def test_a():' '    global value' '    value = "test_a"' '    assert value == "test_a"' \
    'def test_b():' '    assert value == "import"' >test_global.py

  run -0 --separate-stderr purba test_global.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_global.py::test_a passed
test_global.py::test_b passed
2 cases: 2 passed
LINES
}

@test "a test whose process exits 0 before its outcome prints raised, and the run exits 4" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import posix' 'def exit_now(code):' '    posix._exit(code)' \
    'def test_one():' '    exit_now(0)' \
    'def test_two():' '    assert 1 == 1' >test_exit.py

  run -4 --separate-stderr purba test_exit.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_exit.py::test_one raised: its process exited 0 before its outcome
test_exit.py::test_two passed
2 cases: 1 passed, 1 raised
rerun 1 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a module body runs once for all its tests" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'from pathlib import Path' \
    'with Path("../body.log").open("a") as log:' '    log.write("body\n")' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1' >test_body.py

  run -0 --separate-stderr purba test_body.py

  local lines
  lines=$(wc -l <../body.log)
  [[ "${lines}" -eq 1 ]]
}

# Python buffers what a module prints to a pipe, and each process that forks
# from the zygote would write that buffer again.
# The text of a load that passes shows where CPython itself wrote in it.
@test "a line that a module prints as it loads prints once" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'print("loaded")' 'compile("1 is 1", "made.py", "eval")' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1' >test_loud.py

  run -0 --separate-stderr purba test_loud.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
loaded
made.py:1: SyntaxWarning: "is" with 'int' literal. Did you mean "=="?
test_loud.py::test_one passed
test_loud.py::test_two passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]] || false
}

# The zygote loads the module once, and finds the thread. Each test then loads
# the module again in its own process.
@test "a module body that leaves a thread alive runs again for each test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import threading' 'from pathlib import Path' \
    'with Path("../body.log").open("a") as log:' '    log.write("body\n")' \
    'threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1' >test_body.py

  run -0 --separate-stderr purba test_body.py

  [[ "${output}" == *$'\n2 cases: 2 passed' ]] || false
  local lines
  lines=$(wc -l <../body.log)
  [[ "${lines}" -eq 3 ]]
}

@test "a file that a module opens as it loads reaches no other test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf 'a\nb\n' >data.txt
  printf '%s\n' 'F = open("data.txt")' \
    'def test_first_reads_a():' '    assert F.readline() == "a\n"' \
    'def test_second_reads_a():' '    assert F.readline() == "a\n"' >test_module_file.py

  run -0 --separate-stderr purba test_module_file.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_module_file.py::test_first_reads_a passed
test_module_file.py::test_second_reads_a passed
2 cases: 2 passed
LINES
}

@test "an anonymous shared mmap that a module makes as it loads reaches no other test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import mmap' 'from pathlib import Path' \
    'with Path("../body.log").open("a") as log:' '    log.write("body\n")' \
    'M = mmap.mmap(-1, 1)' \
    'def test_a_writes():' '    M[0] = 1' '    assert M[0] == 1' \
    'def test_b_reads():' '    assert M[0] == 0' >test_module_mmap.py

  run -0 --separate-stderr purba test_module_mmap.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_module_mmap.py::test_a_writes passed
test_module_mmap.py::test_b_reads passed
2 cases: 2 passed
LINES
  local lines
  lines=$(wc -l <../body.log)
  [[ "${lines}" -eq 3 ]]
}

@test "a module body that keeps a file open to append runs again for each test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'from pathlib import Path' \
    'log = Path("../body.log").open("a")' 'log.write("body\n")' 'log.flush()' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1' >test_body.py

  run -0 --separate-stderr purba test_body.py

  [[ "${output}" == *$'\n2 cases: 2 passed' ]] || false
  local lines
  lines=$(wc -l <../body.log)
  [[ "${lines}" -eq 3 ]]
}

@test "a module body that replaced threading.main_thread runs once" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import threading' 'from pathlib import Path' \
    'with Path("../body.log").open("a") as log:' '    log.write("body\n")' \
    'def replace():' '    threading.main_thread = lambda: None' 'replace()' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1' >test_body.py

  run -0 --separate-stderr purba test_body.py

  [[ "${output}" == *$'\n2 cases: 2 passed' ]] || false
  local lines
  lines=$(wc -l <../body.log)
  [[ "${lines}" -eq 1 ]]
}

# The thread makes the zygote replay the second expectation, and the replay kills
# the zygote. The replay still sends what it read, so the order decides the case,
# and its call raised. The tests after it print as blocked, and one line of the
# module names the end.
@test "a zygote that dies during a replay that sends its verdict blocks each later test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os, signal, threading' 'from pathlib import Path' \
    'def boom():' '    raise ValueError("boom")' \
    'def test_one():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    replay = Path("../ran").exists()' '    Path("../ran").touch()' \
    '    if replay:' '        os.kill(os.getppid(), signal.SIGKILL)' \
    '    assert 1 == 1' '    assert boom() is True' \
    'def test_two():' '    assert 1 == 1' \
    'def test_three():' '    assert 2 == 2' >test_kill.py

  run -4 --separate-stderr purba test_kill.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_kill.py::test_one raised: ValueError: boom
    raised in boom() at test_kill.py:4
test_kill.py project error: the module's process died by SIGKILL
test_kill.py::test_two blocked: the module's process died by SIGKILL
test_kill.py::test_three blocked: the module's process died by SIGKILL
3 cases: 1 raised, 2 blocked; 1 project error
rerun 1 raised, 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

# The thread makes the zygote replay the second expectation. The test's process
# kills the zygote at its exit, after it sent the facts, so no replay reads the
# second expectation alone.
@test "a zygote that dies before a replay gives the case the end, and blocks each later test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import atexit, os, signal, threading' \
    'def test_one():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    atexit.register(os.kill, os.getppid(), signal.SIGKILL)' \
    '    assert 1 == 1' '    assert 2 == 2' \
    'def test_two():' '    assert 1 == 1' >test_late.py

  run -4 --separate-stderr purba test_late.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_late.py::test_one project error: the module's process died by SIGKILL
test_late.py::test_two blocked: the module's process died by SIGKILL
2 cases: 2 blocked; 1 project error
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

# As the case of the replay that kills the zygote, but each expectation holds.
# So the case passes only when purba keeps the verdict that the replay sent
# after the zygote died.
@test "a zygote that dies during a replay keeps the verdict that the replay sends" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os, signal, threading' 'from pathlib import Path' \
    'def test_one():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    replay = Path("../ran").exists()' '    Path("../ran").touch()' \
    '    os.kill(os.getppid(), [0, signal.SIGKILL][replay])' \
    '    assert 1 == 1' '    assert 2 == 2' \
    'def test_two():' '    assert 1 == 1' >test_hold.py

  run -4 --separate-stderr purba test_hold.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_hold.py::test_one passed
test_hold.py project error: the module's process died by SIGKILL
test_hold.py::test_two blocked: the module's process died by SIGKILL
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

# The same, with no test after it: nothing is left to block, so no line names
# the end.
@test "a zygote that dies during the replay of a module's last test names no end" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os, signal, threading' 'from pathlib import Path' \
    'def test_one():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    replay = Path("../ran").exists()' '    Path("../ran").touch()' \
    '    os.kill(os.getppid(), [0, signal.SIGKILL][replay])' \
    '    assert 1 == 1' '    assert 2 == 2' >test_last.py

  run -0 --separate-stderr purba test_last.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_last.py::test_one passed
1 case: 1 passed
LINES
}

# Writes `leave.py`. `leave()` forks a process that holds each pipe of the run for 15
# seconds, and writes its pid in `held`. It closes what bats reads.
leave_a_process() {
  printf '%s\n' 'import os, time' 'from pathlib import Path' 'def leave():' '    pid = os.fork()' \
    '    if pid == 0:' '        null = os.open(os.devnull, os.O_RDWR)' '        os.dup2(null, 1)' \
    '        os.dup2(null, 2)' '        time.sleep(15)' '        os._exit(0)' \
    '    Path("../held").write_text(str(pid))' >leave.py
}

# Fails unless the process of `leave()` still runs, and ends it.
end_the_process() {
  kill "$(<../held)"
}

# Writes `test_held.py`, whose load calls `leave()` and exits.
exit_in_the_load() {
  leave_a_process
  printf '%s\n' 'import os' 'from leave import leave' 'leave()' 'os._exit(3)' \
    'def test_one():' '    assert 1 == 1' >test_held.py
}

# Runs its arguments with SIGCHLD masked, through the Python beside purba, since a
# shell gives no way to mask a signal.
masking_sigchld() {
  local purba
  purba=$(command -v purba)
  "${purba%/*}/python" -c 'import os, signal, sys
signal.pthread_sigmask(signal.SIG_BLOCK, [signal.SIGCHLD])
os.execvp(sys.argv[1], sys.argv[1:])' "$@"
}

# The test outlives the zygote, and sends its facts after purba saw the zygote end. purba
# does not end a process that an `atexit` function starts.
@test "a zygote that dies ends its case, though a process that the test forked runs on" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  leave_a_process
  printf '%s\n' 'import atexit, os, signal, time' 'from leave import leave' 'def test_one():' \
    '    atexit.register(leave)' '    os.kill(os.getppid(), signal.SIGKILL)' \
    '    time.sleep(0.3)' '    assert 1 == 1' \
    'def test_two():' '    assert 2 == 2' >test_held.py

  run -4 --separate-stderr purba test_held.py 3>&-
  end_the_process

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_held.py::test_one passed
test_held.py project error: the module's process died by SIGKILL
test_held.py::test_two blocked: the module's process died by SIGKILL
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

# The replay alone kills the zygote. The thread makes a replay read the second expectation.
@test "a zygote that dies during a replay leaves the case its outcome" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  cat >test_replay_dies.py <<'PY'
import os, signal, threading, time
from pathlib import Path

def test_one():
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    replay = Path("../ran").exists()
    Path("../ran").touch()
    os.kill(os.getppid(), [0, signal.SIGKILL][replay])
    time.sleep(0.3 * replay)
    assert 1 == 1
    assert 2 == 2
PY

  run -0 --separate-stderr purba test_replay_dies.py

  [[ "${output}" == $'test_replay_dies.py::test_one passed\n1 case: 1 passed' ]] || false
}

# The first hook runs in the test's process, and the second one in the zygote. The second
# one is a C function, so the zygote dies as soon as it can after the fork.
@test "a zygote that dies as it forks a test leaves the case its outcome" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  local hook
  for hook in after_in_child=end 'after_in_parent=partial(os.kill, ZYGOTE, signal.SIGKILL)'; do
    printf '%s\n' 'import os, signal, time' 'from functools import partial' \
      'ZYGOTE = os.getpid()' 'def end():' \
      '    os.kill(ZYGOTE, signal.SIGKILL)' '    time.sleep(0.3)' \
      "os.register_at_fork(${hook})" \
      'def test_one():' '    assert 1 == 1' 'def test_two():' '    assert 2 == 2' >test_fork.py

    run -4 --separate-stderr purba test_fork.py

    diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_fork.py::test_one passed
test_fork.py project error: the module's process died by SIGKILL
test_fork.py::test_two blocked: the module's process died by SIGKILL
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  done
}

# The test's process ends in the hook, so it never says that it started. It forks the other
# process there, which runs the hook too.
@test "a test's process that ends in a fork hook ends its case, though another process runs on" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  leave_a_process
  printf '%s\n' 'import os' 'from leave import leave' 'hooks = []' 'def end():' \
    '    hooks.append(1)' '    if len(hooks) == 1:' '        leave()' '        os._exit(7)' \
    'os.register_at_fork(after_in_child=end)' \
    'def test_one():' '    assert 1 == 1' >test_ends.py

  run -4 --separate-stderr purba test_ends.py 3>&-
  end_the_process

  [[ "${output}" == "test_ends.py::test_one raised: its process exited 7 before its outcome"* ]] ||
    false
}

# The zygote ends in the hook of its last fork, so the second case has no process. At the
# first fork, the hook forks the other process, so the hook runs once more.
@test "a zygote that ends before it forks a test ends its case, though another process runs on" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  leave_a_process
  printf '%s\n' 'import os' 'from leave import leave' 'forks = []' 'def end():' \
    '    forks.append(1)' '    if len(forks) == 1:' '        leave()' \
    '    if len(forks) == 3:' '        os._exit(3)' \
    'os.register_at_fork(before=end)' \
    'def test_one():' '    assert 1 == 1' 'def test_two():' '    assert 2 == 2' >test_held.py

  run -4 --separate-stderr purba test_held.py 3>&-
  end_the_process

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_held.py::test_one passed
test_held.py::test_two project error: the module's process exited 3
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a load that exits stops its module, though a process that it forked runs on" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  exit_in_the_load

  run -4 --separate-stderr purba test_held.py 3>&-
  end_the_process

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_held.py project error: its process exited 3 before its load ended
test_held.py::test_one blocked: test_held.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a load that exits stops its module too in a run that starts with SIGCHLD masked" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  exit_in_the_load

  run -4 --separate-stderr masking_sigchld purba test_held.py 3>&-
  end_the_process

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_held.py project error: its process exited 3 before its load ended
test_held.py::test_one blocked: test_held.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

# The pipe of frames ends 0.3 seconds before the process does.
@test "a load that closes each file descriptor and then exits names its exit code" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os, time' 'os.closerange(3, 256)' 'time.sleep(0.3)' 'os._exit(3)' \
    'def test_one():' '    assert 1 == 1' >test_closes.py

  run -4 --separate-stderr purba test_closes.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_closes.py project error: its process exited 3 before its load ended
test_closes.py::test_one blocked: test_closes.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

# Writes `test_forks.py`, whose load forks a process and waits for it to end. Each line of `$@`
# then runs, and `child` is 0 in the forked process alone. The test logs each run of its body.
fork_in_the_load() {
  printf '%s\n' 'import os' 'from pathlib import Path' 'child = os.fork()' \
    'if child:' '    os.waitpid(child, 0)' "$@" \
    'def test_one():' '    with open("../ran", "a") as ran:' '        ran.write("ran\n")' \
    '    got = child > 0' '    assert got is True' >test_forks.py
}

@test "a load that forks a process, and goes on in both, runs each test once, in its own process" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  fork_in_the_load
  printf '%s\n' 'def test_two():' '    with open("../ran", "a") as ran:' \
    '        ran.write("ran\n")' '    got = child > 0' '    assert got is True' >>test_forks.py

  run -0 --separate-stderr purba test_forks.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_forks.py::test_one passed
test_forks.py::test_two passed
2 cases: 2 passed
LINES
  [[ "$(<../ran)" == $'ran\nran' ]]
}

# The pipe stays open, so the process of the case and the replay of its second expectation each
# load the module too.
@test "a second load that forks a process, and goes on in both, runs the test in its own alone" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  fork_in_the_load 'kept = os.pipe()'
  printf '%s\n' '    assert child > 0' >>test_forks.py

  run -0 --separate-stderr purba test_forks.py

  [[ "${output}" == $'test_forks.py::test_one passed\n1 case: 1 passed' ]] || false
  [[ "$(<../ran)" == $'ran\nran' ]]
}

@test "an atexit function of a load that forks a process runs once" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import atexit, os' 'def ends():' '    with open("../ended", "a") as ended:' \
    '        ended.write("ended\n")' 'atexit.register(ends)' 'child = os.fork()' 'if child:' \
    '    os.waitpid(child, 0)' 'def test_one():' '    assert 1 == 1' >test_forks.py

  run -0 --separate-stderr purba test_forks.py

  [[ "${output}" == $'test_forks.py::test_one passed\n1 case: 1 passed' ]] || false
  [[ "$(<../ended)" == ended ]]
}

@test "a load that raises stops its module, though a process that it forked went on" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  fork_in_the_load 'if child:' '    raise ValueError("closed")'

  run -4 --separate-stderr purba test_forks.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_forks.py project error: ValueError: closed
    at test_forks.py:7
test_forks.py::test_one blocked: test_forks.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ ! -e ../ran ]]
}

@test "a second load that raises stops its test, though a process that it forked went on" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  fork_in_the_load 'kept = os.pipe()' 'def closes():' '    raise ValueError("closed")' \
    'if child and Path("../loaded").exists():' '    closes()' 'if child:' \
    '    Path("../loaded").touch()'

  run -4 --separate-stderr purba test_forks.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_forks.py::test_one project error: ValueError: closed
    at test_forks.py:10
    raised in closes() at test_forks.py:8
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ ! -e ../ran ]]
}

@test "a load that exits 0 stops its module, though a process that it forked went on" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  fork_in_the_load 'if child:' '    os._exit(0)'

  run -4 --separate-stderr purba test_forks.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_forks.py project error: its process exited 0 before its load ended
test_forks.py::test_one blocked: test_forks.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ ! -e ../ran ]]
}

@test "a raise in a process that a load forked stops no module, and prints no line" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  fork_in_the_load 'if not child:' '    raise ValueError("closed")'

  run -0 --separate-stderr purba test_forks.py

  [[ "${output}" == $'test_forks.py::test_one passed\n1 case: 1 passed' ]] || false
  [[ -z "${stderr}" ]] || false
  [[ "$(<../ran)" == ran ]]
}

# Runs its arguments below a process that adopts each orphan, and waits for none of them.
# The first process of a container can do that, and an orphan that ended then still has
# its pid. It gets no orphan of a purba that adopts each one first. `prctl(36, 1)` makes
# the process adopt:
# https://man7.org/linux/man-pages/man2/PR_SET_CHILD_SUBREAPER.2const.html
adopting() {
  local purba
  purba=$(command -v purba)
  timeout 20 "${purba%/*}/python" -c 'import ctypes, subprocess, sys
assert ctypes.CDLL(None).prctl(36, 1) == 0
sys.exit(subprocess.run(sys.argv[1:]).returncode)' "$@"
}

@test "a zygote that dies ends its case, below a process that adopts and never waits" {
  [[ "${OSTYPE:-}" == linux* ]] || skip "only Linux gives a process the orphans of another"
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os, signal' 'def test_one():' '    os.kill(os.getppid(), signal.SIGKILL)' \
    '    assert 1 == 1' >test_dies.py

  run -0 --separate-stderr adopting purba test_dies.py

  [[ "${output}" == $'test_dies.py::test_one passed\n1 case: 1 passed' ]] || false
}

@test "a zygote that dies ends its case, below a process that adopts, and another process runs on" {
  [[ "${OSTYPE:-}" == linux* ]] || skip "only Linux gives a process the orphans of another"
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  leave_a_process
  printf '%s\n' 'import atexit, os, signal' 'from leave import leave' 'def test_one():' \
    '    atexit.register(leave)' '    os.kill(os.getppid(), signal.SIGKILL)' \
    '    assert 1 == 1' >test_dies.py

  run -0 --separate-stderr adopting purba test_dies.py 3>&-
  end_the_process

  [[ "${output}" == $'test_dies.py::test_one passed\n1 case: 1 passed' ]] || false
}

@test "a run that starts with SIGCHLD masked gives each test that mask" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal' 'def test_masked():' \
    '    masked = signal.SIGCHLD in signal.pthread_sigmask(signal.SIG_BLOCK, [])' \
    '    assert masked is True' >test_mask.py
  cp test_mask.py test_second_module.py

  run -0 --separate-stderr masking_sigchld purba

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_mask.py::test_masked passed
test_second_module.py::test_masked passed
2 cases: 2 passed
LINES
}

# The module's load leaves a thread alive, so each test's process and each
# replay load the module themselves. Only the replay's load raises.
@test "a replay whose own load raises gives the case the error of that load" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import threading' 'from pathlib import Path' \
    'threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    'if Path("../ran").exists():' '    raise ValueError("the second load")' \
    'def test_one():' '    Path("../ran").touch()' '    assert 1 == 1' '    assert 2 == 2' \
    >test_reload.py

  run -4 --separate-stderr purba test_reload.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_reload.py::test_one project error: ValueError: the second load
    as purba ran the test again, for assert 2 == 2 alone
    at test_reload.py:5
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a module whose body reads the proxies passes a test that reads them again" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import urllib.request' \
    'urllib.request.getproxies()' \
    'def test_one():' \
    '    assert isinstance(urllib.request.getproxies(), dict) is True' >test_proxies.py

  run -0 --separate-stderr purba test_proxies.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_proxies.py::test_one passed
1 case: 1 passed
LINES
}

# The watchdog of `faulthandler` ends the test's process with no signal, since
# `bats --jobs` ignores SIGALRM. The count of the threads shows that the worker
# ended before the `atexit` function ran.
@test "a test that leaves the worker of an executor idle ends" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import atexit' 'import faulthandler' 'import threading' \
    'from concurrent.futures import ThreadPoolExecutor' 'from pathlib import Path' 'POOLS = []' \
    'def ended():' '    Path("../ended").write_text(str(threading.active_count()))' \
    'def test_one():' '    faulthandler.dump_traceback_later(5, exit=True)' \
    '    atexit.register(ended)' '    pool = ThreadPoolExecutor(1)' '    POOLS.append(pool)' \
    '    got = pool.submit(int, "41").result()' '    assert got == 41' >test_pool.py

  run -0 --separate-stderr purba test_pool.py

  [[ "${output}" == $'test_pool.py::test_one passed\n1 case: 1 passed' ]] || false
  [[ -z "${stderr}" ]] || false
  [[ "$(<../ended)" == 1 ]]
}

@test "a test that leaves a process executor and a thread executor open ends" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # The timer stops both, so no worker process outlives a failed test.
  printf '%s\n' 'import threading' \
    'from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor' \
    'from pathlib import Path' 'POOLS = []' \
    'def stop():' '    Path("../hung").touch()' '    [pool.shutdown() for pool in POOLS]' \
    'def test_one():' '    POOLS.extend([ProcessPoolExecutor(1), ThreadPoolExecutor(1)])' \
    '    got = [pool.submit(int, "41").result() for pool in POOLS]' \
    '    timer = threading.Timer(5, stop)' '    timer.daemon = True' '    timer.start()' \
    '    assert got == [41, 41]' >test_pool.py

  run -4 --separate-stderr purba test_pool.py

  # The start method of the Python decides which processes the executor leaves.
  local left='test_pool.py::test_one project error: [process-left-alive] the case left '
  [[ "${lines[0]}" == 'test_pool.py::test_one passed' ]] || false
  [[ "${lines[1]}" == "${left}"* ]] || false
  [[ "${lines[2]}" == '1 case: 1 passed; 1 project error' ]] || false
  [[ ! -e ../hung ]]
}

# Python refuses that executor too, since nothing would stop its worker.
@test "a thread that opens the first executor after the test returned charges the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import atexit' 'import faulthandler' 'import threading' 'import time' \
    'from pathlib import Path' 'POOLS = []' \
    'def late():' '    time.sleep(0.3)' '    from concurrent.futures import ThreadPoolExecutor' \
    '    POOLS.append(ThreadPoolExecutor(1))' '    POOLS[0].submit(int, "41").result()' \
    'def test_one():' '    faulthandler.dump_traceback_later(5, exit=True)' \
    '    atexit.register(Path("../ended").touch)' \
    '    threading.Thread(target=late, name="late").start()' '    got = 41' \
    '    assert got == 41' >test_first.py

  run -4 --separate-stderr purba test_first.py

  local raised="RuntimeError: can't register atexit after shutdown"
  screen_is <<LINES || false
test_first.py::test_one passed
test_first.py::test_one project error: thread late raised ${raised}
    wrote:
      Exception in thread late:
      ${raised}
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -e ../ended ]]
}

@test "the error of a thread that a late thread starts charges the test, down a chain of three" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import threading' 'import time' \
    'def last():' '    time.sleep(0.3)' '    raise ValueError("late")' \
    'def middle():' '    time.sleep(0.3)' '    threading.Thread(target=last, name="last").start()' \
    'def first():' '    time.sleep(0.3)' '    threading.Thread(target=middle).start()' \
    'def test_one():' '    threading.Thread(target=first).start()' '    got = 41' \
    '    assert got == 41' >test_late.py

  run -4 --separate-stderr purba test_late.py

  screen_is <<'LINES'
test_late.py::test_one passed
test_late.py::test_one project error: thread last raised ValueError: late
    wrote:
      Exception in thread last:
      ValueError: late
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a test that leaves a thread which waits for the main thread ends" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import faulthandler' 'import threading' 'import time' \
    'def poll():' '    while threading.main_thread().is_alive():' '        time.sleep(0.05)' \
    'def replace():' '    threading.main_thread = lambda: None' \
    'def test_joins():' '    faulthandler.dump_traceback_later(5, exit=True)' \
    '    threading.Thread(target=threading.main_thread().join).start()' \
    '    got = 41' '    assert got == 41' \
    'def test_polls():' '    faulthandler.dump_traceback_later(5, exit=True)' \
    '    threading.Thread(target=poll).start()' '    got = 42' '    assert got == 42' \
    'def test_replaces():' '    faulthandler.dump_traceback_later(5, exit=True)' \
    '    threading.Thread(target=threading.main_thread().join).start()' '    replace()' \
    '    got = 43' '    assert got == 43' >test_waits.py

  run -0 --separate-stderr purba test_waits.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_waits.py::test_joins passed
test_waits.py::test_polls passed
test_waits.py::test_replaces passed
3 cases: 3 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "the error of a thread that waited for the main thread charges the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import faulthandler' 'import threading' \
    'def late():' '    threading.main_thread().join()' '    raise ValueError("late")' \
    'def test_one():' '    faulthandler.dump_traceback_later(5, exit=True)' \
    '    threading.Thread(target=late, name="late").start()' '    got = 41' \
    '    assert got == 41' >test_late.py

  run -4 --separate-stderr purba test_late.py

  screen_is <<'LINES'
test_late.py::test_one passed
test_late.py::test_one project error: thread late raised ValueError: late
    wrote:
      Exception in thread late:
      ValueError: late
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

# The hook starts the thread in each process that purba forks, before any load.
@test "the error of a thread that a fork hook starts before the load charges the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os' 'import threading' \
    'def early():' '    threading.main_thread().join()' '    raise ValueError("early")' \
    'def start():' '    threading.Thread(target=early, name="early").start()' \
    'os.register_at_fork(after_in_child=start)' >sitecustomize.py
  printf '%s\n' 'import faulthandler' \
    'def test_one():' '    faulthandler.dump_traceback_later(5, exit=True)' \
    '    got = 41' '    assert got == 41' >test_early.py

  run -4 --separate-stderr env PYTHONPATH="${PWD}" purba test_early.py

  screen_is <<'LINES'
test_early.py::test_one passed
test_early.py::test_one project error: thread early raised ValueError: early
    wrote:
      Exception in thread early:
      ValueError: early
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "the error of a thread that an atexit function of the test starts charges the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import atexit' 'import threading' \
    'def late():' '    raise ValueError("late")' \
    'def leaves():' '    thread = threading.Thread(target=late, name="late")' \
    '    thread.start()' '    thread.join()' \
    'def test_one():' '    atexit.register(leaves)' '    got = 1' \
    '    assert got == 1' >test_ends.py

  run -4 --separate-stderr purba test_ends.py

  screen_is <<'LINES'
test_ends.py::test_one passed
test_ends.py::test_one project error: thread late raised ValueError: late
    wrote:
      Exception in thread late:
      ValueError: late
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "the error of a thread charges the test whose fixture raised after it started the thread" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '[tool.purba]\n' >pyproject.toml
  printf '%s\n' 'import threading' 'import time' 'from purba import use' \
    'def late():' '    time.sleep(0.3)' '    raise ValueError("late")' \
    'def lend():' '    threading.Thread(target=late, name="late").start()' \
    '    raise ValueError("closed")' \
    'def test_one(n=use(lend)):' '    got = n' '    assert got == 1' >test_stopped.py

  run -4 --separate-stderr purba test_stopped.py

  screen_is <<'LINES'
test_stopped.py::test_one project error: lend raised ValueError: closed
    raised in lend() at test_stopped.py:9
test_stopped.py::test_one project error: thread late raised ValueError: late
    wrote:
      Exception in thread late:
      ValueError: late
1 case: 1 blocked; 2 project errors
rerun 1 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

# The thread that waits makes each test's process load the module, and only that load raises.
@test "a load that raises only in a test's process still gives the error of its thread" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '[tool.purba]\n' >pyproject.toml
  printf '%s\n' 'import threading' 'from pathlib import Path' \
    'def late():' '    raise ValueError("late")' \
    'threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    'loaded = Path("../loaded")' 'if loaded.exists():' \
    '    thread = threading.Thread(target=late, name="late")' '    thread.start()' \
    '    thread.join()' '    raise ValueError("closed")' 'loaded.touch()' \
    'def test_one():' '    got = 1' '    assert got == 1' >test_second_load.py

  run -4 --separate-stderr purba test_second_load.py

  screen_is <<'LINES'
test_second_load.py::test_one project error: ValueError: closed
    at test_second_load.py:11
test_second_load.py project error: thread late raised ValueError: late
    wrote:
      Exception in thread late:
      ValueError: late
1 case: 1 blocked; 2 project errors
rerun 1 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

# On 3.12, the call leaves no lock of the main thread that purba could release.
@test "the error of a thread charges the test after the test shuts threading down itself" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import threading' 'import time' \
    'def late():' '    time.sleep(0.3)' '    raise ValueError("late")' \
    'def test_one():' '    threading._shutdown()' \
    '    threading.Thread(target=late, name="late").start()' '    got = 41' \
    '    assert got == 41' >test_late.py

  run -4 --separate-stderr purba test_late.py

  [[ "${output}" == *'project error: thread late raised ValueError: late'* ]]
}

@test "a thread that a module starts and that waits for the main thread holds no test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import faulthandler' 'import threading' \
    'threading.Thread(target=threading.main_thread().join).start()' \
    'def test_one():' '    faulthandler.dump_traceback_later(5, exit=True)' \
    '    got = 41' '    assert got == 41' \
    'def test_two():' '    faulthandler.dump_traceback_later(5, exit=True)' \
    '    got = 42' '    assert got == 42' >test_loads.py

  run -0 --separate-stderr purba test_loads.py

  local passed=$'test_loads.py::test_one passed\ntest_loads.py::test_two passed'
  [[ "${output}" == "${passed}"$'\n2 cases: 2 passed' ]] || false
  [[ -z "${stderr}" ]]
}

@test "the error of a daemon thread that waited for the main thread charges the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import faulthandler' 'import threading' \
    'def late():' '    threading.main_thread().join()' '    raise ValueError("late")' \
    'def test_one():' '    faulthandler.dump_traceback_later(5, exit=True)' \
    '    waits = threading.Thread(target=late, name="late", daemon=True)' '    waits.start()' \
    '    threading.Thread(target=waits.join).start()' '    got = 41' \
    '    assert got == 41' >test_daemon.py

  run -4 --separate-stderr purba test_daemon.py

  screen_is <<'LINES'
test_daemon.py::test_one passed
test_daemon.py::test_one project error: thread late raised ValueError: late
    wrote:
      Exception in thread late:
      ValueError: late
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "the main thread is done in an atexit function of a test that leaves no thread" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import atexit' 'import threading' 'from pathlib import Path' \
    'def ended():' '    Path("../ended").write_text(str(threading.main_thread().is_alive()))' \
    'def test_one():' '    atexit.register(ended)' '    got = 41' \
    '    assert got == 41' >test_done.py

  run -0 --separate-stderr purba test_done.py

  [[ "$(<../ended)" == False ]]
}

@test "the main thread is alive for a worker of an executor that outlives the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import threading' 'import time' \
    'from concurrent.futures import ThreadPoolExecutor' 'from pathlib import Path' 'POOLS = []' \
    'def busy():' '    time.sleep(0.3)' \
    '    Path("../ended").write_text(str(threading.main_thread().is_alive()))' \
    'def test_one():' '    POOLS.append(ThreadPoolExecutor(1))' '    POOLS[0].submit(busy)' \
    '    got = 41' '    assert got == 41' >test_busy.py

  run -0 --separate-stderr purba test_busy.py

  [[ "$(<../ended)" == True ]]
}

# On 3.12, the main thread and each waiting thread meet at one lock. `_stop` asserts
# that nobody holds it, so each thread holds it longer than `_stop` waits here.
@test "two threads that wait for the main thread at once add no error, and hide none" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import faulthandler' 'import linecache' 'import sys' 'import threading' \
    'import time' 'def hold(frame, event, _arg):' \
    '    line = linecache.getline(frame.f_code.co_filename, frame.f_lineno).strip()' \
    '    if event == "line" and line == "lock.release()":' '        time.sleep(0.4)' \
    '    return hold' \
    'def wait():' '    sys.settrace(hold)' '    threading.main_thread().join()' \
    'def late():' '    time.sleep(1)' '    raise ValueError("late")' \
    'def slow_stop():' '    main = threading.main_thread()' \
    '    stop = getattr(main, "_stop", None)' '    main._stop = lambda: (time.sleep(0.1), stop())' \
    'def test_one():' '    faulthandler.dump_traceback_later(5, exit=True)' '    slow_stop()' \
    '    threading.Thread(target=wait).start()' '    threading.Thread(target=wait).start()' \
    '    threading.Thread(target=late, name="late").start()' \
    '    got = 41' '    assert got == 41' >test_two.py

  run -4 --separate-stderr purba test_two.py

  screen_is <<'LINES'
test_two.py::test_one passed
test_two.py::test_one project error: thread late raised ValueError: late
    wrote:
      Exception in thread late:
      ValueError: late
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

# A later version of Python can rename `_set_done`.
@test "the error of a thread charges the test when purba finds no way to mark the main thread" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import threading' 'import time' \
    'def late():' '    time.sleep(0.3)' '    raise ValueError("late")' \
    'def test_one():' '    main = threading.main_thread()' \
    '    main._os_thread_handle = main._handle = object()' '    main._tstate_lock = None' \
    '    threading.Thread(target=late, name="late").start()' '    got = 41' \
    '    assert got == 41' >test_late.py

  run -4 --separate-stderr purba test_late.py

  [[ "${output}" == *'project error: thread late raised ValueError: late'* ]]
}

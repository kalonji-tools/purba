#   the decision:  docs/decisions/each-test-runs-in-a-process-of-its-own.md
#   the decision:  docs/decisions/a-worker-loads-each-module-once.md
#   the decision:  docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

# A test that builds its module in its own folder runs it from that folder, the root.
setup() {
  printf '[tool.purba]\n' >"${BATS_TEST_TMPDIR:?set by bats}/pyproject.toml"
}

@test "a global that a test changes keeps the value of the import in the next test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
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
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'import posix' 'def exit_now(code):' '    posix._exit(code)' \
    'def test_one():' '    exit_now(0)' \
    'def test_two():' '    assert 1 == 1' >test_exit.py

  run -4 --separate-stderr purba test_exit.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_exit.py::test_one raised: its process exited 0 before its outcome
test_exit.py::test_two passed
2 cases: 1 passed, 1 raised
rerun 1 raised: purba @.purba/failed.q
LINES
}

@test "a module body runs once for all its tests" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'from pathlib import Path' \
    'with Path("body.log").open("a") as log:' '    log.write("body\n")' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1' >test_body.py

  run -0 --separate-stderr purba test_body.py

  local lines
  lines=$(wc -l <body.log)
  [[ "${lines}" -eq 1 ]]
}

# Python buffers what a module prints to a pipe, and each process that forks
# from the zygote would write that buffer again.
@test "a line that a module prints as it loads prints once" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'print("loaded")' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1' >test_loud.py

  run -0 --separate-stderr purba test_loud.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
loaded
test_loud.py::test_one passed
test_loud.py::test_two passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]] || false
}

# The zygote loads the module once, and finds the thread. Each test then loads
# the module again in its own process.
@test "a module body that leaves a thread alive runs again for each test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'import threading' 'from pathlib import Path' \
    'with Path("body.log").open("a") as log:' '    log.write("body\n")' \
    'threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1' >test_body.py

  run -0 --separate-stderr purba test_body.py

  [[ "${output}" == *$'\n2 cases: 2 passed' ]] || false
  local lines
  lines=$(wc -l <body.log)
  [[ "${lines}" -eq 3 ]]
}

@test "a file that a module opens as it loads reaches no other test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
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
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'import mmap' 'from pathlib import Path' \
    'with Path("body.log").open("a") as log:' '    log.write("body\n")' \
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
  lines=$(wc -l <body.log)
  [[ "${lines}" -eq 3 ]]
}

@test "a module body that keeps a file open to append runs again for each test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'from pathlib import Path' \
    'log = Path("body.log").open("a")' 'log.write("body\n")' 'log.flush()' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1' >test_body.py

  run -0 --separate-stderr purba test_body.py

  [[ "${output}" == *$'\n2 cases: 2 passed' ]] || false
  local lines
  lines=$(wc -l <body.log)
  [[ "${lines}" -eq 3 ]]
}

@test "a module body that replaced threading.main_thread runs once" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'import threading' 'from pathlib import Path' \
    'with Path("body.log").open("a") as log:' '    log.write("body\n")' \
    'def replace():' '    threading.main_thread = lambda: None' 'replace()' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1' >test_body.py

  run -0 --separate-stderr purba test_body.py

  [[ "${output}" == *$'\n2 cases: 2 passed' ]] || false
  local lines
  lines=$(wc -l <body.log)
  [[ "${lines}" -eq 1 ]]
}

# The thread makes the zygote replay the second expectation, and the replay kills
# the zygote. The replay still sends what it read, so the order decides the case,
# and its call raised. The tests after it print as blocked, and one line of the
# module names the end.
@test "a zygote that dies during a replay that sends its verdict blocks each later test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'import os, signal, threading' 'from pathlib import Path' \
    'def boom():' '    raise ValueError("boom")' \
    'def test_one():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    replay = Path("ran").exists()' '    Path("ran").touch()' \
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
rerun 1 raised, 2 blocked: purba @.purba/failed.q
LINES
}

# The thread makes the zygote replay the second expectation. The test's process
# kills the zygote at its exit, after it sent the facts, so no replay reads the
# second expectation alone.
@test "a zygote that dies before a replay gives the case the end, and blocks each later test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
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
rerun 2 blocked: purba @.purba/failed.q
LINES
}

# As the case of the replay that kills the zygote, but each expectation holds.
# So the case passes only when purba keeps the verdict that the replay sent
# after the zygote died.
@test "a zygote that dies during a replay keeps the verdict that the replay sends" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'import os, signal, threading' 'from pathlib import Path' \
    'def test_one():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    replay = Path("ran").exists()' '    Path("ran").touch()' \
    '    os.kill(os.getppid(), [0, signal.SIGKILL][replay])' \
    '    assert 1 == 1' '    assert 2 == 2' \
    'def test_two():' '    assert 1 == 1' >test_hold.py

  run -4 --separate-stderr purba test_hold.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_hold.py::test_one passed
test_hold.py project error: the module's process died by SIGKILL
test_hold.py::test_two blocked: the module's process died by SIGKILL
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
}

# The same, with no test after it: nothing is left to block, so no line names
# the end.
@test "a zygote that dies during the replay of a module's last test names no end" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'import os, signal, threading' 'from pathlib import Path' \
    'def test_one():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    replay = Path("ran").exists()' '    Path("ran").touch()' \
    '    os.kill(os.getppid(), [0, signal.SIGKILL][replay])' \
    '    assert 1 == 1' '    assert 2 == 2' >test_last.py

  run -0 --separate-stderr purba test_last.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_last.py::test_one passed
1 case: 1 passed
LINES
}

# The module's load leaves a thread alive, so each test's process and each
# replay load the module themselves. Only the replay's load raises.
@test "a replay whose own load raises gives the case the error of that load" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'import threading' 'from pathlib import Path' \
    'threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    'if Path("ran").exists():' '    raise ValueError("the second load")' \
    'def test_one():' '    Path("ran").touch()' '    assert 1 == 1' '    assert 2 == 2' \
    >test_reload.py

  run -4 --separate-stderr purba test_reload.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_reload.py::test_one project error: ValueError: the second load
    as purba read assert 2 == 2 alone
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
}

@test "a module whose body reads the proxies passes a test that reads them again" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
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
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'import atexit' 'import faulthandler' 'import threading' \
    'from concurrent.futures import ThreadPoolExecutor' 'from pathlib import Path' 'POOLS = []' \
    'def ended():' '    Path("ended").write_text(str(threading.active_count()))' \
    'def test_one():' '    faulthandler.dump_traceback_later(5, exit=True)' \
    '    atexit.register(ended)' '    pool = ThreadPoolExecutor(1)' '    POOLS.append(pool)' \
    '    got = pool.submit(int, "41").result()' '    assert got == 41' >test_pool.py

  run -0 --separate-stderr purba test_pool.py

  [[ "${output}" == $'test_pool.py::test_one passed\n1 case: 1 passed' ]] || false
  [[ -z "${stderr}" ]] || false
  [[ "$(<ended)" == 1 ]]
}

@test "a test that leaves a process executor and a thread executor open ends" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  # The timer stops both, so no worker process outlives a failed test.
  printf '%s\n' 'import threading' \
    'from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor' \
    'from pathlib import Path' 'POOLS = []' \
    'def stop():' '    Path("hung").touch()' '    [pool.shutdown() for pool in POOLS]' \
    'def test_one():' '    POOLS.extend([ProcessPoolExecutor(1), ThreadPoolExecutor(1)])' \
    '    got = [pool.submit(int, "41").result() for pool in POOLS]' \
    '    timer = threading.Timer(5, stop)' '    timer.daemon = True' '    timer.start()' \
    '    assert got == [41, 41]' >test_pool.py

  run -0 --separate-stderr purba test_pool.py

  [[ "${output}" == $'test_pool.py::test_one passed\n1 case: 1 passed' ]] || false
  [[ ! -e hung ]]
}

# Python refuses that executor too, since nothing would stop its worker.
@test "a thread that opens the first executor after the test returned charges the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'import atexit' 'import faulthandler' 'import threading' 'import time' \
    'from pathlib import Path' 'POOLS = []' \
    'def late():' '    time.sleep(0.3)' '    from concurrent.futures import ThreadPoolExecutor' \
    '    POOLS.append(ThreadPoolExecutor(1))' '    POOLS[0].submit(int, "41").result()' \
    'def test_one():' '    faulthandler.dump_traceback_later(5, exit=True)' \
    '    atexit.register(Path("ended").touch)' \
    '    threading.Thread(target=late, name="late").start()' '    got = 41' \
    '    assert got == 41' >test_first.py

  run -4 --separate-stderr purba test_first.py

  local raised="RuntimeError: can't register atexit after shutdown"
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_first.py::test_one passed
test_first.py::test_one project error: thread late raised ${raised}
1 case: 1 passed; 1 project error
LINES
  [[ -e ended ]]
}

@test "the error of a thread that a late thread starts charges the test, down a chain of three" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'import threading' 'import time' \
    'def last():' '    time.sleep(0.3)' '    raise ValueError("late")' \
    'def middle():' '    time.sleep(0.3)' '    threading.Thread(target=last, name="last").start()' \
    'def first():' '    time.sleep(0.3)' '    threading.Thread(target=middle).start()' \
    'def test_one():' '    threading.Thread(target=first).start()' '    got = 41' \
    '    assert got == 41' >test_late.py

  run -4 --separate-stderr purba test_late.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_late.py::test_one passed
test_late.py::test_one project error: thread last raised ValueError: late
1 case: 1 passed; 1 project error
LINES
}

#   the decision:
# docs/decisions/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads.md
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line. So `run -N`
# checks each exit code.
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

setup_file() {
  local out="${BATS_FILE_TMPDIR:?set by bats}" os purba
  os=$(uname)
  purba=$(command -v purba)
  export PURBA="${purba}" PYTHON="${purba%/*}/python"
  if [[ "${os}" == Darwin ]]; then
    cc -dynamiclib -o "${out}/refuse-fork.dylib" "${BATS_TEST_DIRNAME}/fork/refuse-fork.c"
    export REFUSE_LIB="${out}/refuse-fork.dylib" PRELOAD_VAR=DYLD_INSERT_LIBRARIES
  else
    cc -shared -fPIC -o "${out}/refuse-fork.so" "${BATS_TEST_DIRNAME}/fork/refuse-fork.c" -ldl
    export REFUSE_LIB="${out}/refuse-fork.so" PRELOAD_VAR=LD_PRELOAD
  fi
  EAGAIN=$("${PYTHON}" -c \
    'import errno, os; print(f"{os.strerror(errno.EAGAIN)} (os error {errno.EAGAIN})")')
  export EAGAIN
}

# Runs what the query $1 picks, or `test_arm.py`. Exits 124 when purba runs 30 seconds. macOS
# has no `timeout`.
refusing() {
  "${PYTHON}" - "${PRELOAD_VAR}=${REFUSE_LIB}" "REFUSE_FORK_FILE=${PWD%/*}/refuse" \
    "${1:-test_arm.py}" <<'PY'
import os, signal, subprocess, sys

*pairs, query = sys.argv[1:]
env = dict(os.environ, **dict(pair.split("=", 1) for pair in pairs))
child = subprocess.Popen([os.environ["PURBA"], query], env=env, start_new_session=True)
try:
    code = child.wait(timeout=30)
except subprocess.TimeoutExpired:
    code = 124
try:
    os.killpg(child.pid, signal.SIGKILL)
except ProcessLookupError:
    pass
child.wait()
sys.exit(code)
PY
}

check() {
  diff -u - <(printf '%s\n' "${output}") || return 1
  [[ -z "${stderr}" ]]
}

@test "a refused fork of the zygote blocks each test of the module" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    assert 2 == 2' >test_arm.py
  : >../refuse

  run -4 --separate-stderr refusing
  check <<LINES
test_arm.py project error: purba cannot fork: ${EAGAIN}
test_arm.py::test_one blocked: test_arm.py did not load
test_arm.py::test_two blocked: test_arm.py did not load
2 cases: 2 blocked; 1 project error
rerun 2 blocked: purba @.purba/failed.q
LINES
}

# purba forks its guard first, and not through `os.fork`. So the stand-in lets each fork
# after that one pass.
@test "a run goes on without its guard when the operating system refuses that fork" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  mkdir ../allows
  printf '%s\n' 'import os' 'from pathlib import Path' 'fork = os.fork' 'def allows():' \
    '    Path("../refuse").unlink(missing_ok=True)' '    return fork()' 'os.fork = allows' \
    >../allows/sitecustomize.py
  printf '%s\n' 'def test_one():' '    assert 1 == 1' >test_arm.py
  : >../refuse

  PYTHONPATH=../allows run -0 --separate-stderr refusing
  check <<LINES
test_arm.py::test_one passed
1 case: 1 passed
LINES
  [[ ! -e ../refuse ]]
}

# Makes two modules that share the library `first`, and refuses the fork number $1 alone. A
# fork hook of Python counts the forks, and the guard's calls none. With no refusal, purba
# forks a holder (1), which forks the zygote of `test_arm.py` (2). That one forks the test (3).
# The holder then forks a further one (4), which forks the zygote of `test_more.py` (5).
shares() {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run" || return
  mkdir ../site
  local log='with open("../loads", "a") as loads: loads.write(f"{__name__}\n")'
  printf '%s\n' "${log}" >../site/first.py
  printf '%s\n' "${log}" >../site/second.py
  printf '%s\n' 'import first' 'def test_one():' '    assert first.__name__ == "first"' >test_arm.py
  printf '%s\n' 'import first' 'import second' 'def test_two():' \
    '    assert second.__name__ == "second"' >test_more.py
  printf '%s\n' 'import os' 'from itertools import count' 'from pathlib import Path' \
    'def refuses():' '    with open("../forks", "a") as forks: forks.write("fork\n")' \
    '    number = len(Path("../forks").read_text().splitlines())' \
    "    if number == $1: Path('../refuse').touch()" \
    '    else: Path("../refuse").unlink(missing_ok=True)' \
    'os.register_at_fork(before=refuses)' >../site/sitecustomize.py
  export PYTHONPATH=../site
}

@test "a refused fork of a holder leaves its libraries to the zygote of each module" {
  shares 1
  run -0 --separate-stderr refusing 'path(test_*.py)'
  check <<'LINES'
test_arm.py::test_one passed
test_more.py::test_two passed
2 cases: 2 passed
LINES
  diff -u - ../loads < <(printf '%s\n' first first second)
}

@test "a refused fork of a further holder leaves the library it adds to the zygote" {
  shares 4
  run -0 --separate-stderr refusing 'path(test_*.py)'
  check <<'LINES'
test_arm.py::test_one passed
test_more.py::test_two passed
2 cases: 2 passed
LINES
  diff -u - ../loads < <(printf '%s\n' first second)
}

@test "a holder's refused fork of a zygote blocks the tests of that module alone" {
  shares 2
  run -4 --separate-stderr refusing 'path(test_*.py)'
  check <<LINES
test_arm.py project error: purba cannot fork: ${EAGAIN}
test_arm.py::test_one blocked: test_arm.py did not load
test_more.py::test_two passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  diff -u - ../loads < <(printf '%s\n' first second)
}

@test "a load that an interrupt lands in, with a thread alive, forks no second zygote" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, threading' \
    'threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    'open("../refuse", "w").close()' 'signal.raise_signal(signal.SIGINT)' \
    'def test_one():' '    assert 1 == 1' 'def test_two():' '    assert 2 == 2' >test_arm.py

  # purba dies by SIGINT, so `refusing` exits 254.
  run -254 --separate-stderr refusing
  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
2 cases: 2 unreached
rerun: purba test_arm.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == 'purba: interrupt: SIGINT; a second interrupt exits at once' ]]
}

@test "a load that an interrupt lands in keeps its thread's error, and forks no second zygote" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, threading' \
    'loader = threading.Thread(target=lambda: 1 / 0, name="L")' 'loader.start()' 'loader.join()' \
    'threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    'open("../refuse", "w").close()' 'signal.raise_signal(signal.SIGINT)' \
    'def test_one():' '    assert 1 == 1' 'def test_two():' '    assert 2 == 2' >test_arm.py

  run -254 --separate-stderr refusing
  screen_is <<'LINES' || false
test_arm.py project error: thread L raised ZeroDivisionError: division by zero
    wrote:
      Exception in thread L:
      ZeroDivisionError: division by zero
2 cases: 2 unreached; 1 project error
rerun: purba test_arm.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == 'purba: interrupt: SIGINT; a second interrupt exits at once' ]]
}

@test "a refused fork of a test is a project error of its case" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'open("../refuse", "w").close()' 'def test_one():' '    assert 1 == 1' >test_arm.py

  run -4 --separate-stderr refusing
  check <<LINES
test_arm.py::test_one project error: purba cannot fork: ${EAGAIN}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "after a refused fork, the next test still ignores SIGCHLD as its module does" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # The hook runs in the zygote after the refused fork, and removes the file that refuses the next.
  printf '%s\n' 'import ctypes' 'import os' 'import signal' 'from pathlib import Path' '' \
    'libc = ctypes.CDLL(None)' 'signal.signal(signal.SIGCHLD, signal.SIG_IGN)' \
    'Path("../refuse").touch()' \
    'os.register_at_fork(after_in_parent=lambda: Path("../refuse").unlink(missing_ok=True))' '' '' \
    'def handler():' '    action = ctypes.create_string_buffer(256)' \
    '    libc.sigaction(signal.SIGCHLD, None, action)' \
    '    return ctypes.c_void_p.from_buffer(action).value' '' '' \
    'def test_refused():' '    assert 1 == 1' '' '' \
    'def test_next():' '    assert handler() == 1' >test_arm.py

  run -4 --separate-stderr refusing
  check <<LINES
test_arm.py::test_refused project error: purba cannot fork: ${EAGAIN}
test_arm.py::test_next passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a refused fork names its own error, and not that of a hook after it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # The hook makes a call of the system fail, and raises nothing.
  printf '%s\n' 'import os' \
    'os.register_at_fork(after_in_parent=lambda: os.path.exists("absent"))' \
    'open("../refuse", "w").close()' 'def test_one():' '    assert 1 == 1' >test_arm.py

  run -4 --separate-stderr refusing
  check <<LINES
test_arm.py::test_one project error: purba cannot fork: ${EAGAIN}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "after a refused fork, a child that the test forks has the handlers it has without purba" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # The test forks as its process ends, after purba's refused fork of a reader.
  printf '%s\n' 'import atexit' 'import os' 'import signal' 'from pathlib import Path' '' '' \
    'def forks():' '    Path("../refuse").unlink()' '    child = os.fork()' '    if child == 0:' \
    '        Path("../handler").write_text(repr(signal.getsignal(signal.SIGTERM)))' \
    '        os._exit(0)' '    os.waitpid(child, 0)' '' '' \
    'def test_one():' '    atexit.register(forks)' '    Path("../refuse").touch()' \
    '    assert 1 == 2' '    assert 2 == 2' >test_arm.py

  run -4 --separate-stderr refusing
  check <<LINES
test_arm.py::test_one project error: purba cannot fork to read an expectation alone: ${EAGAIN}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  diff -u - ../handler < <(printf '<Handlers.SIG_DFL: 0>')
}

@test "a refused fork of the process of a shared stock is a project error of its case" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # The start of First refuses the fork for Second.
  printf '%s\n' 'from pathlib import Path' 'from purba import Fingerprints, Shared, use' \
    'class First(Shared[int], Fingerprints[int]):' '    def start(self) -> int:' \
    '        Path("../refuse").touch()' '        return 1' \
    '    def stop(self, value: int, /) -> None:' '        Path("../stopped").touch()' \
    '    def fingerprint(self, value: int, /) -> object:' '        return 0' \
    'class Second(First):' '    pass' \
    'def test_one(a: int = use(First), b: int = use(Second)) -> None:' '    got = a + b' \
    '    assert got == 2' >test_arm.py

  run -4 --separate-stderr refusing
  check <<LINES
test_arm.py::test_one project error: purba cannot fork: ${EAGAIN}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -e ../stopped ]]
}

@test "a refused fork of a replay, while a thread is alive, is a project error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import threading' 'def test_one():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    open("../refuse", "w").close()' '    assert 1 == 2' '    assert 2 == 2' >test_arm.py

  run -4 --separate-stderr refusing
  check <<LINES
test_arm.py::test_one project error: purba cannot fork to read an expectation alone: ${EAGAIN}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a raise decides the case before a refused fork of a replay" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import threading' 'def boom():' '    raise ValueError("boom")' 'def test_one():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    open("../refuse", "w").close()' '    assert 1 == 1' '    assert 2 == 2' \
    '    assert boom() is True' >test_arm.py

  run -4 --separate-stderr refusing
  check <<'LINES'
test_arm.py::test_one raised: ValueError: boom
    raised in boom() at test_arm.py:3
1 case: 1 raised
rerun 1 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a refused fork of a reader, with no thread, is a project error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'def test_one():' \
    '    open("../refuse", "w").close()' '    assert 1 == 2' '    assert 2 == 2' >test_arm.py

  run -4 --separate-stderr refusing
  check <<LINES
test_arm.py::test_one project error: purba cannot fork to read an expectation alone: ${EAGAIN}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "the library refuses no fork while the file refuse is absent" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import threading' 'def test_thread():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    assert 1 == 2' '    assert 2 == 2' \
    'def test_plain():' '    assert 1 == 2' '    assert 2 == 2' >test_arm.py

  run -1 --separate-stderr refusing
  check <<'LINES'
test_arm.py::test_thread failed
    assert 1 == 2
      expected  2
      reading   1
test_arm.py::test_plain failed
    assert 1 == 2
      expected  2
      reading   1
2 cases: 2 failed
rerun 2 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

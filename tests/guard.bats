#   the decision:
# docs/decisions/when-purba-dies-by-sigkill-a-guard-process-ends-the-run.md
#
# Each test runs `run`, a copy of the folder tests/guard. A module writes its files beside
# `run`, since the walk of the tree charges a case with a file that it makes in `run`.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

setup() {
  # A purba that a signal kills leaves the temporary directory of its case.
  export TMPDIR="${BATS_TEST_TMPDIR:?set by bats}"
  cp -R "${BATS_TEST_DIRNAME}/guard" "${BATS_TEST_TMPDIR}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return
}

# Runs `purba <typed>` in a process group of its own. Once the file `../marker` exists, it
# sends purba alone SIGKILL. It then reads purba's output to its end, which a shell that
# reads `$(purba)` waits for, and waits until no process of the group is left, since the
# undo ends after that output. When one lives 20 seconds, it kills the
# group and exits 1. The file `../took` holds the whole seconds since the SIGKILL.
#
# With `struck`, the whole group gets SIGUSR1 in its place, which ends purba too. With
# `ctrl-z`, a Ctrl-Z stops the group first.
# With `script`, it does too, but a script runs purba, so the kernel does not wake the group
# as purba dies. After an `fg`, a second Ctrl-Z finds the undo that makes the file
# `../undoing`. The group then stands still for 11 seconds, more than the guard waits
# before its SIGKILL, and `../took` counts from the `fg` after them.
killed() {
  local purba
  purba=$(command -v purba)
  "${purba%/*}/python" - "${purba}" "$@" <<'PY'
import os, signal, subprocess, sys, time

purba, typed, how = (*sys.argv[1:], "")[:3]


def until(ready, words):
    deadline = time.monotonic() + 20
    while not ready():
        if time.monotonic() > deadline:
            os.killpg(child.pid, signal.SIGKILL)
            sys.exit(words)
        time.sleep(0.02)


def group():
    found = subprocess.run(["pgrep", "-g", str(child.pid)], capture_output=True, text=True)
    return found.stdout.split()


def stopped():
    states = subprocess.run(
        ["ps", "-o", "stat=", "-p", ",".join(group())], capture_output=True, text=True
    )
    return all(state[0] in "TZ" for state in states.stdout.split())


def stop():
    os.killpg(child.pid, signal.SIGTSTP)
    until(stopped, "the Ctrl-Z did not stop the run")


command = [purba, typed]
if how == "script":
    # The script lives until the undo. purba's output ends before it, since a test holds no
    # stream of purba. bash 3.2 says on stderr at its `wait` that SIGKILL ended purba.
    script = '"$0" "$1" & echo $! >../purba; wait 2>/dev/null; '
    script += 'until [ "$(cat ../row)" = clean ]; do sleep 0.1; done'
    command = ["sh", "-c", script, *command]
child = subprocess.Popen(
    command,
    stdout=subprocess.PIPE,
    stderr=subprocess.PIPE,
    process_group=0,
)
until(lambda: os.path.exists("../marker"), "the test never wrote the marker")
pid = int(open("../purba").read()) if how == "script" else child.pid
if how in ("ctrl-z", "script"):
    stop()
if how == "struck":
    os.killpg(child.pid, signal.SIGUSR1)
else:
    os.kill(pid, signal.SIGKILL)
if how == "script":
    os.killpg(child.pid, signal.SIGCONT)
    until(lambda: os.path.exists("../undoing"), "the undo never started")
    stop()
    time.sleep(11)
    open("../resumed", "w").close()
    os.killpg(child.pid, signal.SIGCONT)
start = time.monotonic()
try:
    out, err = child.communicate(timeout=20)
except subprocess.TimeoutExpired:
    os.killpg(child.pid, signal.SIGKILL)
    sys.exit("a process of the run holds purba's output 20 seconds after purba died")
until(lambda: not group(), "a process of the run lives 20 seconds after purba died")
with open("../took", "w") as took:
    took.write(str(int(time.monotonic() - start)))
sys.stdout.write(out.decode())
sys.stderr.write(err.decode())
PY
}

# Whether the run ended well before the guard's SIGKILL, printed nothing, and undid the
# stock.
undone() {
  (($(<../took) < 5)) || return 1
  [[ -z "${output}${stderr}" ]] || return 1
  diff -u - ../row < <(printf 'clean')
}

# Whether each process of the stock of shared_stock/test_signals.py ends within 5 seconds. It
# leads a group of its own, which `killed` does not watch.
stock_ended() {
  local pid tries
  [[ -s ../pids ]] || return 1
  for pid in $(<../pids); do
    for ((tries = 0; tries < 250; tries++)); do
      kill -0 "${pid}" 2>/dev/null || continue 2
      sleep 0.02
    done
    return 1
  done
}

@test "a SIGKILL of purba ends the test that runs, after its undo and its atexit function" {
  run -0 --separate-stderr killed test_runs.py::test_call

  undone
  [[ -e ../atexit ]]
}

@test "a SIGKILL of purba ends the test that runs under a debugger, after its undo" {
  mkdir ../follows
  printf '%s\n' 'import os' 'fork = os.fork' 'os.fork = lambda: fork()' \
    >../follows/sitecustomize.py

  PYTHONPATH="${BATS_TEST_TMPDIR:?set by bats}/follows" run -0 --separate-stderr \
    killed test_runs.py::test_call

  undone
}

@test "a SIGKILL of purba ends the reading of an expectation alone, and undoes the stock" {
  run -0 --separate-stderr killed test_runs.py::test_alone

  undone
}

@test "a SIGKILL of purba ends a replay, and undoes the stock" {
  run -0 --separate-stderr killed test_runs.py::test_replay

  undone
}

@test "a SIGKILL of purba stops a stock that the cases share, and ends its process" {
  cp "${BATS_TEST_DIRNAME}"/shared_stock/{stocks,test_signals}.py .

  HANGS='later test' run -0 --separate-stderr killed test_signals.py::test_later

  [[ -z "${output}${stderr}" ]] || false
  stock_ended || false
  # The test and the process of the stock end side by side, so either can log first.
  run -0 grep -v interrupted ../log.txt
  diff -u - <(printf '%s\n' "${output}") <<'LINES'
start
fingerprint
the later test
stop
stopped
LINES
}

@test "a SIGKILL of purba ends each case that runs side by side, after its cleanup" {
  cp "${BATS_TEST_DIRNAME}"/cases_at_once/{own,test_signals}.py .

  # The cleanup of two of them takes 2 seconds longer than the one of the first.
  HOW=slowly PURBA_CASES_AT_ONCE=3 run -0 --separate-stderr killed test_signals.py

  (($(<../took) < 8)) || false
  [[ -z "${output}${stderr}" ]] || false
  LC_ALL=C sort -o ../log.txt ../log.txt
  diff -u - ../log.txt < <(printf '%s\n' +one +three +two -one -three -two)
}

@test "a SIGKILL of purba in the start of a shared stock ends that call, and its process" {
  cp "${BATS_TEST_DIRNAME}"/shared_stock/{stocks,test_signals}.py .

  HANGS=start run -0 --separate-stderr killed test_signals.py::test_takes

  [[ -z "${output}${stderr}" ]] || false
  (($(<../took) < 5)) || false
  stock_ended || false
  diff -u - ../log.txt < <(printf '%s\n' start interrupted)
}

@test "a SIGKILL of purba ends the load of a module" {
  run -0 --separate-stderr killed test_load.py

  [[ -z "${output}${stderr}" ]] || false
  (($(<../took) < 5))
}

# A holder loads `first` for both modules. It waits while the test of the second module runs,
# or while a further holder loads `waits`.
@test "a SIGKILL of purba ends each holder, as one loads a library and as a test runs" {
  local log='with open("../loads", "a") as loads: loads.write(f"{__name__}\n")' where loads
  printf '%s\n' "${log}" >first.py
  printf '%s\n' 'import time' 'from pathlib import Path' "${log}" \
    'Path("../marker").touch()' 'time.sleep(20)' >waits.py
  printf '%s\n' 'import first' 'def test_one():' '    assert 1 == 1' >test_a.py
  printf '%s\n' 'import first' 'import waits' 'def test_two():' '    assert 1 == 1' >test_load.py
  printf '%s\n' 'import first' 'import time' 'from pathlib import Path' 'def test_two():' \
    '    Path("../marker").touch()' '    time.sleep(20)' '    assert 1 == 1' >test_waits.py

  for where in load waits; do
    rm -rf ../loads ../marker
    run -0 --separate-stderr killed "test_a.py | test_${where}.py"

    (($(<../took) < 5)) || false
    [[ "${output}" == 'test_a.py::test_one passed' && -z "${stderr}" ]] || false
    loads=$(<../loads)
    [[ "${loads}" == first || "${loads}" == $'first\nwaits' ]] || false
  done
}

@test "a test that blocks SIGTERM ends 10 seconds after a SIGKILL of purba, with no undo" {
  run -0 --separate-stderr killed test_runs.py::test_blocks

  (($(<../took) >= 9)) || false
  diff -u - ../row < <(printf 'dirty')
}

@test "a signal to each process that ends purba leaves its guard, which ends the run" {
  run -0 --separate-stderr killed test_runs.py::test_ignores struck

  undone
}

@test "a SIGKILL of purba ends a run that a Ctrl-Z stopped, and undoes the stock" {
  run -0 --separate-stderr killed test_runs.py::test_call ctrl-z

  undone
}

@test "a run below a script that a Ctrl-Z stopped for 11 seconds undoes the stock at fg" {
  run -0 --separate-stderr killed test_runs.py::test_slow script

  undone
}

@test "an interrupt line that purba writes with no stdin and no stderr does not wake its guard" {
  local purba program
  purba=$(command -v purba)
  # The guard's pipe takes the free 0 and 2. `ctypes` opens a file that would else take 0.
  program=$'import ctypes, os, sys, purba\nos.close(0)\nos.close(2)'
  program+=$'\nsys.argv = ["purba", "test_runs.py::test_hears"]\npurba._main()'

  run -129 --separate-stderr "${purba%/*}/python" -c "${program}"

  [[ "$(<../asked)" == '0 SIGTERM' ]]
}

@test "a run that ends by itself leaves no process, so its guard ended first" {
  local purba program
  purba=$(command -v purba)
  program=$'import os, sys, purba\nsys.argv = ["purba", "test_runs.py::test_ends"]\npurba._main()'
  program+=$'\ntry:\n    print("left:", os.waitpid(-1, os.WNOHANG))'
  program+=$'\nexcept ChildProcessError:\n    print("no child is left")'

  run -0 --separate-stderr "${purba%/*}/python" -c "${program}"

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_runs.py::test_ends passed
1 case: 1 passed
no child is left
LINES
}

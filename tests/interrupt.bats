#   the decision:  docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md
#   the decision:  docs/decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md
#   the decision:  docs/decisions/an-interrupt-puts-back-no-more-than-a-normal-end-does.md
#   the decision:  docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md
#   the decision:
# docs/decisions/a-process-that-a-test-forks-has-the-signal-handlers-it-has-without-purba.md
#
# A shell reads 130 both for a death by SIGINT and for an exit with the code
# 130. So Python's `subprocess` starts purba and sends the signal. Its
# `returncode` is minus the signal after a death by it.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line. So `run -N`
# checks each exit code. `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0
load held_output.sh

# Runs `purba <module>` in a process group of its own. Once the file `marker`
# exists, and half a second later, it sends the first signal to that group. It
# sends each further signal one second after the one before. The signals are
# SIGINT by default, or the names after <hold>, such as `INT TERM`. With
# `none`, it sends no signal. With `ignored` first, purba starts with the signal
# named after it ignored, or else SIGINT, and gets that signal once. With
# `masked` first, purba starts with SIGINT and the signals named after it
# masked, and gets those signals, or no signal. With
# `alone` first, each signal goes to purba alone, and not to its group. With
# `forwarded`, purba gets one SIGINT alone. 50 ms after purba prints its
# interrupt line, which it does once it forwarded that signal, each other
# process of its group gets one, as a signal to the group can reach them late.
# The file `sent` then exists. When no other process is there, it kills purba and
# exits 1.
#
# It reads stdout only <hold> seconds after the last signal. A pipe holds less
# than a line of 300 KB, so purba waits in its write until then. It prints
# purba's stdout and stderr, then a line on stderr that says how purba ended.
# It kills purba when purba lives 30 seconds after that. The file `took` holds
# the whole seconds from the first signal until purba ended and no process holds
# its stdout or stderr.
interrupt() {
  local purba
  purba=$(command -v purba)
  "${purba%/*}/python" - "${purba}" "$@" <<'PY'
import os, select, signal, subprocess, sys, time

purba, module, hold, *names = sys.argv[1:]
ignored = names[:1] == ["ignored"]
if ignored:
    names = names[1:]
forwarded = names == ["forwarded"]
alone = names[:1] == ["alone"]
if alone:
    names = names[1:]
masked = names[:1] == ["masked"]
if masked:
    names = names[1:] or ["none"]
if forwarded or not names:
    names = ["INT"]
held = {signal.SIGINT} | {getattr(signal, "SIG" + name) for name in names if name != "none"}
def start():
    # `bats --jobs` ignores both.
    for signum in (signal.SIGINT, signal.SIGALRM):
        signal.signal(signum, signal.SIG_DFL)
    if ignored:
        signal.signal(getattr(signal, "SIG" + names[0]), signal.SIG_IGN)
    if masked:
        signal.pthread_sigmask(signal.SIG_BLOCK, held)
child = subprocess.Popen(
    [purba, module],
    stdout=subprocess.PIPE,
    stderr=subprocess.PIPE,
    start_new_session=True,
    preexec_fn=start,
)
if names != ["none"]:
    deadline = time.monotonic() + 30
    while not os.path.exists("../marker"):
        if time.monotonic() > deadline:
            child.kill()
            sys.exit("the test never wrote the marker")
        time.sleep(0.01)
    time.sleep(0.5)
    first = time.monotonic()
    for wait, name in zip([0] + [1] * len(names), names):
        time.sleep(wait)
        send = os.kill if alone or forwarded else os.killpg
        send(child.pid, getattr(signal, "SIG" + name))
        if forwarded:
            select.select([child.stderr], [], [], 30)
            time.sleep(0.05)
            group = subprocess.run(["pgrep", "-g", str(child.pid)], capture_output=True, text=True)
            late = {int(pid) for pid in group.stdout.split()} - {child.pid}
            if not late:
                child.kill()
                sys.exit("no process of the run was there for the late SIGINT")
            for pid in late:
                os.kill(pid, signal.SIGINT)
            open("../sent", "w").close()
time.sleep(float(hold))
try:
    out, err = child.communicate(timeout=30)
except subprocess.TimeoutExpired:
    os.killpg(child.pid, signal.SIGKILL)
    out, err = child.communicate()
    sys.stderr.write("purba lived 30 seconds after the last signal\n")
if names != ["none"]:
    with open("../took", "w") as took:
        took.write(str(int(time.monotonic() - first)))
sys.stdout.write(out.decode())
sys.stderr.write(err.decode())
code = child.returncode
sys.stderr.write(
    f"purba ended by {signal.Signals(-code).name}\n" if code < 0 else f"purba exited {code}\n"
)
PY
}

# Runs `interrupt` on the module of the folder <folder>, side by side with the
# rest of the test. The module moves to `run` in that folder first, since purba charges a
# case with a file that it writes in the folder of the run. The files `out` and `err` of
# the folder hold what `interrupt` prints.
# fd 3 is the one that bats waits on.
beside() {
  local folder=$1
  shift
  mkdir "${folder}/run"
  mv "${folder}"/*.py "${folder}/run"
  cp pyproject.toml "${folder}/run"
  (cd "${folder}/run" && interrupt "$@" >../out 2>../err) 3>&- &
}

# The text of an exception of 300 KB, which a pipe cannot hold, and the line
# on stderr as a signal arrives. A test builds its module in the folder `run`, and runs
# it from there, the root, unless it calls `beside`. Its marker files sit beside `run`, for
# the reason at `beside`.
setup() {
  # A purba that a signal kills leaves the temporary directory of its case.
  export TMPDIR="${BATS_TEST_TMPDIR:?set by bats}"
  mkdir "${BATS_TEST_TMPDIR}/run"
  printf '[tool.purba]\n' >"${BATS_TEST_TMPDIR}/run/pyproject.toml"
  SECOND='; a second interrupt exits at once'
  SIGINT_LINE="purba: interrupt: SIGINT${SECOND}"
  local zeros="${BATS_TEST_TMPDIR:?set by bats}/zeros"
  head -c 300000 /dev/zero >"${zeros}"
  XS=$(tr '\0' x <"${zeros}")
}

# Whether a second interrupt ends a process that runs a fork hook of its module. `test_hook.py`
# holds the lines <line>. The hooks wait after the fork <nth>, which counts the forks of a
# process and of each one before it: 1 makes the test's process, 2 its reader or its replay.
# The first interrupt finds the hook, which catches it where purba's signal handler raises.
# The process that forked runs a hook too, so it does not yet know the pid. A process that
# outlived purba would hold stdout until its hook made the file `ended`.
#
#   ends_in_hook <nth> <line>...
ends_in_hook() {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run" || return
  printf '%s\n' 'import os, threading, time' 'from pathlib import Path' 'forks = []' \
    'def wait():' '    try:' '        time.sleep(6)' '    except KeyboardInterrupt:' \
    '        time.sleep(6)' \
    'def parent():' '    forks.append(1)' "    if len(forks) == $1:" '        wait()' \
    'def child():' '    forks.append(1)' "    if len(forks) == $1:" \
    '        Path("../marker").touch()' '        wait()' '        Path("../ended").touch()' \
    'os.register_at_fork(after_in_child=child, after_in_parent=parent)' "${@:2}" >test_hook.py

  run -0 --separate-stderr interrupt test_hook.py 0 alone TERM TERM

  [[ "${stderr}" == "purba: interrupt: SIGTERM${SECOND}"$'\npurba ended by SIGTERM' ]] || return 1
  [[ ! -e ../ended ]]
}

# Runs `interrupt` on <test> of tests/shared_stock/test_signals.py, whose stock Served says in
# `../pids` which processes it has. The run hangs at <place>, and with ` twice` after it the
# test goes on after a first signal. purba must have printed the line of the signal alone on
# stderr, and no process of the stock may live 5 seconds after purba. The stock must have
# started.
#
#   in_shared_stock <place> <test> <signal> [what `interrupt` takes]...
in_shared_stock() {
  cp -R "${BATS_TEST_DIRNAME}/shared_stock/." "${BATS_TEST_TMPDIR:?set by bats}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return
  local place=$1 tests=$2 name=$3 pid tries
  shift 3
  HANGS="${place}" run -0 --separate-stderr interrupt "${tests}" 0 "$@"
  [[ "${stderr}" == "purba: interrupt: SIG${name}${SECOND}"$'\n'"purba ended by SIG${name}" ]] ||
    return 1
  [[ -s ../pids ]] || return 1
  for pid in $(<../pids); do
    for ((tries = 0; tries < 250; tries++)); do
      kill -0 "${pid}" 2>/dev/null || continue 2
      sleep 0.02
    done
    return 1
  done
}

# Runs `interrupt` on the module <module> of tests/cases_at_once, with <count> cases at once.
# purba must have printed the line of the signal <signal> alone on stderr.
#
#   side_by_side <module> <count> <signal> [what `interrupt` takes]...
side_by_side() {
  local module=$1 count=$2 name=$3
  shift 3
  cp -R "${BATS_TEST_DIRNAME}/cases_at_once/." "${BATS_TEST_TMPDIR:?set by bats}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return
  PURBA_CASES_AT_ONCE="${count}" run -0 --separate-stderr interrupt "${module}" 0 "$@"
  [[ "${stderr}" == "purba: interrupt: SIG${name}${SECOND}"$'\n'"purba ended by SIG${name}" ]]
}

# Whether the cases of a run side by side logged the lines given, and no other. The lines stand
# in the order of their characters, since the cases log at once.
logged() {
  LC_ALL=C sort -o ../log.txt ../log.txt || return 1
  diff -u - ../log.txt < <(printf '%s\n' "$@")
}

# Whether `output` is that of a run of test_signals.py that an interrupt stopped while its first
# three cases ran.
three_interrupted() {
  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_signals.py::test_one interrupted
    wrote:
      what one wrote
test_signals.py::test_two interrupted
    wrote:
      what two wrote
test_signals.py::test_three interrupted
    wrote:
      what three wrote
4 cases: 3 interrupted, 1 unreached
rerun: purba test_signals.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

# Whether `output` is that of a run of cases_at_once/test_lines_wait.py that an interrupt stopped
# while its first and its fourth case ran.
kept_its_line() {
  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_lines_wait.py::test_hangs interrupted
test_lines_wait.py::test_fails failed
    assert got == 2
      expected  2
      reading   1
    wrote:
      what it wrote
test_lines_wait.py::test_passes passed
test_lines_wait.py::test_hangs_too interrupted
5 cases: 1 passed, 1 failed, 2 interrupted, 1 unreached
rerun: purba test_lines_wait.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

# Whether the log of the calls of test_signals.py holds the lines given, and no other.
served() {
  diff -u - ../log.txt < <(printf '%s\n' "$@")
}

@test "a Ctrl-C while purba writes a line starts no later test, and purba dies by SIGINT" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'from pathlib import Path' \
    'def test_one():' '    Path("../marker").touch()' '    raise Exception("x" * 300000)' \
    'def test_two():' '    Path("../two").touch()' >test_gap.py

  run -0 --separate-stderr interrupt test_gap.py 2

  diff -u - <(printf '%s\n' "${output}") <<LINES
test_gap.py::test_one raised: Exception: ${XS}
2 cases: 1 raised, 1 unreached
rerun: purba test_gap.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../two ]]
}

@test "a second interrupt while purba writes the text of a case prints it no second time" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'from pathlib import Path' \
    'def test_one():' '    Path("../marker").touch()' '    print("x" * 300000)' \
    '    raise ValueError("no")' >test_text.py

  run -0 --separate-stderr interrupt test_text.py 2 TERM TERM

  # The pipe takes the start of the text before the first signal, and purba writes no more.
  local lines text
  lines=$'test_text.py::test_one raised: ValueError: no\n    wrote:\n      '
  text=${output#"${lines}"}
  [[ "${output}" == "${lines}${text}" && "${text}" == x* ]] || false
  [[ "${XS}" == "${text}"* && "${#text}" -lt 300000 ]] || false
  [[ "${stderr}" == "purba: interrupt: SIGTERM${SECOND}"$'\npurba ended by SIGTERM' ]]
}

@test "a Ctrl-C while purba writes the last line prints the count, and purba dies by SIGINT" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'from pathlib import Path' \
    'def test_one():' '    Path("../marker").touch()' \
    '    raise Exception("x" * 300000)' >test_last.py

  run -0 --separate-stderr interrupt test_last.py 2

  diff -u - <(printf '%s\n' "${output}") <<LINES
test_last.py::test_one raised: Exception: ${XS}
1 case: 1 raised
rerun: purba test_last.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]]
}

@test "a Ctrl-C while purba calls __str__ keeps the exception's text, and purba dies by SIGINT" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' 'from pathlib import Path' \
    'class Slow(Exception):' '    def __str__(self):' \
    '        Path("../marker").touch()' '        time.sleep(2)' '        return "slow"' \
    'def test_one():' '    raise Slow()' \
    'def test_two():' '    Path("../two").touch()' >test_str.py

  run -0 --separate-stderr interrupt test_str.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_str.py::test_one raised: Slow: slow
2 cases: 1 raised, 1 unreached
rerun: purba test_str.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../two ]]
}

@test "a Ctrl-C while purba calls __str__ still undoes the stock of the case" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  cp "${BATS_TEST_DIRNAME}/stock/test_raise_text.py" test_text.py
  printf '%s\n' 'import time' 'class Slow(Sold):' '    def __str__(self):' \
    '        Path("../marker").touch()' '        time.sleep(2)' '        return super().__str__()' \
    'Sold = Slow' >>test_text.py

  run -0 --separate-stderr interrupt test_text.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_text.py::test_text raised: Slow: the rows are tea, milk
2 cases: 1 raised, 1 unreached
rerun: purba test_text.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ -e ../rows.txt && ! -s ../rows.txt ]]
}

@test "a Ctrl-C in a test's call makes the test interrupted, and its finally block runs" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' 'from pathlib import Path' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    try:' '        Path("../marker").touch()' '        time.sleep(3)' \
    '    finally:' '        Path("../finally").touch()' \
    'def test_three():' '    Path("../three").touch()' >test_call.py

  run -0 --separate-stderr interrupt test_call.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_call.py::test_one passed
test_call.py::test_two interrupted
3 cases: 1 passed, 1 interrupted, 1 unreached
rerun: purba test_call.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ -e ../finally ]] || false
  [[ ! -e ../three ]]
}

@test "an interrupted run prints an unused suppression above a test that it did not reach" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' 'from pathlib import Path' \
    'def test_one():' '    Path("../marker").touch()' '    time.sleep(3)' \
    '# purba: suppress[foreign-decorator] the test was once wrapped' \
    'def test_two():' '    value = 1' '    assert value == 1' >test_unreached.py

  run -0 --separate-stderr interrupt test_unreached.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_unreached.py::test_one interrupted
test_unreached.py project error: line 6 suppresses foreign-decorator, which test_two does not break
2 cases: 1 interrupted, 1 unreached; 1 project error
rerun: purba test_unreached.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]]
}

@test "an interrupt sent to purba alone makes the test interrupted, and its finally block runs" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' 'from pathlib import Path' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    try:' '        Path("../marker").touch()' '        time.sleep(3)' \
    '    finally:' '        Path("../finally").touch()' \
    'def test_three():' '    Path("../three").touch()' >test_call.py

  run -0 --separate-stderr interrupt test_call.py 0 alone

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_call.py::test_one passed
test_call.py::test_two interrupted
3 cases: 1 passed, 1 interrupted, 1 unreached
rerun: purba test_call.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ -e ../finally ]] || false
  [[ ! -e ../three ]]
}

@test "a Ctrl-C while purba looks a test up makes the test interrupted, and its call never starts" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import sys, time, types' 'from pathlib import Path' \
    'class Slow(types.ModuleType):' '    def __getattribute__(self, name):' \
    '        if name == "test_two":' \
    '            Path("../marker").touch()' '            time.sleep(2)' \
    '        return super().__getattribute__(name)' \
    'sys.modules[__name__].__class__ = Slow' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    Path("../two").touch()' \
    'def test_three():' '    Path("../three").touch()' >test_lookup.py

  run -0 --separate-stderr interrupt test_lookup.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_lookup.py::test_one passed
test_lookup.py::test_two interrupted
3 cases: 1 passed, 1 interrupted, 1 unreached
rerun: purba test_lookup.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../two ]] || false
  [[ ! -e ../three ]]
}

@test "a Ctrl-C in a fixture cuts it short, the test is interrupted, and its call never starts" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' 'from pathlib import Path' 'from purba import use' \
    'def slow() -> int:' '    try:' '        Path("../marker").touch()' '        time.sleep(3)' \
    '        Path("../slept").touch()' '    finally:' '        Path("../finally").touch()' \
    '    return 1' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two(n: int = use(slow)):' '    Path("../two").touch()' \
    'def test_three():' '    Path("../three").touch()' >test_fixture.py

  run -0 --separate-stderr interrupt test_fixture.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_fixture.py::test_one passed
test_fixture.py::test_two interrupted
3 cases: 1 passed, 1 interrupted, 1 unreached
rerun: purba test_fixture.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ -e ../finally ]] || false
  [[ ! -e ../slept ]] || false
  [[ ! -e ../two ]] || false
  [[ ! -e ../three ]]
}

@test "a Ctrl-C that a fixture catches makes the test interrupted, and its call never starts" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' 'from pathlib import Path' 'from purba import use' \
    'def slow() -> int:' '    try:' '        Path("../marker").touch()' '        time.sleep(3)' \
    '    except KeyboardInterrupt:' '        Path("../caught").touch()' '    return 1' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two(n: int = use(slow)):' '    Path("../two").touch()' \
    'def test_three():' '    Path("../three").touch()' >test_caught.py

  run -0 --separate-stderr interrupt test_caught.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_caught.py::test_one passed
test_caught.py::test_two interrupted
3 cases: 1 passed, 1 interrupted, 1 unreached
rerun: purba test_caught.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ -e ../caught ]] || false
  [[ ! -e ../two ]] || false
  [[ ! -e ../three ]]
}

@test "a Ctrl-C while a replay builds its inputs cuts the fixture short, and interrupts the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import threading, time' 'from pathlib import Path' 'from purba import use' \
    'def slow() -> int:' '    replay = Path("../ran").exists()' \
    '    Path("..", ["ran", "marker"][replay]).touch()' '    time.sleep(3 * replay)' \
    '    Path("..", ["built", "slept"][replay]).touch()' '    return 1' \
    'def test_one(n: int = use(slow)):' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    got = n' '    assert got == 1' '    assert got == 2' >test_replay_build.py

  run -0 --separate-stderr interrupt test_replay_build.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_replay_build.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_replay_build.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ -e ../built ]] || false
  [[ ! -e ../slept ]]
}

# The modules of tests/stock import its stocks, and log each call of a stock.
in_stock() {
  cp -R "${BATS_TEST_DIRNAME}/stock/." "${BATS_TEST_TMPDIR:?set by bats}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return
}

@test "a Ctrl-C in a test's call still undoes each stock in reverse order, and checks each" {
  in_stock

  run -0 --separate-stderr interrupt test_stopped_call.py 0

  local changed='[stock-left-changed] Leaky after restore at stocks.py:61'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_stopped_call.py::test_stopped interrupted
test_stopped_call.py::test_stopped project error: ${changed}
    expected  []
    reading   ['a']
1 case: 1 interrupted; 1 project error
rerun: purba test_stopped_call.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  diff -u - ../log.txt <<'LINES'
Server.sample
Users.__init__ url
Users.open
Users.fingerprint
Users.checkpoint
Leaky.open
Leaky.restore
Users.restore
Users.fingerprint
Server.discard url
LINES
}

@test "a Ctrl-C stops each case that runs side by side, and no test starts" {
  side_by_side test_signals.py 3 INT

  three_interrupted
  (($(<../took) < 5)) || false
  logged +one +three +two -one -three -two
}

@test "a SIGTERM to purba alone stops each case that runs side by side" {
  side_by_side test_signals.py 3 TERM alone TERM

  three_interrupted
  (($(<../took) < 5)) || false
  logged +one +three +two -one -three -two
}

@test "a case that interrupts itself stops the cases beside it, and the run" {
  HOW=itself side_by_side test_signals.py 3 TERM none

  three_interrupted
  logged +one +three +two -one -three -two
}

@test "a second Ctrl-C ends each case that runs side by side, and its cleanup" {
  HOW='goes on' side_by_side test_signals.py 3 INT INT INT

  three_interrupted
  (($(<../took) < 5)) || false
  logged +one +three +two
}

@test "a case that ended before an interrupt keeps its line, in its place" {
  side_by_side test_lines_wait.py 2 INT

  kept_its_line
}

@test "a case that ended before a second interrupt keeps its line, in its place" {
  HOW='goes on' side_by_side test_lines_wait.py 2 INT INT INT

  kept_its_line
}

@test "a first interrupt leaves the line of a file that a case made side by side" {
  side_by_side test_leaves_file.py 2 INT

  diff -u - <(printf '%s\n' "${output}") <<LINES
test_leaves_file.py::test_one interrupted
test_leaves_file.py::test_two interrupted
test_leaves_file.py project error: [file-changed-in-tree] made.txt was made while test_one, \
test_two ran: delete it, then run with --cases-at-once 1 to see which test made it
2 cases: 2 interrupted; 1 project error
rerun: purba test_leaves_file.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a second interrupt ends the run with no line of a file that a case made side by side" {
  HOW='goes on' side_by_side test_leaves_file.py 2 INT INT INT

  [[ -e made.txt ]] || false
  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_leaves_file.py::test_one interrupted
test_leaves_file.py::test_two interrupted
2 cases: 2 interrupted
rerun: purba test_leaves_file.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a SIGTERM to purba alone stops each process that reads an expectation alone" {
  side_by_side test_reads_alone.py 2 TERM alone TERM

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_reads_alone.py::test_one interrupted
test_reads_alone.py::test_two interrupted
2 cases: 2 interrupted
rerun: purba test_reads_alone.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  (($(<../took) < 5)) || false
  logged +one +two
}

@test "a Ctrl-C in a test undoes its stock, and then stops the stock that the cases share" {
  in_shared_stock test 'test_signals.py::test_hangs | test_signals.py::test_later' INT

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_signals.py::test_hangs interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba 'test_signals.py::test_hangs | test_signals.py::test_later' --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  served start fingerprint 'the test' interrupted restore stop stopped
}

@test "a SIGTERM to purba alone stops the stock that the cases share after the undo" {
  in_shared_stock test test_signals.py::test_hangs TERM alone TERM

  served start fingerprint 'the test' interrupted restore stop stopped
}

@test "after a Ctrl-C, purba takes no fingerprint of a shared stock, and prints no line of it" {
  in_shared_stock test test_signals.py::test_changes INT

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_signals.py::test_changes interrupted
1 case: 1 interrupted
rerun: purba test_signals.py::test_changes --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  served start fingerprint interrupted stop stopped
}

@test "a Ctrl-C in the start of a shared stock ends that call, and the test never starts" {
  in_shared_stock start test_signals.py::test_hangs INT

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_signals.py::test_hangs interrupted
1 case: 1 interrupted
rerun: purba test_signals.py::test_hangs --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  (($(<../took) < 5)) || false
  served start interrupted
}

@test "a Ctrl-C in the fingerprint of a shared stock ends that call, and purba stops the stock" {
  in_shared_stock fingerprint test_signals.py::test_hangs INT

  [[ "${output}" == 'test_signals.py::test_hangs interrupted'* ]] || false
  (($(<../took) < 5)) || false
  served start fingerprint interrupted stop stopped
}

@test "a second Ctrl-C in a test ends the process of a shared stock, and its stop never runs" {
  in_shared_stock 'test twice' test_signals.py::test_hangs INT INT INT

  (($(<../took) < 5)) || false
  served start fingerprint 'the test' interrupted
}

@test "a second Ctrl-C in the start, or the fingerprint, of a shared stock ends its process" {
  in_shared_stock 'start twice' test_signals.py::test_hangs INT INT INT

  (($(<../took) < 5)) || false
  served start interrupted || false

  rm ../log.txt ../marker ../pids
  in_shared_stock 'fingerprint twice' test_signals.py::test_hangs INT INT INT

  (($(<../took) < 5)) || false
  served start fingerprint interrupted
}

@test "a call of a shared stock that interrupts itself stops the run, and gives no line" {
  cp -R "${BATS_TEST_DIRNAME}/shared_stock/." "${BATS_TEST_TMPDIR:?set by bats}/run"
  cd "${BATS_TEST_TMPDIR}/run"

  run -0 --separate-stderr interrupt test_signals.py::test_interrupted_start 0 none

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_signals.py::test_interrupted_start interrupted
1 case: 1 interrupted
rerun: purba test_signals.py::test_interrupted_start --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "purba: interrupt: SIGINT${SECOND}"$'\n'"purba ended by SIGINT" ]] || false
  [[ ! -e ../log.txt ]] || false

  run -0 --separate-stderr interrupt test_signals.py::test_interrupted_fingerprint 0 none

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_signals.py::test_interrupted_fingerprint passed
1 case: 1 passed
rerun: purba test_signals.py::test_interrupted_fingerprint --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  served start stop stopped
}

# The run of test_changes_again alone sleeps, and purba looks there for what changed the stock.
@test "a Ctrl-C while purba runs a test again prints no line of the shared stock, and stops it" {
  in_shared_stock again 'test_signals.py::test_takes | test_signals.py::test_changes_again' INT

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_signals.py::test_takes passed
test_signals.py::test_changes_again passed
2 cases: 2 passed
rerun: purba 'test_signals.py::test_takes | test_signals.py::test_changes_again' --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  (($(<../took) < 5)) || false
  served start fingerprint fingerprint fingerprint fingerprint stop stopped start fingerprint \
    stop stopped
}

@test "a Ctrl-C lets the stop of a shared stock go on, and a second one ends its process" {
  in_shared_stock stop test_signals.py::test_later INT INT INT

  (($(<../took) < 5)) || false
  served start fingerprint 'the later test' fingerprint stop
}

@test "a Ctrl-C in a fixture undoes each stock built before it, and the call never starts" {
  in_stock

  run -0 --separate-stderr interrupt test_stopped_build.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_stopped_build.py::test_stopped interrupted
1 case: 1 interrupted
rerun: purba test_stopped_build.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  diff -u - ../log.txt <<'LINES'
Server.sample
Users.__init__ url
Users.open
Users.fingerprint
Users.checkpoint
Users.restore
Users.fingerprint
Server.discard url
LINES
  [[ ! -e ../called ]]
}

@test "a Ctrl-C in a restore stops it alone, and its fingerprint and each other undo still run" {
  in_stock

  run -0 --separate-stderr interrupt test_stopped_undo.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_stopped_undo.py::test_stopped interrupted
1 case: 1 interrupted
rerun: purba test_stopped_undo.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  diff -u - ../log.txt <<'LINES'
Server.sample
Slow.fingerprint
Server.fingerprint
Slow.fingerprint
Server.fingerprint
Slow.fingerprint
Slow.restore
Slow.fingerprint
Server.discard url
LINES
}

@test "a Ctrl-C in the undo after a fixture raised makes the test interrupted" {
  in_stock

  run -0 --separate-stderr interrupt test_stopped_undo_of_a_raise.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_stopped_undo_of_a_raise.py::test_stopped interrupted
1 case: 1 interrupted
rerun: purba test_stopped_undo_of_a_raise.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]]
}

@test "a Ctrl-C in a discard stops it alone, and each other undo still runs" {
  in_stock

  run -0 --separate-stderr interrupt test_stopped_discard.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_stopped_discard.py::test_stopped interrupted
1 case: 1 interrupted
rerun: purba test_stopped_discard.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  diff -u - ../log.txt <<'LINES'
Server.sample
Server.fingerprint
Server.fingerprint
SlowDrop.discard
Server.discard url
LINES
}

@test "after a Ctrl-C in the call, a KeyboardInterrupt that a restore raises itself is its raise" {
  in_stock

  run -0 --separate-stderr interrupt test_stopped_then_raised.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_stopped_then_raised.py::test_stopped interrupted
test_stopped_then_raised.py::test_stopped project error: Breaks.restore raised KeyboardInterrupt:
    raised in restore() at stocks.py:139
1 case: 1 interrupted; 1 project error
rerun: purba test_stopped_then_raised.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  diff -u - ../log.txt <<'LINES'
Server.sample
Breaks.open
Breaks.fingerprint
Breaks.restore
Breaks.fingerprint
Server.discard url
LINES
}

@test "a Ctrl-C in a replay still undoes each stock that the replay built" {
  in_stock

  run -0 --separate-stderr interrupt test_stopped_replay.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_stopped_replay.py::test_stopped interrupted
1 case: 1 interrupted
rerun: purba test_stopped_replay.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  diff -u - ../log.txt <<'LINES'
Server.sample
Users.__init__ url
Users.open
Users.fingerprint
Users.checkpoint
Server.fingerprint
Users.fingerprint
Server.fingerprint
Users.fingerprint
Server.fingerprint
Users.fingerprint
Server.fingerprint
Users.fingerprint
Users.restore
Users.fingerprint
Server.discard url
Server.sample
Users.__init__ url
Users.open
Users.fingerprint
Users.checkpoint
Users.restore
Users.fingerprint
Server.discard url
LINES
}

# Makes the module <name> of the lines <line>, beside the stocks of tests/timeout. The time
# limit there is 2 seconds, and the undo of `LateRows` takes 3.
#
#   in_timeout <name> <line>...
in_timeout() {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run" || return
  cp "${BATS_TEST_DIRNAME}/timeout/"{own.py,pyproject.toml} .
  printf '%s\n' 'import time' 'from pathlib import Path' 'from own import LateRows' \
    'from purba import use' "${@:2}" >"$1"
}

@test "a test that a Ctrl-C reached is interrupted, though its undo runs past the time limit" {
  in_timeout test_late.py 'def test_sleeps(rows: Path = use(LateRows)):' \
    '    rows.write_text("left")' '    Path("../marker").touch()' '    time.sleep(60)' \
    '    assert 1 == 1'

  run -0 --separate-stderr interrupt test_late.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_late.py::test_sleeps interrupted
1 case: 1 interrupted
rerun: purba test_late.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ -f ../rows && ! -s ../rows ]]
}

@test "after one Ctrl-C, a test in C code ends at its time limit, and is interrupted" {
  in_timeout test_c_code.py 'from own import runs_c_code' 'def test_runs_c_code():' \
    '    Path("../marker").touch()' '    assert runs_c_code() == 1'

  run -0 --separate-stderr interrupt test_c_code.py 0

  [[ "${lines[0]}" == 'test_c_code.py::test_runs_c_code interrupted' ]] || false
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]]
}

@test "a Ctrl-C after the ask of the time limit cuts the undo, and the test is timed out" {
  in_timeout test_grace.py 'class Rows(LateRows):' '    def restore(self, value, checkpoint, /):' \
    '        Path("../marker").touch()' '        super().restore(value, checkpoint)' \
    'def test_sleeps(rows: Path = use(Rows)):' '    rows.write_text("left")' \
    '    time.sleep(60)' '    assert 1 == 1' 'def test_two():' '    assert 1 == 1'

  run -0 --separate-stderr interrupt test_grace.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_grace.py::test_sleeps timed out: 2 s
    in test_sleeps() at test_grace.py:11
test_grace.py::test_sleeps project error: [stock-left-changed] Rows after restore at test_grace.py:6
    expected  ''
    reading   'left'
2 cases: 1 timed out, 1 unreached; 1 project error
rerun: purba test_grace.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]]
}

@test "a second Ctrl-C after the ask of the time limit leaves the test timed out" {
  in_timeout test_hangs.py 'def test_hangs():' '    print("slow")' '    while True:' \
    '        try:' '            time.sleep(60)' '        except BaseException:' \
    '            Path("../marker").touch()' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1'

  run -0 --separate-stderr interrupt test_hangs.py 0 INT INT

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_hangs.py::test_hangs timed out: 2 s
    in test_hangs() at test_hangs.py:9
    wrote:
      slow
2 cases: 1 timed out, 1 unreached
rerun: purba test_hangs.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]]
}

# Prints the start of a module whose `late()` waits for the file `sent` of
# `interrupt`, 30 seconds at most, and then makes the file `finally`.
late() {
  printf '%s\n' 'import time' 'from pathlib import Path' \
    'def late():' '    end = time.monotonic() + 30' \
    '    while not Path("../sent").exists() and time.monotonic() < end:' \
    '        time.sleep(0.01)' '    Path("../finally").touch()'
}

@test "a Ctrl-C that reaches a process of the run after purba forwarded it counts once" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  {
    late
    printf '%s\n' 'def test_one():' '    try:' '        Path("../marker").touch()' \
      '        time.sleep(3)' '    finally:' '        late()' \
      'def test_two():' '    Path("../two").touch()'
  } >test_running.py

  run -0 --separate-stderr interrupt test_running.py 0 forwarded

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_running.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_running.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ -e ../finally && ! -e ../two ]]
}

@test "a late Ctrl-C cuts off neither a load nor the reading of an expectation alone" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  mkdir load reader
  {
    late
    printf '%s\n' 'try:' '    Path("../marker").touch()' '    time.sleep(3)' \
      'finally:' '    late()' \
      'def test_one():' '    assert 1 == 1'
  } >load/test_late.py
  {
    late
    slow '        try:' '            Path("../marker").touch()' '            time.sleep(3)' \
      '        finally:' '            late()'
    printf '%s\n' 'def test_one():' '    CASE.append(os.getpid())' '    n, slow = 1, Slow()' \
      '    assert n == 1' '    assert slow == 2'
  } >reader/test_late.py

  beside load test_late.py 0 forwarded
  beside reader test_late.py 0 forwarded
  wait

  local rerun=$'rerun: purba test_late.py --random-seed 81\n'
  rerun+='--random-seed 81 repeats any random values of this run'
  diff -u - load/out <<<$'1 case: 1 unreached\n'"${rerun}"
  diff -u - load/err <<<"${SIGINT_LINE}"$'\npurba ended by SIGINT'
  diff -u - reader/out <<<$'test_late.py::test_one interrupted\n1 case: 1 interrupted\n'"${rerun}"
  diff -u - reader/err <<<"${SIGINT_LINE}"$'\npurba ended by SIGINT'
  [[ -e load/finally && -e reader/finally && -e reader/alone-2 ]]
}

@test "a Ctrl-C while a module loads leaves each test unreached, and purba dies by SIGINT" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' 'from pathlib import Path' \
    'Path("../marker").touch()' 'time.sleep(3)' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1' >test_load.py

  run -0 --separate-stderr interrupt test_load.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
2 cases: 2 unreached
rerun: purba test_load.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]]
}

# The process runs in a session of its own, so the Ctrl-C does not reach it.
@test "a Ctrl-C while a module loads still ends the process that the load left alive" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import subprocess' 'LEFT = subprocess.Popen(["sleep", "20"],' \
    '    stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,' \
    '    start_new_session=True)' >server.py
  printf '%s\n' 'import time' 'from pathlib import Path' 'from server import LEFT' \
    'Path("../pid").write_text(f"{LEFT.pid}\n")' 'Path("../marker").touch()' 'time.sleep(10)' \
    'def test_one():' '    assert 1 == 1' >test_load_serves.py

  run -0 --separate-stderr interrupt test_load_serves.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
1 case: 1 unreached
rerun: purba test_load_serves.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  left_ended
}

# What the run prints when an interrupt stops the load of `test_b.py`, in the library `waits`.
LATER_UNREACHED=$'test_a.py::test_one passed\nconnects\n2 cases: 1 passed, 1 unreached
rerun: purba . --random-seed 81\n--random-seed 81 repeats any random values of this run'

# Writes `test_a.py` and `test_b.py`, which both import `first` at their top. `test_b.py` then
# holds the lines <line>. `first`, and the library `waits`, which prints a line, makes the file
# `marker` and then runs the statement <waits>, add their names to the file `loads` as they
# load. The file `pid` holds the pid of the process that loaded `first` last.
#
#   in_holder <waits> <line>...
in_holder() {
  local waits=$1 log='open("../loads", "a") as loads: loads.write(f"{__name__}\n")'
  shift
  cd "${BATS_TEST_TMPDIR:?set by bats}/run" || return
  printf '%s\n' 'import os' "with ${log}" \
    'with open("../pid", "w") as pid: pid.write(str(os.getpid()))' >first.py
  printf '%s\n' 'import time' 'from pathlib import Path' "with ${log}" \
    'print("connects")' 'Path("../marker").touch()' "${waits}" >waits.py
  printf '%s\n' 'import first' 'def test_one():' '    assert 1 == 1' >test_a.py
  printf '%s\n' 'import first' "$@" >test_b.py
}

# The holder of `test_a.py` waits by then, and a further holder loads `waits`.
@test "a Ctrl-C while a holder loads a library leaves each later test unreached" {
  local to waits=$'import signal\nsignal.pthread_sigmask(signal.SIG_UNBLOCK, {signal.SIGINT})'
  # With `masked`, only the holder gets the signal, since its library unmasks it.
  for to in 'INT' 'alone INT' 'masked INT'; do
    rm -rf "${BATS_TEST_TMPDIR:?set by bats}"/{loads,marker}
    in_holder "${waits}"$'\ntime.sleep(20)' 'import waits' 'def test_two():' '    assert 1 == 1'

    # shellcheck disable=SC2086 # the words of `to` are arguments.
    run -0 --separate-stderr interrupt . 0 ${to}

    [[ "${output}" == "${LATER_UNREACHED}" ]] || false
    [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
    (($(<../took) < 5)) || false
    diff -u - ../loads <<<$'first\nwaits' || false
  done
}

@test "a second Ctrl-C ends a holder whose library goes on after the first" {
  local goes_on=$'while True:\n    try:\n        time.sleep(20)\n    except BaseException:'
  in_holder "${goes_on}"$'\n        pass' 'import waits' 'def test_two():' '    assert 1 == 1'

  run -0 --separate-stderr interrupt . 0 INT INT

  [[ "${output}" == "${LATER_UNREACHED}" ]] || false
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  (($(<../took) < 5)) || false
  diff -u - ../loads <<<$'first\nwaits'
}

@test "one Ctrl-C, or two, while a test runs end the holder of its module too" {
  local interrupts
  for interrupts in INT 'INT INT'; do
    rm -rf "${BATS_TEST_TMPDIR:?set by bats}"/{loads,marker}
    in_holder '' 'import time' 'from pathlib import Path' 'def test_two():' \
      '    Path("../marker").touch()' '    try:' '        time.sleep(20)' '    finally:' \
      "        time.sleep(${#interrupts} // 7 * 20)" '    assert 1 == 1'

    # shellcheck disable=SC2086 # the words of `interrupts` are arguments.
    run -0 --separate-stderr interrupt . 0 ${interrupts}

    [[ "${output}" == 'test_a.py::test_one passed'* ]] || false
    [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
    (($(<../took) < 5)) || false
    left_ended || false
    diff -u - ../loads <<<first || false
  done
}

# The parent of the zygote is the holder here, and purba where a module has no holder.
@test "a SIGINT that a test sends to the holder of its module stops the run" {
  in_holder '' 'import os, signal, time' 'PARENT = os.getppid()' 'def test_two():' \
    '    os.kill(PARENT, signal.SIGINT)' '    time.sleep(20)' '    assert 1 == 1' \
    'def test_three():' '    assert 1 == 1'

  run -0 --separate-stderr interrupt . 0 none

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_a.py::test_one passed
test_b.py::test_two interrupted
3 cases: 1 passed, 1 interrupted, 1 unreached
rerun: purba . --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  diff -u - ../loads <<<first
}

@test "a Ctrl-C in a load whose process then exits leaves each test unreached, and no error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os, time' 'from pathlib import Path' \
    'try:' '    Path("../marker").touch()' '    time.sleep(3)' 'finally:' '    os._exit(3)' \
    'def test_one():' '    assert 1 == 1' >test_load_exits.py

  run -0 --separate-stderr interrupt test_load_exits.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
1 case: 1 unreached
rerun: purba test_load_exits.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]]
}

@test "a KeyboardInterrupt with no signal makes the test raised, and the next test runs" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'def test_one():' '    raise KeyboardInterrupt' \
    'def test_two():' '    assert 1 == 1' >test_bare.py

  run -4 --separate-stderr purba test_bare.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_bare.py::test_one raised: KeyboardInterrupt:
test_bare.py::test_two passed
2 cases: 1 passed, 1 raised
rerun 1 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a test that ends its own process by an interrupt signal is raised, and the next test runs" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  for name in TERM INT HUP; do
    printf '%s\n' 'import os, signal' \
      'def test_one():' "    signal.signal(signal.SIG${name}, signal.SIG_DFL)" \
      "    os.kill(os.getpid(), signal.SIG${name})" '    assert 1 == 1' \
      'def test_two():' '    assert 1 == 1' >test_self.py

    run -4 --separate-stderr purba test_self.py

    diff -u - <(printf '%s\n' "${output}") <<LINES
test_self.py::test_one raised: its process died by SIG${name}
test_self.py::test_two passed
2 cases: 1 passed, 1 raised
rerun 1 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
    [[ -z "${stderr}" ]] || false
  done
}

@test "a module whose load its own interrupt signal ends is a project error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  for name in TERM INT HUP; do
    printf '%s\n' 'import os, signal' "signal.signal(signal.SIG${name}, signal.SIG_DFL)" \
      "os.kill(os.getpid(), signal.SIG${name})" \
      'def test_one():' '    assert 1 == 1' >test_load_self.py

    run -4 --separate-stderr purba test_load_self.py

    diff -u - <(printf '%s\n' "${output}") <<LINES
test_load_self.py project error: its process died by SIG${name}
test_load_self.py::test_one blocked: test_load_self.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
    [[ -z "${stderr}" ]] || false
  done
}

@test "an interrupted run leaves .purba/failed.q as it was, and names the typed command" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  mkdir .purba
  printf '%s\n' 'test_old.py::test_old' >.purba/failed.q
  printf '%s\n' 'import time' 'from pathlib import Path' \
    'def test_one():' '    assert 1 == 2' \
    'def test_two():' '    Path("../marker").touch()' '    time.sleep(3)' >test_kept.py

  run -0 --separate-stderr interrupt test_kept.py 0 alone

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_kept.py::test_one failed
    assert 1 == 2
      expected  2
      reading   1
test_kept.py::test_two interrupted
2 cases: 1 failed, 1 interrupted
rerun: purba test_kept.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  run -0 cat .purba/failed.q
  [[ "${output}" == 'test_old.py::test_old' ]]
}

@test "after a Ctrl-C in a rerun with no seed, purba takes the seed of each run" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  unset PURBA_RANDOM_SEED
  printf '%s\n' 'def test_one():' '    assert 1 == 2' >test_again.py
  run -1 purba --random-seed 81
  printf '%s\n' 'import time' 'from pathlib import Path' \
    'def test_one():' '    Path("../marker").touch()' '    time.sleep(3)' '    assert 1 == 2' \
    >slow
  cp slow test_again.py

  run -0 --separate-stderr interrupt @.purba/failed.q 0 alone

  local again='rerun: purba @.purba/failed.q --random-seed ' printed taken
  printed="${lines[${#lines[@]} - 2]}"
  [[ "${printed}" == "${again}"* ]] || false
  printf '%s\n' 'def test_one():' '    assert 1 == 2' >test_again.py
  cp -R .purba kept
  for taken in 81 "${printed#"${again}"}"; do
    rm -r .purba
    cp -R kept .purba
    run -1 purba @.purba/failed.q --random-seed "${taken}"
    [[ "${output}" == *'1 case: 1 failed'* ]] || false
  done

  # A file with no seed takes each one, so a Ctrl-C there writes none.
  rm .purba/failed.seed ../marker
  cp slow test_again.py
  run -0 --separate-stderr interrupt @.purba/failed.q 0 alone
  [[ "${lines[${#lines[@]} - 2]}" == "${again}"* ]] || false
  [[ ! -e .purba/failed.seed ]]
}

@test "a Ctrl-C in a run that is no rerun adds no seed to the failures of another run" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'def test_one():' '    assert 1 == 2' >test_first.py
  run -1 env PURBA_RANDOM_SEED=81 purba
  printf '%s\n' 'import time' 'from pathlib import Path' \
    'def test_one():' '    Path("../marker").touch()' '    time.sleep(3)' >test_slow.py

  export PURBA_RANDOM_SEED=97
  run -0 --separate-stderr interrupt test_slow.py 0 alone
  [[ "${lines[${#lines[@]} - 2]}" == 'rerun: purba test_slow.py --random-seed 97' ]] || false

  run -3 --separate-stderr purba @.purba/failed.q
  [[ "${stderr}" == *'with --random-seed 81, not 97: '* ]] || false
  run -1 env PURBA_RANDOM_SEED=81 purba @.purba/failed.q
}

@test "a Ctrl-C that ends a test by SIGINT makes it interrupted, and purba dies after the count" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, time' 'from pathlib import Path' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    signal.signal(signal.SIGINT, signal.SIG_DFL)' \
    '    Path("../marker").touch()' '    time.sleep(3)' \
    'def test_three():' '    assert 1 == 1' >test_dfl.py

  run -0 --separate-stderr interrupt test_dfl.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_dfl.py::test_one passed
test_dfl.py::test_two interrupted
3 cases: 1 passed, 1 interrupted, 1 unreached
rerun: purba test_dfl.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]]
}

@test "a Ctrl-C that ends a load by SIGINT prints the count, and purba dies by SIGINT" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, time' 'from pathlib import Path' \
    'signal.signal(signal.SIGINT, signal.SIG_DFL)' \
    'Path("../marker").touch()' 'time.sleep(3)' \
    'def test_one():' '    assert 1 == 1' >test_dfl_load.py

  run -0 --separate-stderr interrupt test_dfl_load.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
1 case: 1 unreached
rerun: purba test_dfl_load.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]]
}

@test "a Ctrl-C during a replay makes the test interrupted, and purba dies by SIGINT" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import threading, time' 'from pathlib import Path' \
    'def test_one():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    replay = Path("../ran").exists()' '    Path("..", ["ran", "marker"][replay]).touch()' \
    '    time.sleep(3 * replay)' '    assert 1 == 1' '    assert 2 == 2' >test_replay.py

  run -0 --separate-stderr interrupt test_replay.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_replay.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_replay.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]]
}

@test "a Ctrl-C as a replay leaves its with makes the test interrupted" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import contextlib, threading, time' 'from pathlib import Path' \
    '@contextlib.contextmanager' 'def slow(replay):' '    yield 1' \
    '    Path("..", ["ran", "marker"][replay]).touch()' '    time.sleep(3 * replay)' \
    'def test_one():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    with slow(Path("../ran").exists()) as got:' '        assert got == 1' \
    '        assert got > 0' >test_replay.py

  run -0 --separate-stderr interrupt test_replay.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_replay.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_replay.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]]
}

@test "a Ctrl-C as a replay joins a thread makes the test interrupted" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import threading, time' 'from pathlib import Path' \
    'def linger(replay):' '    Path("..", ["ran", "marker"][replay]).touch()' \
    '    time.sleep(10 * replay)' \
    'def test_one():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    threading.Thread(target=linger, args=(Path("../ran").exists(),)).start()' \
    '    got = 1' '    assert got == 1' '    assert got > 0' >test_joins.py

  run -0 --separate-stderr interrupt test_joins.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_joins.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_joins.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  (($(<../took) < 5))
}

@test "a Ctrl-C in a later replay keeps the warnings the case had before its replays" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import contextlib, threading, time' 'from pathlib import Path' '' 'seen = []' '' \
    'def check():' '    if not seen:' '        assert seen == []' '    return True' '' \
    '# purba: suppress[swallowed-raise] the act once swallowed a raise' 'def test_one():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    with contextlib.suppress(ValueError):' '        raise ValueError("v")' \
    '        seen.append(2)' '    runs = len(list(Path("..").glob("ran*")))' \
    '    Path(f"../ran{runs}").touch()' \
    '    Path("..", ["case", "first", "marker"][runs]).touch()' \
    '    time.sleep(3 * (runs == 2))' '    assert seen.append(1) is None' \
    '    assert check() is True' '    assert 2 == 2' >test_replay.py

  run -0 --separate-stderr interrupt test_replay.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_replay.py::test_one interrupted
    ⚠ suppressed [swallowed-raise] the with at line 14 swallowed a raise, and line 16 did not run
      reason: the act once swallowed a raise
1 case: 1 interrupted; 1 suppressed
rerun: purba test_replay.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]]
}

# The interrupt reaches purba alone, 0.3 seconds after the zygote died.
@test "an interrupt after the module's process died still stops the test that runs on" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os, signal, time' 'from pathlib import Path' 'PURBA = os.getppid()' \
    'def test_one():' '    os.kill(os.getppid(), signal.SIGKILL)' '    time.sleep(0.3)' \
    '    os.kill(PURBA, signal.SIGTERM)' '    time.sleep(1)' '    Path("../ended").touch()' \
    '    assert 1 == 1' >test_dies.py

  run -143 --separate-stderr purba test_dies.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_dies.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_dies.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ ! -e ../ended ]] || false
}

# The replay alone writes the marker, kills its zygote and then itself, and so
# sends no verdict. The mask keeps the SIGINT from the replay, which must end
# by its own SIGKILL. A replay that ends alone gives a verdict, so the second
# run, with no interrupt, shows that the replay ends its zygote.
@test "an interrupt during a replay whose module's process ends makes the test interrupted" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os, signal, threading, time' 'from pathlib import Path' \
    'def test_one():' '    signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGINT})' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    replay = Path("../ran").exists()' '    Path("..", ["ran", "marker"][replay]).touch()' \
    '    time.sleep(3 * replay)' '    os.kill(os.getppid(), [0, signal.SIGKILL][replay])' \
    '    os.kill(os.getpid(), [0, signal.SIGKILL][replay])' \
    '    assert 1 == 1' '    assert 2 == 2' \
    'def test_two():' '    Path("../two").touch()' '    assert 2 == 2' >test_ends.py

  run -0 --separate-stderr interrupt test_ends.py 0 alone

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_ends.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_ends.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../two ]] || false

  rm ../ran ../marker
  run -0 --separate-stderr interrupt test_ends.py 0 none

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_ends.py::test_one project error: the module's process died by SIGKILL
test_ends.py::test_two blocked: the module's process died by SIGKILL
2 cases: 2 blocked; 1 project error
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == 'purba exited 4' ]]
}

@test "a zygote that a signal ends after its tests ends the run as the zygote's own exit does" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  for end in 'os.kill(os.getpid(), signal.SIGTERM)' 'os._exit(3)'; do
    printf '%s\n' 'import atexit, os, signal' 'ZYGOTE = os.getpid()' \
      'def bye():' '    if os.getpid() == ZYGOTE:' \
      '        signal.signal(signal.SIGTERM, signal.SIG_DFL)' "        ${end}" \
      'atexit.register(bye)' 'def test_one():' '    assert 1 == 1' >test_zygote_end.py

    run -0 --separate-stderr purba test_zygote_end.py

    diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_zygote_end.py::test_one passed
1 case: 1 passed
LINES
    [[ -z "${stderr}" ]] || false
  done
}

@test "a signal handler that a test installs lives only for its call" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, time' 'from pathlib import Path' \
    'def test_one():' '    signal.signal(signal.SIGINT, lambda signum, frame: None)' \
    '    assert 1 == 1' \
    'def test_two():' '    Path("../marker").touch()' '    time.sleep(3)' \
    'def test_three():' '    Path("../three").touch()' >test_handler.py

  run -0 --separate-stderr interrupt test_handler.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_handler.py::test_one passed
test_handler.py::test_two interrupted
3 cases: 1 passed, 1 interrupted, 1 unreached
rerun: purba test_handler.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../three ]]
}

@test "a signal handler that a module installs lives only for its load" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, time' 'from pathlib import Path' \
    'signal.signal(signal.SIGINT, lambda signum, frame: None)' \
    'def test_one():' '    Path("../marker").touch()' '    time.sleep(3)' \
    'def test_two():' '    Path("../two").touch()' >test_module_handler.py

  run -0 --separate-stderr interrupt test_module_handler.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_module_handler.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_module_handler.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../two ]]
}

@test "a signal handler that a test installs below Python lives only for its call" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import faulthandler, signal, time' 'from pathlib import Path' \
    'def test_one():' '    faulthandler.register(signal.SIGINT)' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1' '    Path("../marker").touch()' '    time.sleep(3)' \
    'def test_three():' '    Path("../three").touch()' >test_below.py

  run -0 --separate-stderr interrupt test_below.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_below.py::test_one passed
test_below.py::test_two interrupted
3 cases: 1 passed, 1 interrupted, 1 unreached
rerun: purba test_below.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../three ]]
}

@test "an ignore that a test gives SIGINT below Python lives only for its call" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import ctypes, signal, time' 'from pathlib import Path' \
    'def test_one():' '    libc = ctypes.CDLL(None)' \
    '    libc.signal.argtypes = (ctypes.c_int, ctypes.c_void_p)' \
    '    libc.signal(signal.SIGINT, signal.SIG_IGN.value)' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1' '    Path("../marker").touch()' '    time.sleep(3)' \
    'def test_three():' '    Path("../three").touch()' >test_ignore_below.py

  run -0 --separate-stderr interrupt test_ignore_below.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_ignore_below.py::test_one passed
test_ignore_below.py::test_two interrupted
3 cases: 1 passed, 1 interrupted, 1 unreached
rerun: purba test_ignore_below.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../three ]]
}

@test "the flag that signal.siginterrupt gives SIGINT lives only for its call" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # The writer starts in a session of its own, so the Ctrl-C does not reach it.
  # It writes 5 seconds after it starts. A read that the signal does not end
  # lasts until then, and the writer writes `wrote` first.
  printf '%s\n' 'import os, signal, subprocess, sys' 'from pathlib import Path' \
    'WRITE = ("import os, sys, time; time.sleep(5); open(\"../wrote\", \"w\").close();"' \
    '    " os.write(int(sys.argv[1]), b\"x\")")' \
    'def test_one():' '    signal.siginterrupt(signal.SIGINT, False)' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1' '    read, write = os.pipe()' \
    '    subprocess.Popen([sys.executable, "-c", WRITE, str(write)], pass_fds=(write,),' \
    '        stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,' \
    '        stderr=subprocess.DEVNULL, start_new_session=True)' \
    '    Path("../marker").touch()' '    os.read(read, 1)' \
    'def test_three():' '    Path("../three").touch()' >test_siginterrupt.py

  run -0 --separate-stderr interrupt test_siginterrupt.py 0

  # purba ends the writer, and its line names the command of the writer.
  local shown
  shown=$(sed -E 's/\(pid .*\)/(…)/' <<<"${output}")
  diff -u - <(printf '%s\n' "${shown}") <<LINES
test_siginterrupt.py::test_one passed
test_siginterrupt.py::test_two interrupted
test_siginterrupt.py::test_two project error: [process-left-alive] \
the case left a process alive (…), which is ended
3 cases: 1 passed, 1 interrupted, 1 unreached; 1 project error
rerun: purba test_siginterrupt.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../wrote ]] || false
  [[ ! -e ../three ]]
}

@test "a mask that a test puts on SIGINT lives only for its call" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, time' 'from pathlib import Path' \
    'def test_one():' '    signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGINT})' \
    '    assert 1 == 1' \
    'def test_two():' '    Path("../marker").touch()' '    time.sleep(3)' \
    'def test_three():' '    Path("../three").touch()' >test_mask.py

  run -0 --separate-stderr interrupt test_mask.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_mask.py::test_one passed
test_mask.py::test_two interrupted
3 cases: 1 passed, 1 interrupted, 1 unreached
rerun: purba test_mask.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../three ]]
}

@test "a mask that a module puts on SIGINT lives only for its load" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, time' 'from pathlib import Path' \
    'signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGINT})' \
    'def test_one():' '    Path("../marker").touch()' '    time.sleep(3)' \
    'def test_two():' '    Path("../two").touch()' >test_module_mask.py

  run -0 --separate-stderr interrupt test_module_mask.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_module_mask.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_module_mask.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../two ]]
}

@test "a signal that the parent masks stays masked after a test unmasks it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal' \
    'def test_one():' '    signal.pthread_sigmask(signal.SIG_UNBLOCK, {signal.SIGINT})' \
    '    assert 1 == 1' \
    'def test_two():' \
    '    assert 2 in signal.pthread_sigmask(signal.SIG_BLOCK, set())' \
    >test_parent_mask.py

  run -0 --separate-stderr interrupt test_parent_mask.py 0 masked

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_parent_mask.py::test_one passed
test_parent_mask.py::test_two passed
2 cases: 2 passed
LINES
  [[ "${stderr}" == 'purba exited 0' ]]
}

@test "a Ctrl-C in a test that unmasks a signal the parent masks ends purba by SIGINT" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, time' 'from pathlib import Path' \
    'def test_one():' '    signal.pthread_sigmask(signal.SIG_UNBLOCK, {signal.SIGINT})' \
    '    Path("../marker").touch()' '    time.sleep(3)' \
    'def test_two():' '    Path("../two").touch()' >test_unmasked.py

  run -0 --separate-stderr interrupt test_unmasked.py 0 masked INT

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_unmasked.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_unmasked.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../two ]]
}

# The thread makes the zygote replay the second expectation. Only the replay
# writes the marker, unmasks SIGINT and sleeps, so only the replay keeps the
# Ctrl-C.
@test "a Ctrl-C that only a replay keeps ends purba by SIGINT" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, threading, time' 'from pathlib import Path' \
    'def test_one():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    replay = Path("../ran").exists()' '    Path("..", ["ran", "marker"][replay]).touch()' \
    '    signal.pthread_sigmask(signal.SIG_UNBLOCK, {signal.SIGINT})' \
    '    time.sleep(3 * replay)' '    assert 1 == 1' '    assert 2 == 2' \
    'def test_two():' '    Path("../two").touch()' '    assert 2 == 2' >test_replay.py

  run -0 --separate-stderr interrupt test_replay.py 0 masked INT

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_replay.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_replay.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../two ]]
}

# As the case before, but the module's load leaves a thread alive, so the
# replay loads the module itself.
@test "a Ctrl-C that only a replay that loads its module keeps ends purba by SIGINT" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, threading, time' 'from pathlib import Path' \
    'threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    'def test_one():' \
    '    replay = Path("../ran").exists()' '    Path("..", ["ran", "marker"][replay]).touch()' \
    '    signal.pthread_sigmask(signal.SIG_UNBLOCK, {signal.SIGINT})' \
    '    time.sleep(3 * replay)' '    assert 1 == 1' '    assert 2 == 2' \
    'def test_two():' '    Path("../two").touch()' '    assert 2 == 2' >test_reload.py

  run -0 --separate-stderr interrupt test_reload.py 0 masked INT

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_reload.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_reload.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../two ]]
}

@test "a test that unmasks a signal the parent masks and sets SIG_DFL is raised by it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  for name in TERM INT HUP; do
    rm -f ../marker
    printf '%s\n' 'import signal, time' 'from pathlib import Path' 'def test_one():' \
      "    signal.pthread_sigmask(signal.SIG_UNBLOCK, {signal.SIG${name}})" \
      "    signal.signal(signal.SIG${name}, signal.SIG_DFL)" \
      '    Path("../marker").touch()' '    time.sleep(3)' \
      'def test_two():' '    assert 1 == 1' >test_unmasked_dfl.py

    run -0 --separate-stderr interrupt test_unmasked_dfl.py 0 masked "${name}"

    diff -u - <(printf '%s\n' "${output}") <<LINES
test_unmasked_dfl.py::test_one raised: its process died by SIG${name}
test_unmasked_dfl.py::test_two passed
2 cases: 1 passed, 1 raised
rerun 1 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
    [[ "${stderr}" == 'purba exited 4' ]] || false
  done
}

@test "a module whose load unmasks a signal the parent masks and sets SIG_DFL is a project error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  for name in TERM INT HUP; do
    rm -f ../marker
    printf '%s\n' 'import signal, time' 'from pathlib import Path' \
      "signal.pthread_sigmask(signal.SIG_UNBLOCK, {signal.SIG${name}})" \
      "signal.signal(signal.SIG${name}, signal.SIG_DFL)" \
      'Path("../marker").touch()' 'time.sleep(3)' \
      'def test_one():' '    assert 1 == 1' >test_load_unmasked_dfl.py

    run -0 --separate-stderr interrupt test_load_unmasked_dfl.py 0 masked "${name}"

    diff -u - <(printf '%s\n' "${output}") <<LINES
test_load_unmasked_dfl.py project error: its process died by SIG${name}
test_load_unmasked_dfl.py::test_one blocked: test_load_unmasked_dfl.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
    [[ "${stderr}" == 'purba exited 4' ]] || false
  done
}

@test "a Ctrl-C that a test's mask holds stops the run, though the test has its own handler" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, time' 'from pathlib import Path' \
    'def test_one():' '    signal.signal(signal.SIGINT, lambda signum, frame: None)' \
    '    signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGINT})' \
    '    Path("../marker").touch()' '    time.sleep(2)' '    assert 1 == 1' \
    'def test_two():' '    Path("../two").touch()' >test_held_own.py

  run -0 --separate-stderr interrupt test_held_own.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_held_own.py::test_one passed
2 cases: 1 passed, 1 unreached
rerun: purba test_held_own.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../two ]]
}

@test "a test's signal handler lives only for its call, though the test patches signal.signal" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, time' 'from pathlib import Path' 'from unittest import mock' \
    '# purba: suppress[patched-name] the handler must outlive a patch of signal.signal' \
    '# purba: suppress[mock-without-spec] each mock only blocks the call it replaces' \
    'def test_one():' '    signal.signal(signal.SIGINT, lambda signum, frame: None)' \
    '    mock.patch("signal.signal").start()' '    mock.patch("_signal.signal").start()' \
    '    mock.patch("_signal.getsignal").start()' '    assert 1 == 1' \
    'def test_two():' '    Path("../marker").touch()' '    time.sleep(3)' \
    'def test_three():' '    Path("../three").touch()' >test_patched.py

  run -0 --separate-stderr interrupt test_patched.py 0

  local argument='and a stand-in enters a test as an argument'
  local spec='makes a mock with no spec, and a mock has the spec of what it stands for'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_patched.py::test_one passed
    ⚠ suppressed [patched-name] line 8 patches signal.signal, ${argument}; \
line 9 patches _signal.signal, ${argument}; line 10 patches _signal.getsignal, ${argument}
      reason: the handler must outlive a patch of signal.signal
    ⚠ suppressed [mock-without-spec] line 8 ${spec}; line 9 ${spec}; line 10 ${spec}
      reason: each mock only blocks the call it replaces
test_patched.py::test_two interrupted
3 cases: 1 passed, 1 interrupted, 1 unreached; 2 suppressed
rerun: purba test_patched.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../three ]]
}

@test "a test that a Ctrl-C lands in is interrupted, whether it then passes, fails or raises" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' 'from pathlib import Path' \
    'def test_one():' '    try:' '        Path("../marker").touch()' '        time.sleep(3)' \
    '    except KeyboardInterrupt:' '        caught = True' '    assert 1 == 1' >test_passes.py
  printf '%s\n' 'import time' 'from pathlib import Path' \
    'def test_one():' '    try:' '        Path("../marker").touch()' '        time.sleep(3)' \
    '    finally:' '        assert 1 == 2' >test_fails.py
  printf '%s\n' 'import os, time' 'from pathlib import Path' \
    'def exit_now(code):' '    os._exit(code)' \
    'def test_one():' '    try:' '        Path("../marker").touch()' '        time.sleep(3)' \
    '    finally:' '        exit_now(3)' >test_exits.py

  for module in test_passes test_fails test_exits; do
    rm -f ../marker
    run -0 --separate-stderr interrupt "${module}.py" 0
    diff -u - <(printf '%s\n' "${output}") <<LINES || false
${module}.py::test_one interrupted
1 case: 1 interrupted
rerun: purba ${module}.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
    [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  done
}

@test "a Ctrl-C that the parent ignores stays ignored, and the run ends normally" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' 'from pathlib import Path' \
    'def test_one():' '    Path("../marker").touch()' \
    '    time.sleep(1)' '    assert 1 == 1' >test_ignored.py

  run -0 --separate-stderr interrupt test_ignored.py 0 ignored

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_ignored.py::test_one passed
1 case: 1 passed
LINES
  [[ "${stderr}" == 'purba exited 0' ]]
}

@test "a signal handler that a test gives a signal the parent ignores lives only for its call" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, time' 'from pathlib import Path' \
    'def test_one():' '    signal.signal(signal.SIGINT, signal.default_int_handler)' \
    '    assert 1 == 1' \
    'def test_two():' '    Path("../marker").touch()' '    time.sleep(1)' '    assert 1 == 1' \
    'def test_three():' '    assert 1 == 1' >test_ignored_handler.py

  run -0 --separate-stderr interrupt test_ignored_handler.py 0 ignored

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_ignored_handler.py::test_one passed
test_ignored_handler.py::test_two passed
test_ignored_handler.py::test_three passed
3 cases: 3 passed
LINES
  [[ "${stderr}" == 'purba exited 0' ]]
}

@test "an ignore of the parent comes back after a test changes it below Python" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import ctypes, signal, time' 'from pathlib import Path' \
    'def test_one():' '    libc = ctypes.CDLL(None)' \
    '    libc.signal.argtypes = (ctypes.c_int, ctypes.c_void_p)' \
    '    libc.signal(signal.SIGINT, signal.SIG_DFL.value)' '    assert 1 == 1' \
    'def test_two():' '    Path("../marker").touch()' '    time.sleep(1)' '    assert 1 == 1' \
    'def test_three():' '    assert 1 == 1' >test_ignored_below.py

  run -0 --separate-stderr interrupt test_ignored_below.py 0 ignored

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_ignored_below.py::test_one passed
test_ignored_below.py::test_two passed
test_ignored_below.py::test_three passed
3 cases: 3 passed
LINES
  [[ "${stderr}" == 'purba exited 0' ]]
}

@test "a test that sets SIG_DFL for a SIGINT the parent ignores is raised by it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, time' 'from pathlib import Path' \
    'def test_one():' '    signal.signal(signal.SIGINT, signal.SIG_DFL)' \
    '    Path("../marker").touch()' '    time.sleep(3)' \
    'def test_two():' '    assert 1 == 1' >test_ignored_dfl.py

  run -0 --separate-stderr interrupt test_ignored_dfl.py 0 ignored

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_ignored_dfl.py::test_one raised: its process died by SIGINT
test_ignored_dfl.py::test_two passed
2 cases: 1 passed, 1 raised
rerun 1 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == 'purba exited 4' ]]
}

@test "a module whose load sets SIG_DFL for a SIGINT the parent ignores is a project error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, time' 'from pathlib import Path' \
    'signal.signal(signal.SIGINT, signal.SIG_DFL)' \
    'Path("../marker").touch()' 'time.sleep(3)' \
    'def test_one():' '    assert 1 == 1' >test_load_ignored_dfl.py

  run -0 --separate-stderr interrupt test_load_ignored_dfl.py 0 ignored

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_load_ignored_dfl.py project error: its process died by SIGINT
test_load_ignored_dfl.py::test_one blocked: test_load_ignored_dfl.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == 'purba exited 4' ]]
}

@test "a Ctrl-C that a test's mask holds stops the run when the call returns" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, time' 'from pathlib import Path' \
    'def test_one():' '    signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGINT})' \
    '    Path("../marker").touch()' '    time.sleep(2)' '    assert 1 == 1' \
    'def test_two():' '    Path("../two").touch()' >test_held.py

  run -0 --separate-stderr interrupt test_held.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_held.py::test_one passed
2 cases: 1 passed, 1 unreached
rerun: purba test_held.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../two ]]
}

@test "SIGTERM and SIGHUP make the test they land in interrupted, and purba dies by that signal" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' 'from pathlib import Path' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    try:' '        Path("../marker").touch()' '        time.sleep(3)' \
    '    finally:' '        Path("../finally").touch()' \
    'def test_three():' '    Path("../three").touch()' >test_term.py

  for name in TERM HUP; do
    rm -f ../marker ../finally
    run -0 --separate-stderr interrupt test_term.py 0 "${name}"
    diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_term.py::test_one passed
test_term.py::test_two interrupted
3 cases: 1 passed, 1 interrupted, 1 unreached
rerun: purba test_term.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
    local ended="purba ended by SIG${name}"
    [[ "${stderr}" == "purba: interrupt: SIG${name}${SECOND}"$'\n'"${ended}" ]] || false
    [[ -e ../finally ]] || false
    [[ ! -e ../three ]] || false
  done
}

# A shell sends its jobs a SIGHUP when its terminal closes, and then the kernel
# sends one.
@test "two SIGHUPs of one closed terminal let the finally block of the test finish" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' 'from pathlib import Path' \
    'def test_one():' '    try:' '        Path("../marker").touch()' '        time.sleep(3)' \
    '    finally:' '        time.sleep(2)' '        Path("../finally").touch()' \
    'def test_two():' '    Path("../two").touch()' >test_closed.py

  run -0 --separate-stderr interrupt test_closed.py 0 HUP HUP

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_closed.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_closed.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "purba: interrupt: SIGHUP${SECOND}"$'\npurba ended by SIGHUP' ]] || false
  [[ -e ../finally ]] || false
  [[ ! -e ../two ]]
}

# A process that a kill ends can live on for a moment as it exits, so the check
# waits up to two seconds.
@test "10 seconds after a first SIGHUP, each process of the run that still runs ends" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  mkdir load call cleanup reading zygote both
  printf '%s\n' 'import os' 'from pathlib import Path' \
    'Path("../group").write_text(str(os.getpgrp()))' \
    'Path("../marker").touch()' 'sum(range(10**10))' \
    'def test_one():' '    assert 1 == 1' >load/test_end.py
  printf '%s\n' 'import os' 'from pathlib import Path' \
    'def test_one():' '    print("connecting")' \
    '    Path("../group").write_text(str(os.getpgrp()))' \
    '    Path("../marker").touch()' '    sum(range(10**10))' >call/test_end.py
  printf '%s\n' 'import os, time' 'from pathlib import Path' \
    'def test_one():' '    Path("../group").write_text(str(os.getpgrp()))' \
    '    try:' '        Path("../marker").touch()' '        time.sleep(3)' \
    '    finally:' '        time.sleep(13)' \
    '        Path("../finally").touch()' >cleanup/test_end.py
  printf '%s\n' 'import os, time' 'from pathlib import Path' \
    'class Slow:' '    def __eq__(self, other):' '        try:' \
    '            Path("../marker").touch()' '            time.sleep(16)' \
    '        except KeyboardInterrupt:' '            time.sleep(16)' '        return True' \
    'def test_one():' '    Path("../group").write_text(str(os.getpgrp()))' \
    '    n, slow = 1, Slow()' '    assert n == 1' '    assert slow == 2' >reading/test_end.py
  # purba learns of this first SIGHUP from the zygote alone.
  printf '%s\n' 'import atexit, os, signal, time' 'from pathlib import Path' \
    'Path("../group").write_text(str(os.getpgrp()))' \
    'def slow():' '    Path("../marker").touch()' '    time.sleep(25)' \
    'atexit.register(slow)' \
    'def test_one():' '    atexit.unregister(slow)' \
    '    os.kill(os.getpid(), signal.SIGHUP)' >zygote/test_end.py
  # purba gets this SIGHUP itself, and 4 seconds later from the zygote.
  printf '%s\n' 'import atexit, os, time' 'from pathlib import Path' \
    'Path("../group").write_text(str(os.getpgrp()))' \
    'def slow():' '    time.sleep(25)' \
    'atexit.register(slow)' \
    'def test_one():' '    atexit.unregister(slow)' '    try:' \
    '        Path("../marker").touch()' '        time.sleep(3)' \
    '    finally:' '        time.sleep(4)' >both/test_end.py

  beside load test_end.py 0 HUP
  beside call test_end.py 0 HUP HUP HUP
  beside cleanup test_end.py 0 HUP
  beside reading test_end.py 0 HUP
  beside zygote test_end.py 0 HUP
  beside both test_end.py 0 HUP
  wait

  for name in load call cleanup reading zygote both; do
    cd "${BATS_TEST_TMPDIR}/run/${name}"
    diff -u - err <<LINES
purba: interrupt: SIGHUP${SECOND}
purba ended by SIGHUP
LINES
    local shown='test_end.py::test_one interrupted'
    case "${name}" in
      load) shown='1 case: 1 unreached' ;;
      call) shown+=$'\n    wrote:\n      connecting\n1 case: 1 interrupted' ;;
      *) shown+=$'\n1 case: 1 interrupted' ;;
    esac
    diff -u - out <<LINES
${shown}
rerun: purba test_end.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
    # The test of `zygote` sent its SIGHUP half a second before `took` starts.
    case "${name}" in
      zygote) [[ "$(<took)" =~ ^[89]$ ]] || false ;;
      *) [[ "$(<took)" =~ ^1[01]$ ]] || false ;;
    esac
    local group tries=0
    group=$(<group)
    while pgrep -g "${group}" >/dev/null && ((tries++ < 20)); do
      sleep 0.1
    done
    run -1 pgrep -g "${group}"
  done
  [[ ! -e "${BATS_TEST_TMPDIR}/run/cleanup/finally" ]]
}

@test "a program that calls purba's _main outlives the 10 seconds, and its next SIGHUP ends it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  local python name
  python=$(command -v purba)
  python=${python%/*}/python
  mkdir during after
  cp pyproject.toml during
  cp pyproject.toml after
  printf '%s\n' 'import os, signal, time' \
    'def test_one():' '    os.kill(int(os.environ["HOST"]), signal.SIGHUP)' \
    '    time.sleep(3)' >during/test_host.py
  printf '%s\n' 'def test_one():' '    assert 1 == 1' >after/test_host.py
  printf '%s\n' 'import os, signal, sys, time' 'import purba' \
    'signal.signal(signal.SIGALRM, lambda *_: print("its own alarm", flush=True))' \
    'os.environ["HOST"] = str(os.getpid())' 'sys.argv = ["purba", "test_host.py"]' >during/host.py
  cp during/host.py after
  # The first interrupt stays, so the second run ends at once.
  printf '%s\n' 'purba._main()' 'signal.alarm(1)' 'purba._main()' >>during/host.py
  printf '%s\n' 'signal.alarm(3)' 'purba._main()' 'time.sleep(4)' \
    'os.kill(os.getpid(), signal.SIGHUP)' >>after/host.py

  for name in during after; do
    printf '%s\n' 'time.sleep(11)' 'print("the program goes on", flush=True)' \
      'os.kill(os.getpid(), signal.SIGHUP)' 'time.sleep(1)' \
      'print("the next SIGHUP did not end it", flush=True)' >>"${name}/host.py"
    (cd "${name}" && { "${python}" host.py >out 2>err || echo "exit $?" >>out; }) 3>&- &
  done
  wait

  diff -u - during/out <<'LINES'
test_host.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_host.py --random-seed 81
--random-seed 81 repeats any random values of this run
its own alarm
the program goes on
exit 129
LINES
  diff -u - after/out <<'LINES'
test_host.py::test_one passed
1 case: 1 passed
its own alarm
the program goes on
exit 129
LINES
  [[ "$(<during/err)" == "purba: interrupt: SIGHUP${SECOND}" ]] || false
  [[ "$(<after/err)" == "purba: interrupt: SIGHUP${SECOND}" ]]
}

@test "two SIGHUPs in the second run of one program let the finally block of the test finish" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'def test_one():' '    assert 1 == 1' >test_first.py
  printf '%s\n' 'import os, signal, time' 'from pathlib import Path' \
    'HOST = int(os.environ["HOST"])' \
    'def test_one():' '    try:' '        os.kill(HOST, signal.SIGHUP)' '        time.sleep(3)' \
    '    finally:' '        os.kill(HOST, signal.SIGHUP)' '        time.sleep(1)' \
    '        Path("../finally").touch()' >test_second.py
  printf '%s\n' 'import os, sys' 'import purba' 'os.environ["HOST"] = str(os.getpid())' \
    'for module in ("test_first.py", "test_second.py"):' \
    '    sys.argv = ["purba", module]' '    purba._main()' >host.py
  local purba
  purba=$(command -v purba)

  run -129 --separate-stderr "${purba%/*}/python" host.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_first.py::test_one passed
1 case: 1 passed
test_second.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_second.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -e ../finally ]]
}

@test "each pair of interrupts but two SIGHUPs ends purba at once by the second" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  local pairs=(INT-INT INT-TERM INT-HUP TERM-INT TERM-TERM TERM-HUP HUP-INT HUP-TERM)
  for pair in "${pairs[@]}"; do
    mkdir "${pair}"
    printf '%s\n' 'import time' 'from pathlib import Path' \
      'def test_one():' '    try:' '        Path("../marker").touch()' '        time.sleep(3)' \
      '    finally:' '        time.sleep(5)' '        Path("../finally").touch()' \
      >"${pair}/test_pair.py"
    beside "${pair}" test_pair.py 0 "${pair%-*}" "${pair#*-}"
  done
  wait

  for pair in "${pairs[@]}"; do
    diff -u - "${pair}/err" <<LINES
purba: interrupt: SIG${pair%-*}${SECOND}
purba ended by SIG${pair#*-}
LINES
    diff -u - "${pair}/out" <<'LINES'
test_pair.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_pair.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
    [[ ! -e "${pair}/finally" ]] || false
  done
}

@test "a SIGTERM after a SIGHUP ends a purba whose text nobody reads within 3 seconds" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' 'from pathlib import Path' 'def test_one():' \
    '    print("x" * 300000)' '    Path("../marker").touch()' '    try:' '        time.sleep(3)' \
    '    finally:' '        time.sleep(20)' >test_unread.py

  run -0 --separate-stderr interrupt test_unread.py 3 HUP TERM

  [[ "${stderr}" == "purba: interrupt: SIGHUP${SECOND}"$'\npurba ended by SIGTERM' ]] || false
  # A purba that still lived would write the rest once somebody reads.
  ((${#output} < 300000))
}

@test "a second interrupt leaves the case's temporary directory, and checks no file of the tree" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  mkdir ../tmp
  printf 'old' >data.txt
  printf '%s\n' 'import tempfile' 'import time' 'from pathlib import Path' 'def test_one():' \
    '    (Path(tempfile.gettempdir()) / "row").touch()' '    Path("data.txt").write_text("new")' \
    '    Path("../marker").touch()' '    try:' '        time.sleep(3)' '    finally:' \
    '        time.sleep(20)' >test_cut.py

  TMPDIR="${BATS_TEST_TMPDIR}/tmp" run -0 --separate-stderr interrupt test_cut.py 0 INT INT

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_cut.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_cut.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  compgen -G '../tmp/*/row'
}

@test "a finally block that takes 13 seconds after a Ctrl-C or a SIGTERM finishes" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  for name in INT TERM; do
    mkdir "${name}"
    printf '%s\n' 'import time' 'from pathlib import Path' \
      'def test_one():' '    try:' '        Path("../marker").touch()' '        time.sleep(3)' \
      '    finally:' '        time.sleep(13)' '        Path("../finally").touch()' \
      >"${name}/test_slow.py"
    beside "${name}" test_slow.py 0 "${name}"
  done
  wait

  for name in INT TERM; do
    diff -u - "${name}/err" <<LINES
purba: interrupt: SIG${name}${SECOND}
purba ended by SIG${name}
LINES
    [[ -e "${name}/finally" ]] || false
  done
}

@test "a SIGHUP that the parent ignores, as nohup does, stays ignored" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' 'from pathlib import Path' \
    'def test_one():' '    Path("../marker").touch()' '    time.sleep(1)' \
    '    assert 1 == 1' >test_nohup.py

  run -0 --separate-stderr interrupt test_nohup.py 0 ignored HUP

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_nohup.py::test_one passed
1 case: 1 passed
LINES
  [[ "${stderr}" == 'purba exited 0' ]]
}

@test "a test that its own alarm ends is raised by SIGALRM, and the next test runs" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, time' \
    'def test_one():' '    signal.alarm(1)' '    time.sleep(5)' \
    'def test_two():' '    assert 1 == 1' >test_alarm.py

  run -0 --separate-stderr interrupt test_alarm.py 0 none

  [[ "${lines[0]}" == 'test_alarm.py::test_one raised: its process died by SIGALRM' ]] || false
  [[ "${lines[1]}" == 'test_alarm.py::test_two passed' ]]
}

@test "a second Ctrl-C ends purba at once by SIGINT, even while a finally block runs C code" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' 'from pathlib import Path' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    try:' '        Path("../marker").touch()' '        time.sleep(3)' \
    '    finally:' '        sum(range(10**10))' '        Path("../finally").touch()' \
    'def test_three():' '    assert 1 == 1' >test_second.py

  run -0 --separate-stderr interrupt test_second.py 0 INT INT

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_second.py::test_one passed
test_second.py::test_two interrupted
3 cases: 1 passed, 1 interrupted, 1 unreached
rerun: purba test_second.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../finally ]]
}

# A test's process that outlived purba would hold stdout until ten seconds after
# the first signal.
@test "a second Ctrl-C in a test that catches the first leaves no process of the run alive" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' 'from pathlib import Path' \
    'def test_one():' '    Path("../marker").touch()' '    try:' '        time.sleep(10)' \
    '    except KeyboardInterrupt:' '        time.sleep(10)' >test_stubborn.py

  run -0 --separate-stderr interrupt test_stubborn.py 0 INT INT

  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  (($(<../took) < 5))
}

@test "a second interrupt ends a test's process that runs a fork hook of the module" {
  ends_in_hook 1 'def test_one():' '    assert 1 == 1'
}

@test "a second interrupt ends a fork that reads an expectation alone in a fork hook" {
  ends_in_hook 2 'def test_one():' '    assert 1 == 1' '    assert 2 == 2'
}

@test "a second interrupt ends a replay in a fork hook" {
  # A thread alive at the first expectation makes a replay read each later one.
  ends_in_hook 2 'def test_one():' \
    '    threading.Thread(target=threading.Event().wait, daemon=True).start()' \
    '    assert 1 == 1' '    assert 2 == 2'
}

@test "a second interrupt ends a test's process in a fork hook under a debugger too" {
  mkdir "${BATS_TEST_TMPDIR:?set by bats}/follows"
  printf '%s\n' 'import os' 'fork = os.fork' 'os.fork = lambda: fork()' \
    >"${BATS_TEST_TMPDIR}/follows/sitecustomize.py"
  PYTHONPATH="${BATS_TEST_TMPDIR}/follows" ends_in_hook 1 'def test_one():' '    assert 1 == 1'
}

# Writes `test_leaves.py`, whose fixture leaves the process of <command> alive, and
# writes its pid to the file `pid`. <command> is a list in Python. The fixture returns
# once the file `set` exists. The process is in a session of its own, or in the group of
# purba when <session> is `False`. The other arguments are the lines of the test.
leaves() {
  local command=$1 session=$2
  shift 2
  printf '%s\n' 'import subprocess, time' 'from pathlib import Path' 'from purba import use' \
    'LEFT = []' 'def server():' \
    "    LEFT.append(subprocess.Popen(${command}, stdin=subprocess.DEVNULL," \
    '        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,' \
    "        start_new_session=${session}))" \
    '    Path("../pid").write_text(f"{LEFT[0].pid}\n")' \
    '    while not Path("../set").exists():' '        time.sleep(0.01)' '    return 8001' \
    'def test_one(port=use(server)):' "$@" \
    'def test_two():' '    Path("../two").touch()' '    assert 1 == 1' >test_leaves.py
}

# Whether the process whose pid the file `pid` holds ended. The one that adopts it
# can take its status a moment after the run.
left_ended() {
  local pid tries
  pid=$(<../pid)
  for ((tries = 0; tries < 100; tries++)); do
    kill -0 "${pid}" 2>/dev/null || return 0
    sleep 0.05
  done
  kill -KILL "${pid}"
  return 1
}

@test "a first interrupt in a case still ends the process that the case leaves alive" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  touch ../set
  leaves '["sleep", "20"]' True '    Path("../marker").touch()' '    time.sleep(10)'

  for name in INT TERM; do
    rm -f ../marker
    # A SIGTERM reaches purba alone when a supervisor stops it.
    local alone=()
    [[ "${name}" == INT ]] || alone=(alone)
    run -0 --separate-stderr interrupt test_leaves.py 0 ${alone[@]+"${alone[@]}"} "${name}"
    local shown
    shown=$(sed -E 's/pid [0-9]+/pid N/' <<<"${output}")
    diff -u - <(printf '%s\n' "${shown}") <<LINES || false
test_leaves.py::test_one interrupted
test_leaves.py::test_one project error: [process-left-alive] \
the case left a process alive (pid N: sleep 20), which is ended
2 cases: 1 interrupted, 1 unreached; 1 project error
rerun: purba test_leaves.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
    local ended="purba ended by SIG${name}"
    [[ "${stderr}" == "purba: interrupt: SIG${name}${SECOND}"$'\n'"${ended}" ]] || false
    left_ended || false
    [[ ! -e ../two ]] || false
  done
}

# The process ignores SIGINT. On SIGTERM, which purba sends it, it sends a Ctrl-C to its
# group, which is the group of purba. It lives at least 10 seconds when nothing ends it.
@test "a Ctrl-C that lands as purba ends a process stops the run, and the process still ends" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  local stubborn="trap '' INT; trap 'kill -INT 0' TERM; touch ../set"
  stubborn+="; for i in \$(seq 1000); do sleep 0.01; done"
  leaves "[\"sh\", \"-c\", \"${stubborn}\"]" False '    got = port + 1' '    assert got == 8002'

  run -0 --separate-stderr interrupt test_leaves.py 0 none

  local shown
  shown=$(sed -E 's/\(pid .*\)/(…)/' <<<"${output}")
  diff -u - <(printf '%s\n' "${shown}") <<LINES || false
test_leaves.py::test_one passed
test_leaves.py::test_one project error: [process-left-alive] \
the case left a process alive (…), which is ended
2 cases: 1 passed, 1 unreached; 1 project error
rerun: purba test_leaves.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  left_ended || false
  [[ ! -e ../two ]]
}

@test "a second Ctrl-C ends purba at once, and the process that the case leaves lives on" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  touch ../set
  leaves '["sleep", "20"]' True '    Path("../marker").touch()' '    try:' \
    '        time.sleep(10)' '    except KeyboardInterrupt:' '        time.sleep(10)'

  run -0 --separate-stderr interrupt test_leaves.py 0 INT INT

  # The `kill` fails when the process ended.
  kill -KILL "$(<../pid)"
  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_leaves.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_leaves.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  (($(<../took) < 5))
}

# Prints the start of a module whose class `Slow` leaves a file for each
# reading: `alone-2` in a fork that reads `slow == 2` alone, or `case-2` in the
# test's process. The arguments are the lines that `__eq__` then runs.
slow() {
  printf '%s\n' 'import os, time' 'from pathlib import Path' 'CASE = []' \
    'class Slow:' '    def __eq__(self, other):' \
    '        where = "case" if os.getpid() in CASE else "alone"' \
    '        Path(f"../{where}-{other}").touch()' "$@" '        return True'
}

@test "a first interrupt ends the reading of an expectation alone, and starts no other" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  mkdir group-INT alone-INT alone-TERM
  {
    slow '        Path("../marker").touch()' '        try:' '            time.sleep(10)' \
      '        finally:' '            Path("../finally").touch()'
    printf '%s\n' 'def test_one():' '    CASE.append(os.getpid())' '    n, slow = 1, Slow()' \
      '    assert n == 1' '    assert slow == 2' '    assert slow == 3' \
      'def test_two():' '    Path("../two").touch()'
  } >group-INT/test_alone.py
  cp group-INT/test_alone.py alone-INT
  cp group-INT/test_alone.py alone-TERM

  beside group-INT test_alone.py 0 INT
  beside alone-INT test_alone.py 0 alone INT
  beside alone-TERM test_alone.py 0 alone TERM
  wait

  for name in group-INT alone-INT alone-TERM; do
    cd "${BATS_TEST_TMPDIR}/run/${name}"
    diff -u - out <<'LINES'
test_alone.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_alone.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
    diff -u - err <<LINES
purba: interrupt: SIG${name#*-}${SECOND}
purba ended by SIG${name#*-}
LINES
    [[ -e alone-2 && -e finally && ! -e alone-3 && ! -e two ]] || false
    (($(<took) < 5)) || false
  done
}

@test "a first interrupt that the test catches starts no later reading of an expectation alone" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  mkdir reading body
  {
    slow '        try:' '            Path("../marker").touch()' '            time.sleep(3)' \
      '        except KeyboardInterrupt:' '            Path("../caught").touch()'
    printf '%s\n' 'def test_one():' '    CASE.append(os.getpid())' '    n, slow = 1, Slow()' \
      '    assert n == 1' '    assert slow == 2' '    assert slow == 3'
  } >reading/test_goes_on.py
  {
    slow
    printf '%s\n' 'def test_one():' '    CASE.append(os.getpid())' '    n, slow = 1, Slow()' \
      '    try:' '        Path("../marker").touch()' '        time.sleep(3)' \
      '    except KeyboardInterrupt:' '        Path("../caught").touch()' \
      '    assert n == 1' '    assert slow == 2' '    assert slow == 3'
  } >body/test_goes_on.py

  beside reading test_goes_on.py 0
  beside body test_goes_on.py 0
  wait

  for name in reading body; do
    diff -u - "${name}/out" <<'LINES'
test_goes_on.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_goes_on.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
    [[ -e "${name}/caught" && ! -e "${name}/alone-3" ]] || false
  done
  [[ -e reading/alone-2 && ! -e body/alone-2 && -e body/case-3 ]]
}

@test "a second Ctrl-C ends the reading of an expectation alone that catches the first" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  {
    slow '        try:' '            Path("../marker").touch()' '            time.sleep(10)' \
      '        except KeyboardInterrupt:' '            Path("../caught").touch()' \
      '            time.sleep(10)'
    printf '%s\n' 'def test_one():' '    CASE.append(os.getpid())' '    n, slow = 1, Slow()' \
      '    assert n == 1' '    assert slow == 2'
  } >test_caught.py

  run -0 --separate-stderr interrupt test_caught.py 0 INT INT

  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ -e ../alone-2 && -e ../caught ]] || false
  (($(<../took) < 5))
}

# The signal lands while a fork reads `slow == 2` alone, and that fork has the test's signal
# handler too. Python calls the handler of the test's process when that process goes on.
@test "each process with the test's own signal handler gets an interrupt sent to purba alone once" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal, time' 'from pathlib import Path' \
    'def log(name):' '    with Path("../log").open("a") as log:' '        log.write(name + "\n")' \
    'class Slow:' '    def __eq__(self, other):' '        Path("../marker").touch()' \
    '        time.sleep(1)' '        log(f"read {other}")' '        return True' \
    'def test_one():' \
    '    signal.signal(signal.SIGINT, lambda signum, frame: log("handled"))' \
    '    n, slow = 1, Slow()' '    assert n == 1' '    assert slow == 2' '    assert slow == 3' \
    'def test_two():' '    Path("../two").touch()' >test_own_alone.py

  run -0 --separate-stderr interrupt test_own_alone.py 0 alone INT

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_own_alone.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_own_alone.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../two ]] || false
  diff -u - ../log <<'LINES'
handled
read 2
handled
read 2
read 3
LINES
}

# The last expectation is true only after the one before it, so it fails where a fork reads it
# alone.
@test "a test that takes an interrupt itself does not pass with an expectation nobody read alone" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  mkdir handler mask
  local name holds
  for name in handler mask; do
    holds='signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGINT})'
    [[ "${name}" == mask ]] || holds='signal.signal(signal.SIGINT, lambda signum, frame: None)'
    printf '%s\n' 'import signal, time' 'from pathlib import Path' \
      'class Box:' '    opened = 0' '    def open(self):' '        self.opened += 1' \
      '        Path("../marker").touch()' '        time.sleep(1.5)' '        return 1' \
      'def test_one():' "    ${holds}" '    box = Box()' '    assert box.opened == 0' \
      '    assert box.open() == 1' '    assert box.opened == 1' >"${name}/test_own.py"
    beside "${name}" test_own.py 0 alone INT
  done
  wait

  for name in handler mask; do
    diff -u - "${name}/out" <<'LINES'
test_own.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_own.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
    [[ "$(<"${name}/err")" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  done
}

# Writes `test_last.py` in the new folder <folder>. Its `test_one` runs <line>, and `slow == 3`
# is its last expectation. The other arguments are the lines that `__eq__` runs.
last_reading() {
  local folder=$1 line=$2
  shift 2
  mkdir "${folder}"
  {
    slow "$@"
    printf '%s\n' 'import signal' 'def stop(signum, frame):' '    raise ValueError("stop")' \
      'def quiet(signum, frame):' '    pass' \
      'def test_one():' '    CASE.append(os.getpid())' "    ${line}" '    n, slow = 1, Slow()' \
      '    assert n == 1' '    assert slow == 2' '    assert slow == 3' \
      'def test_two():' '    Path("../two").touch()'
  } >"${folder}/test_last.py"
}

# The interrupt lands while a fork reads `slow == 3` alone. In `unmasks`, the parent masks it,
# and only that fork takes it. In `raises`, the signal handler of the test raises. In `dies`, the
# signal ends the fork.
@test "a test whose last expectation raises alone after an interrupt is interrupted" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  local name last='        if where == "alone" and other == 3:'
  local reads=('            Path("../marker").touch()' '            time.sleep(1.5)')
  last_reading unmasks pass "${last}" '            os.kill(os.getpid(), signal.SIGINT)' \
    '            signal.pthread_sigmask(signal.SIG_UNBLOCK, {signal.SIGINT})'
  last_reading raises 'signal.signal(signal.SIGINT, stop)' "${last}" "${reads[@]}"
  last_reading dies 'signal.signal(signal.SIGINT, quiet)' "${last}" \
    '            signal.signal(signal.SIGINT, signal.SIG_DFL)' "${reads[@]}"

  beside unmasks test_last.py 0 masked
  beside raises test_last.py 0 alone INT
  beside dies test_last.py 0 alone INT
  wait

  for name in unmasks raises dies; do
    diff -u - "${name}/out" <<'LINES'
test_last.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_last.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
    [[ "$(<"${name}/err")" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
    [[ -e "${name}/alone-3" && ! -e "${name}/two" ]] || false
  done
}

# The signal handler of the test does nothing. In `holds`, `fails` and `changes`, the interrupt
# lands while a fork reads the last expectation alone, and that fork reads to its end. In `after`,
# that fork raised before the interrupt, which lands while the test reads the same expectation.
@test "a test that takes an interrupt itself keeps its outcome after its last reading alone" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  local name quiet='signal.signal(signal.SIGINT, quiet)'
  local last='        if where == "alone" and other == 3:'
  local reads=('            Path("../marker").touch()' '            time.sleep(1.5)')
  last_reading holds "${quiet}" "${last}" "${reads[@]}"
  last_reading fails "${quiet}" "${last}" "${reads[@]}" '        if other == 3: return False'
  last_reading after "${quiet}" "${last}" '            raise ValueError("its own")' \
    '        if other == 3:' "${reads[@]}"
  mkdir changes
  cp "${BATS_TEST_DIRNAME:?set by bats}/stock_reading/stocks.py" changes
  printf '%s\n' 'import os, signal, time' 'from pathlib import Path' 'from purba import use' \
    'from stocks import Jobs, Queue' 'CASE = []' \
    'def pops(jobs):' '    if os.getpid() not in CASE:' '        Path("../marker").touch()' \
    '        time.sleep(1.5)' '    return jobs.pop()' \
    'def test_one(jobs: Queue = use(Jobs)):' '    CASE.append(os.getpid())' \
    '    signal.signal(signal.SIGINT, lambda signum, frame: None)' '    jobs.put("mail")' \
    '    assert len(jobs.items()) == 1' '    assert pops(jobs) == "mail"' \
    'def test_two():' '    Path("../two").touch()' >changes/test_last.py
  for name in holds fails after changes; do
    beside "${name}" test_last.py 0 alone INT
  done
  wait

  diff -u - holds/out <<'LINES'
test_last.py::test_one passed
2 cases: 1 passed, 1 unreached
rerun: purba test_last.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "$(<fails/out)" == *'::test_one failed'*$'\n2 cases: 1 failed, 1 unreached\n'* ]] || false
  [[ "$(<after/out)" == *'::test_one passed'*'[not-repeatable] assert slow == 3 holds'* ]] || false
  [[ "$(<changes/out)" == *'::test_one project error: [stock-changed-in-reading]'* ]] || false
  for name in holds fails after changes; do
    [[ "$(<"${name}/err")" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
    [[ ! -e "${name}/two" ]] || false
  done
}

@test "an interrupt that reaches the zygote alone stops the test that runs, and the run" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os, signal, time' 'from pathlib import Path' \
    'def test_one():' '    os.kill(os.getppid(), signal.SIGINT)' '    time.sleep(3)' \
    '    assert 1 == 1' 'def test_two():' '    Path("../two").touch()' >test_zygote.py

  run -0 --separate-stderr interrupt test_zygote.py 0 none

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_zygote.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_zygote.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../two ]]
}

@test "an interrupt that reaches a fork that reads alone, and no other process, stops the run" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  {
    slow '        if where == "alone":' '            os.kill(os.getpid(), 2)' \
      '            time.sleep(3)'
    printf '%s\n' 'def test_one():' '    CASE.append(os.getpid())' '    n, slow = 1, Slow()' \
      '    assert n == 1' '    assert slow == 2' '    assert slow == 3' \
      'def test_two():' '    Path("../two").touch()'
  } >test_reader.py

  run -0 --separate-stderr interrupt test_reader.py 0 none

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_reader.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_reader.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ -e ../alone-2 && ! -e ../alone-3 && ! -e ../two ]]
}

# Sends SIGTERM to the zygote of `test_gap.py` while no case runs. Once the pipe holds the
# start of the line of `test_one`, the process of that test ended, and purba waits in its
# write. The arguments are the lines of the module after that test. The file `code` holds the
# exit code of purba.
strike_the_idle_zygote() {
  printf '%s\n' 'import os' 'from pathlib import Path' \
    'Path("../zygote").write_text(f"{os.getpid()}\n")' \
    'def test_one():' '    raise ValueError("x" * 300000)' "$@" >test_gap.py
  # shellcheck disable=SC2016 # the inner shell expands each name
  run -0 --separate-stderr bash -c '{ purba test_gap.py; echo "$?" >../code; } | {
    IFS= read -r -n 1 start
    kill -TERM "$(<../zygote)"
    sleep 0.5
    printf %s "${start}"
    cat
  }'
}

@test "after an interrupt that reaches the zygote alone between two tests, no test starts" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  strike_the_idle_zygote 'def test_two():' '    Path("../two").touch()' '    assert 1 == 1'

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_gap.py::test_one raised: ValueError: ${XS}
2 cases: 1 raised, 1 unreached
rerun: purba test_gap.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "$(<../code)" == 143 ]] || false
  [[ ! -e ../two ]]
}

@test "an interrupt that reaches the zygote alone after the last test ends purba by that signal" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  strike_the_idle_zygote

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_gap.py::test_one raised: ValueError: ${XS}
1 case: 1 raised
rerun: purba test_gap.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "$(<../code)" == 143 ]]
}

@test "a module's own signal handler gets one copy of an interrupt right after the fork" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # This hook holds purba at its fork until the module sent the interrupt.
  mkdir ../late
  printf '%s\n' 'import os, time' 'def late():' '    while not os.path.exists("../sent"):' \
    '        time.sleep(0.01)' 'os.register_at_fork(after_in_parent=late)' >../late/sitecustomize.py
  printf '%s\n' 'import os, signal, time' 'from pathlib import Path' 'copies = []' \
    'signal.signal(signal.SIGTERM, lambda signum, frame: copies.append(signum))' \
    'os.kill(os.getppid(), signal.SIGTERM)' 'time.sleep(1)' 'Path("../sent").touch()' \
    'time.sleep(1)' \
    'Path("../copies").write_text(str(len(copies)))' 'def test_one():' '    assert 1 == 1' \
    >test_own.py

  PYTHONPATH="${BATS_TEST_TMPDIR}/late" run -143 --separate-stderr purba test_own.py

  [[ "$(<../copies)" == 1 ]]
}

@test "a second Ctrl-C ends purba at once by SIGINT, when the first lands in a test's C code" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'from pathlib import Path' \
    'def test_one():' '    Path("../marker").touch()' '    sum(range(10**10))' \
    'def test_two():' '    Path("../two").touch()' >test_c_first.py

  run -0 --separate-stderr interrupt test_c_first.py 0 INT INT

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_c_first.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_c_first.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../two ]]
}

@test "SIGINT then SIGTERM end purba at once by SIGTERM, when the first lands in a test's C code" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'from pathlib import Path' \
    'def test_one():' '    Path("../marker").touch()' '    sum(range(10**10))' \
    'def test_two():' '    Path("../two").touch()' >test_c_then_term.py

  run -0 --separate-stderr interrupt test_c_then_term.py 0 INT TERM

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_c_then_term.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_c_then_term.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGTERM' ]] || false
  [[ ! -e ../two ]]
}

@test "two signals that wait at once in a test's process count as one interrupt" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os, signal' \
    'def test_one():' '    both = {signal.SIGINT, signal.SIGTERM}' \
    '    signal.pthread_sigmask(signal.SIG_BLOCK, both)' \
    '    os.kill(os.getpid(), signal.SIGINT)' '    os.kill(os.getpid(), signal.SIGTERM)' \
    '    signal.pthread_sigmask(signal.SIG_UNBLOCK, both)' \
    'def test_two():' '    assert 1 == 1' >test_waiting.py

  run -0 --separate-stderr interrupt test_waiting.py 0 none

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_waiting.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_waiting.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr##*$'\n'}" =~ ^purba\ ended\ by\ SIG(INT|TERM)$ ]]
}

@test "a Ctrl-C ends the wait for a thread that a test left alive, and purba dies by SIGINT" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import threading, time' 'from pathlib import Path' \
    'def linger():' '    time.sleep(10)' '    Path("../thread").touch()' \
    'def test_one():' '    threading.Thread(target=linger).start()' \
    '    Path("../marker").touch()' '    assert 1 == 1' >test_thread.py

  run -0 --separate-stderr interrupt test_thread.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_thread.py::test_one passed
1 case: 1 passed
rerun: purba test_thread.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr%%$'\n'*}" == "${SIGINT_LINE}" ]] || false
  [[ "${stderr##*$'\n'}" == 'purba ended by SIGINT' ]] || false
  [[ ! -e ../thread ]]
}

@test "a Ctrl-C ends the wait for the busy worker of an executor, and purba dies by SIGINT" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' 'from concurrent.futures import ThreadPoolExecutor' \
    'from pathlib import Path' 'POOLS = []' \
    'def linger():' '    time.sleep(10)' '    Path("../thread").touch()' \
    'def test_one():' '    pool = ThreadPoolExecutor(1)' '    POOLS.append(pool)' \
    '    pool.submit(linger)' '    Path("../marker").touch()' '    assert 1 == 1' >test_worker.py

  run -0 --separate-stderr interrupt test_worker.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_worker.py::test_one passed
1 case: 1 passed
rerun: purba test_worker.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../thread ]]
}

@test "the error of a thread in the test that a Ctrl-C lands in prints after that test's line" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import threading, time' 'from pathlib import Path' \
    'go = threading.Event()' \
    'def late():' '    go.wait()' '    raise ValueError("late")' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    thread = threading.Thread(target=late, name="T")' '    thread.start()' \
    '    try:' '        Path("../marker").touch()' '        time.sleep(3)' \
    '    finally:' '        go.set()' '        thread.join()' \
    'def test_three():' '    Path("../three").touch()' >test_thread_error.py

  run -0 --separate-stderr interrupt test_thread_error.py 0

  screen_is <<'LINES'
test_thread_error.py::test_one passed
test_thread_error.py::test_two interrupted
test_thread_error.py::test_two project error: thread T raised ValueError: late
    wrote:
      Exception in thread T:
      ValueError: late
3 cases: 1 passed, 1 interrupted, 1 unreached; 1 project error
rerun: purba test_thread_error.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ ! -e ../three ]]
}

@test "a Ctrl-C in a test's atexit function lets the function finish, and purba dies by SIGINT" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import atexit, time' 'from pathlib import Path' \
    'def linger():' '    Path("../marker").touch()' '    time.sleep(2)' \
    '    Path("../finally").touch()' \
    'def test_one():' '    atexit.register(linger)' '    assert 1 == 1' >test_atexit.py

  run -0 --separate-stderr interrupt test_atexit.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_atexit.py::test_one passed
1 case: 1 passed
rerun: purba test_atexit.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ -e ../finally ]]
}

@test "a child that a test forks dies by SIGTERM, and prints no report of its own" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os, signal, time' \
    'def exit_now(code):' '    os._exit(code)' \
    'def child():' '    time.sleep(30)' '    exit_now(0)' \
    'def test_child_dies_by_sigterm():' '    pid = os.fork()' '    {0: child}.get(pid, int)()' \
    '    time.sleep(0.5)' \
    '    os.kill(pid, signal.SIGTERM)' '    _, status = os.waitpid(pid, 0)' \
    '    assert os.waitstatus_to_exitcode(status) == -15' \
    'def test_two():' '    assert 1 == 1' >test_fork_term.py

  run -0 --separate-stderr purba test_fork_term.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_fork_term.py::test_child_dies_by_sigterm passed
test_fork_term.py::test_two passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a child that multiprocessing forks dies by SIGTERM on terminate" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import multiprocessing, signal, time' \
    'def sleep():' '    time.sleep(30)' \
    'def test_terminate():' \
    '    child = multiprocessing.get_context("fork").Process(target=sleep)' \
    '    child.start()' '    time.sleep(0.5)' '    child.terminate()' '    child.join()' \
    '    assert child.exitcode == -15' >test_fork_terminate.py

  run -0 --separate-stderr purba test_fork_terminate.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_fork_terminate.py::test_terminate passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a child that a test forks has the signal handlers that Python has without purba" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os, signal, sys' \
    'def exit_now(code):' '    os._exit(code)' \
    'READ = ("import signal as s; "' \
    '        "print([s.getsignal(n) for n in (s.SIGINT, s.SIGTERM, s.SIGHUP, s.SIGUSR1)])")' \
    'def in_child(write):' '    os.dup2(write, 1)' '    exec(READ)' \
    '    sys.stdout.flush()' '    exit_now(0)' \
    'def test_handlers():' \
    '    read, write = os.pipe()' '    pid = os.fork()' '    {0: in_child}.get(pid, int)(write)' \
    '    os.close(write)' '    os.waitpid(pid, 0)' \
    '    with os.fdopen(read) as child:' '        got = child.read()' \
    '    assert got == ("[<built-in function default_int_handler>, "' \
    '                   "<Handlers.SIG_DFL: 0>, <Handlers.SIG_DFL: 0>, "' \
    '                   "<Handlers.SIG_DFL: 0>]\n")' >test_fork_handlers.py

  run -0 --separate-stderr purba test_fork_handlers.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_fork_handlers.py::test_handlers passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a signal handler that a test gives SIGTERM before it forks runs in the child" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os, signal, time' \
    'def exit_now(code):' '    os._exit(code)' \
    'def child():' '    time.sleep(30)' '    exit_now(0)' \
    'def test_own_handler():' \
    '    signal.signal(signal.SIGTERM, lambda signum, frame: exit_now(9))' \
    '    pid = os.fork()' '    {0: child}.get(pid, int)()' \
    '    time.sleep(0.5)' '    os.kill(pid, signal.SIGTERM)' '    _, status = os.waitpid(pid, 0)' \
    '    assert os.waitstatus_to_exitcode(status) == 9' >test_fork_own_handler.py

  run -0 --separate-stderr purba test_fork_own_handler.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_fork_own_handler.py::test_own_handler passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "an interrupt that reaches purba alone as it forks a test makes the test interrupted" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os' 'import signal' 'import time' 'from pathlib import Path' \
    'PURBA, ZYGOTE = os.getppid(), os.getpid()' \
    'def interrupt():' '    if os.getppid() == ZYGOTE:' \
    '        os.kill(PURBA, signal.SIGTERM)' '        time.sleep(0.3)' \
    'os.register_at_fork(after_in_child=interrupt)' \
    'def test_one():' '    time.sleep(1)' '    Path("../ended").touch()' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1' >test_fork.py

  run -143 --separate-stderr purba test_fork.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_fork.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_fork.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ ! -e ../ended ]] || false
}

@test "an interrupt that reaches the zygote alone as it forks a test makes the test interrupted" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # The hook is a C function that runs in the zygote, before the zygote keeps the pid of the test.
  printf '%s\n' 'import os' 'import signal' 'import time' 'from functools import partial' \
    'from pathlib import Path' \
    'os.register_at_fork(after_in_parent=partial(os.kill, os.getpid(), signal.SIGTERM))' \
    'def test_one():' '    time.sleep(1)' '    Path("../ended").touch()' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1' >test_fork.py

  run -143 --separate-stderr purba test_fork.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_fork.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_fork.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ ! -e ../ended ]]
}

@test "an interrupt that reaches a test alone as it forks a process that reads alone ends both" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os, signal, time' 'from pathlib import Path' 'CASE = []' \
    'class Slow:' '    def __eq__(self, other):' '        if os.getpid() not in CASE:' \
    '            time.sleep(1)' '            Path("../ended").touch()' '        return True' \
    'def strike():' '    if os.getpid() in CASE:' '        os.kill(os.getpid(), signal.SIGTERM)' \
    'os.register_at_fork(after_in_parent=strike)' \
    'def test_one():' '    CASE.append(os.getpid())' '    n, slow = 1, Slow()' \
    '    assert n == 1' '    assert slow == 2' >test_fork.py

  run -143 --separate-stderr purba test_fork.py

  # Python prints the exception that the hook raised, so only the first line is always the same.
  [[ "${lines[0]}" == 'test_fork.py::test_one interrupted' ]] || false
  [[ ! -e ../ended ]]
}

@test "an interrupt that reaches purba alone before the fork of a test makes the test interrupted" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # Each hook is a C function, so no line of Python runs between the interrupt and the fork.
  printf '%s\n' 'import os' 'import signal' 'import time' 'from functools import partial' \
    'from pathlib import Path' \
    'os.register_at_fork(before=partial(sum, range(20_000_000)))' \
    'os.register_at_fork(before=partial(os.kill, os.getppid(), signal.SIGTERM))' \
    'def test_one():' '    time.sleep(1)' '    Path("../ended").touch()' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1' >test_fork.py

  run -143 --separate-stderr purba test_fork.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_fork.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_fork.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ ! -e ../ended ]] || false
}

@test "an interrupt that reaches purba alone as it forks a replay stops the replay" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os' 'import signal' 'import time' 'from pathlib import Path' \
    'PURBA, ZYGOTE = os.getppid(), os.getpid()' \
    'def interrupt():' '    if os.getppid() == ZYGOTE and Path("../held").exists():' \
    '        os.kill(PURBA, signal.SIGTERM)' '        time.sleep(0.3)' \
    'os.register_at_fork(after_in_child=interrupt)' \
    'def test_one():' '    replayed = Path("../held").exists()' '    held = open("../held", "w")' \
    '    time.sleep(replayed)' '    Path(f"../ended {replayed}").touch()' \
    '    assert 1 == 1' '    assert held.name == "held"' >test_fork.py

  run -143 --separate-stderr purba test_fork.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_fork.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_fork.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -e '../ended False' ]] || false
  [[ ! -e '../ended True' ]] || false
}

@test "a test keeps its outcome when a Ctrl-C lands after its call and before its replays" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # The thread that is alive makes a replay read the second expectation.
  printf '%s\n' 'import threading' 'import time' 'from pathlib import Path' \
    'def late():' '    Path("../marker").touch()' '    time.sleep(10)' \
    'def test_one():' '    left = threading.Thread(target=late, name="left")' '    left.start()' \
    '    assert left.name == "left"' '    assert left.daemon is False' \
    'def test_two():' '    assert 1 == 1' >test_join.py

  run -0 --separate-stderr interrupt test_join.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_join.py::test_one passed
2 cases: 1 passed, 1 unreached
rerun: purba test_join.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
}

# Writes `test_own.py`, whose test takes the signal <name> with its own signal
# handler. The descriptor that the test holds makes a replay read each later
# expectation. Only the case sleeps, so a late signal still comes before the
# replays. The line <first> comes first in the module.
own_handler() {
  printf '%s\n' "$2" 'import signal' 'import time' 'from pathlib import Path' \
    'def test_one():' '    replayed = Path("../marker").exists()' '    held = open("/dev/null")' \
    "    signal.signal(signal.$1, lambda *_: None)" \
    '    Path("../marker").touch()' '    time.sleep(2 * (not replayed))' \
    '    assert held.name == "/dev/null"' '    assert held.mode == "r"' \
    '    assert held.close() is None' \
    'def test_two():' '    assert 1 == 1' >test_own.py
}

@test "a test with its own signal handler keeps its outcome through its replays" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  own_handler SIGTERM ''

  run -0 --separate-stderr interrupt test_own.py 0 alone TERM

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_own.py::test_one passed
2 cases: 1 passed, 1 unreached
rerun: purba test_own.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a test with its own signal handler keeps its outcome, though each replay loads its module" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  own_handler SIGINT 'KEPT = open("/dev/null")'

  run -0 --separate-stderr interrupt test_own.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_own.py::test_one passed
2 cases: 1 passed, 1 unreached
rerun: purba test_own.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a test with its own signal handler keeps its outcome, though each fork runs Python" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # `logging` registers a hook in Python that runs before each fork.
  own_handler SIGINT 'import logging'

  run -0 --separate-stderr interrupt test_own.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_own.py::test_one passed
2 cases: 1 passed, 1 unreached
rerun: purba test_own.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a test with its own signal handler keeps its outcome, though each replay builds its inputs" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # The hook of `logging` runs Python before each fork, so the zygote keeps the interrupt.
  printf '%s\n' 'import logging' 'import signal' 'import time' 'from pathlib import Path' \
    'from purba import use' \
    'def one() -> int:' '    return 1' 'def two() -> int:' \
    '    Path(f"../built {Path("../marker").exists()}").touch()' '    return 2' \
    'def test_one(n: int = use(one), m: int = use(two)):' \
    '    replayed = Path("../marker").exists()' '    held = open("/dev/null")' \
    '    signal.signal(signal.SIGINT, lambda *_: None)' \
    '    Path("../marker").touch()' '    time.sleep(2 * (not replayed))' \
    '    got = n + m' '    assert got == 3' '    assert held.name == "/dev/null"' \
    '    assert held.close() is None' \
    'def test_two():' '    assert 1 == 1' >test_own.py

  run -0 --separate-stderr interrupt test_own.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_own.py::test_one passed
2 cases: 1 passed, 1 unreached
rerun: purba test_own.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -e '../built True' ]] || false
}

@test "an interrupt that reaches purba alone before the fork of a replay stops the replay" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # Each hook is a C function. The fork of the test sends signal 0, which does nothing.
  printf '%s\n' 'import os' 'import signal' 'import time' 'from functools import partial' \
    'from itertools import repeat' 'from pathlib import Path' \
    'os.register_at_fork(before=partial(sum, range(20_000_000)))' \
    'KILLS = map(os.kill, repeat(os.getppid()), [0, signal.SIGTERM])' \
    'os.register_at_fork(before=partial(next, KILLS, None))' \
    'def test_one():' '    replayed = Path("../held").exists()' '    held = open("../held", "w")' \
    '    time.sleep(replayed)' '    Path(f"../ended {replayed}").touch()' \
    '    assert 1 == 1' '    assert held.name == "held"' >test_fork.py

  run -143 --separate-stderr purba test_fork.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_fork.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_fork.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -e '../ended False' ]] || false
  [[ ! -e '../ended True' ]] || false
}

@test "an interrupt that reaches purba alone as it forks the zygote stops the load" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # The hook is a C function that runs in purba, before purba keeps the pid of the zygote.
  printf '%s\n' 'import os' 'import signal' 'from functools import partial' \
    'os.register_at_fork(after_in_parent=partial(os.kill, os.getpid(), signal.SIGTERM))' \
    >sitecustomize.py
  printf '%s\n' 'import time' 'from pathlib import Path' 'time.sleep(1)' \
    'Path("../loaded").touch()' 'def test_one():' '    assert 1 == 1' >test_load.py

  PYTHONPATH="${PWD}" run -143 --separate-stderr purba test_load.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
1 case: 1 unreached
LINES
  [[ ! -e ../loaded ]] || false
}

@test "an interrupt that reaches purba alone stops the load after a module whose process died" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # The parent of the test is the zygote, and the parent of a load is purba.
  printf '%s\n' 'import os' 'import signal' 'def test_one():' \
    '    os.kill(os.getppid(), signal.SIGKILL)' '    assert 1 == 1' >test_dies.py
  printf '%s\n' 'import os' 'import signal' 'import time' 'from pathlib import Path' \
    'os.kill(os.getppid(), signal.SIGTERM)' 'time.sleep(1)' 'Path("../loaded").touch()' \
    'def test_one():' '    assert 1 == 1' >test_load.py

  run -143 --separate-stderr purba

  [[ "${output}" == *'1 unreached'* ]] || false
  [[ ! -e ../loaded ]] || false
}

@test "a test that ran purba itself still gets one interrupt from a signal that reaches it twice" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  mkdir inner
  cp pyproject.toml inner
  printf '%s\n' 'def test_one():' '    assert 1 == 1' >inner/test_inner.py
  # A module of its own calls purba, since a test that reads `purba._main` gets a notice.
  printf '%s\n' 'import os' 'import sys' 'import purba' 'def run():' '    os.chdir("inner")' \
    '    sys.argv[1:] = ["test_inner.py"]' '    code = purba._main()' '    os.chdir("..")' \
    '    return code' >nested.py
  printf '%s\n' 'import os' 'import signal' 'import time' 'from pathlib import Path' \
    'import nested' 'def test_one():' '    code = nested.run()' '    try:' \
    '        os.kill(os.getpid(), signal.SIGTERM)' '        time.sleep(5)' '    finally:' \
    '        os.kill(os.getpid(), signal.SIGTERM)' '        time.sleep(0.2)' \
    '        Path("../finished").touch()' '    assert code == 0' >test_outer.py

  run -143 --separate-stderr purba test_outer.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_outer.py::test_one interrupted
    wrote:
      test_inner.py::test_one passed
      1 case: 1 passed
1 case: 1 interrupted
rerun: purba test_outer.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -e ../finished ]] || false
}

@test "an interrupt to a purba that runs in a test, or to the purba of that test, stops both runs" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  mkdir inner
  cp pyproject.toml inner
  printf '%s\n' 'import os, signal, time' 'from pathlib import Path' \
    'def test_inner():' '    os.kill(int(os.environ["STRUCK"]), signal.SIGTERM)' \
    '    time.sleep(3)' '    Path("../../slept").touch()' '    assert 1 == 1' >inner/test_inner.py
  printf '%s\n' 'import os' 'import sys' 'import purba' 'OUTER = os.getppid()' 'def run():' \
    '    pids = {"inner": os.getpid(), "outer": OUTER}' \
    '    os.environ["STRUCK"] = str(pids[os.environ["STRIKES"]])' '    os.chdir("inner")' \
    '    sys.argv[1:] = ["test_inner.py"]' '    return purba._main()' >nested.py
  printf '%s\n' 'import nested' 'def test_outer():' '    code = nested.run()' \
    '    assert code == 0' 'def test_later():' '    assert 1 == 1' >test_outer.py
  local struck
  for struck in inner outer; do
    STRIKES=${struck} run -143 --separate-stderr purba test_outer.py

    diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_outer.py::test_outer interrupted
    wrote:
      test_inner.py::test_inner interrupted
      1 case: 1 interrupted
      rerun: purba test_inner.py --random-seed 81
      --random-seed 81 repeats any random values of this run
2 cases: 1 interrupted, 1 unreached
rerun: purba test_outer.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
    [[ ! -e ../slept ]] || false
  done
}

# Writes `struck.py`. `strike(<module>, <name>)` makes the process that next looks
# <name> up in <module> send itself SIGTERM, once. The file `struck` then exists. With
# `armed`, it does so only once the file <armed> exists.
strike_at() {
  cat >struck.py <<'PY'
import os
import signal
import types
from pathlib import Path


def strike(module: types.ModuleType, struck: str, *, armed: str = ".") -> None:
    class Struck(types.ModuleType):
        def __getattribute__(self, name: str) -> object:
            if name == struck and Path(armed).exists() and not Path("../struck").exists():
                Path("../struck").touch()
                os.kill(os.getpid(), signal.SIGTERM)
            return super().__getattribute__(name)

    module.__class__ = Struck
PY
}

@test "a Ctrl-C that lands as purba starts again ends purba, and no test runs" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # Where it is set, purba does not start again.
  unset PYTHONHASHSEED
  printf '%s\n' 'from pathlib import Path' 'Path("../loaded").touch()' \
    'def test_one():' '    assert 1 == 1' >test_load.py
  # purba calls each of these before it replaces its process. Python's `raise_signal`
  # raises in the call. C's `kill` does not, and a signal that Python keeps is lost at
  # `execve`.
  cat >sitecustomize.py <<'PY'
import ctypes
import os
import signal
from functools import partial

KILL = partial(ctypes.CDLL(None).kill, os.getpid(), int(signal.SIGINT))
# `execve` also gets a list, which `ctypes` cannot pass without a type.
KILL_AT_EXECVE = ctypes.CDLL(None).kill
KILL_AT_EXECVE.argtypes = [ctypes.c_int] * 2 + [ctypes.py_object] * 3
STEP = os.environ.pop("STEP", None)
# `bats --jobs` ignores the signal, and Python then sets no signal handler.
signal.signal(signal.SIGINT, signal.default_int_handler)


class Variables(dict):
    __setitem__ = staticmethod(KILL)


def struck(call):
    def strike(*args):
        signal.raise_signal(signal.SIGINT)
        return call(*args)

    return strike


if STEP == "environ":
    os.environ.pop = struck(os.environ.pop)
elif STEP == "samefile":
    os.path.samefile = struck(os.path.samefile)
elif STEP == "variables":
    os.environ.copy = lambda: Variables(os.environ)
elif STEP == "execve":
    os.execve = partial(KILL_AT_EXECVE, os.getpid(), signal.SIGINT)
elif STEP == "no second start":
    # Python still keeps the signal as purba sets its own signal handler.
    os.environ["PYTHONHASHSEED"] = "0"
    os.environ.pop = KILL
PY

  local step
  for step in environ samefile variables execve 'no second start'; do
    echo "the step: ${step}"
    STEP="${step}" PYTHONPATH="${PWD}" run -130 --separate-stderr purba test_load.py
    [[ -z "${output}" ]] || false
    [[ "${stderr}" != *'purba: interrupt'* ]] || false
    [[ ! -e ../loaded ]] || false
  done
}

@test "an interrupt that lands as purba prepares a load stops the load" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # purba calls `warnings.simplefilter` in the zygote just before it runs the module.
  printf '%s\n' 'import os' 'import signal' 'import warnings' \
    'PURBA, FILTER = os.getpid(), warnings.simplefilter' \
    'def struck(*args, **kwargs):' '    FILTER(*args, **kwargs)' \
    '    if os.getpid() != PURBA:' '        os.kill(os.getpid(), signal.SIGTERM)' \
    'warnings.simplefilter = struck' >sitecustomize.py
  printf '%s\n' 'from pathlib import Path' 'Path("../loaded").touch()' \
    'def test_one():' '    assert 1 == 1' >test_load.py

  PYTHONPATH="${PWD}" run -143 --separate-stderr purba test_load.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
1 case: 1 unreached
LINES
  [[ ! -e ../loaded ]] || false

  # Python raises for a signal only once `compile`, a C function, returned.
  cat >sitecustomize.py <<'PY'
import os
import sys


def strike(event: str, args: tuple[object, ...]) -> None:
    if event == "compile" and str(args[1]).endswith("test_load.py"):
        late = ["sh", "-c", f"sleep 0.2; kill -TERM {os.getpid()}"]
        os.posix_spawn("/bin/sh", late, os.environ)


sys.addaudithook(strike)
PY
  printf 'x = %s\n' {1..400000} >>test_load.py

  PYTHONPATH="${PWD}" run -143 --separate-stderr purba test_load.py

  [[ "${output}" == '1 case: 1 unreached' ]] || false
  [[ ! -e ../loaded ]]
}

@test "an interrupt that lands as purba looks a case up starts no fixture" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  strike_at
  printf '%s\n' 'import sys' 'from pathlib import Path' 'from purba import case, use' \
    'from struck import strike' 'strike(sys.modules[__name__], "first")' \
    'def one() -> int:' '    Path("../built").touch()' '    return 1' \
    'def test_one(n: int):' '    got = n + 1' '    assert got == 2' \
    'first = case(test_one, n=use(one))' \
    'def test_two():' '    assert 1 == 1' >test_build.py

  run -143 --separate-stderr purba test_build.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_build.py::test_one::first interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_build.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -e ../struck ]] || false
  [[ ! -e ../built ]] || false
}

@test "an interrupt that lands between the inputs and the call undoes a stock, and starts no call" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  strike_at
  # purba calls `sys.monitoring.restart_events` once the inputs are built.
  printf '%s\n' 'import sys' 'from pathlib import Path' \
    'from purba import Fingerprints, Samples, use' 'from struck import strike' \
    'strike(sys.monitoring, "restart_events")' \
    'class Box(Samples[int], Fingerprints[int]):' \
    '    def sample(self) -> int:' '        return 1' \
    '    def fingerprint(self, value: int, /) -> object:' '        return value' \
    '    def discard(self, value: int, /) -> None:' '        Path("../discarded").touch()' \
    'def test_one(box: int = use(Box)):' '    Path("../called").touch()' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 1' >test_call.py

  run -143 --separate-stderr purba test_call.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_call.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_call.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -e ../struck ]] || false
  [[ -e ../discarded ]] || false
  [[ ! -e ../called ]] || false
}

@test "an interrupt that lands as a replay looks its case up stops the replay" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  strike_at
  printf '%s\n' 'import sys' 'from pathlib import Path' 'from purba import case, use' \
    'from struck import strike' 'strike(sys.modules[__name__], "first", armed="../held")' \
    'def one() -> int:' '    Path(f"../built {Path("../held").exists()}").touch()' '    return 1' \
    'def test_one(n: int):' '    replayed = Path("../held").exists()' \
    '    held = open("../held", "w")' \
    '    Path(f"../ended {replayed}").touch()' \
    '    got = n + 1' '    assert got == 2' '    assert held.name == "held"' \
    '    assert held.close() is None' 'first = case(test_one, n=use(one))' \
    >test_replay.py

  run -143 --separate-stderr purba test_replay.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_replay.py::test_one::first interrupted
1 case: 1 interrupted
rerun: purba test_replay.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -e ../struck ]] || false
  [[ -e '../ended False' ]] || false
  [[ ! -e '../built True' ]] || false
  [[ ! -e '../ended True' ]] || false
}

@test "an interrupt that ends the load just after purba forks the zygote gives no project error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # The hook runs in purba, before purba keeps the pid of the zygote. The module loads meanwhile.
  printf '%s\n' 'import os' 'import signal' 'import time' 'PURBA = os.getpid()' \
    'def late() -> None:' '    if os.getpid() == PURBA:' '        end = time.monotonic() + 30' \
    '        while not os.path.exists("../armed") and time.monotonic() < end:' \
    '            time.sleep(0.01)' \
    '        os.kill(PURBA, signal.SIGTERM)' \
    'os.register_at_fork(after_in_parent=late)' >sitecustomize.py
  printf '%s\n' 'import signal' 'import time' 'from pathlib import Path' \
    'signal.signal(signal.SIGTERM, signal.SIG_DFL)' 'Path("../armed").touch()' 'time.sleep(2)' \
    'def test_one():' '    assert 1 == 1' >test_ends.py

  PYTHONPATH="${PWD}" run -143 --separate-stderr purba test_ends.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
1 case: 1 unreached
rerun: purba test_ends.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "an interrupt that reaches purba before the fork of the zygote stops the load" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # `os.kill` runs Python's signal handler before it returns, and C's `kill` does not.
  printf '%s\n' 'import ctypes' 'import os' 'import signal' 'from functools import partial' \
    'KILL = partial(ctypes.CDLL(None).kill, os.getpid(), int(signal.SIGTERM))' \
    'os.register_at_fork(before=KILL)' >sitecustomize.py
  printf '%s\n' 'import time' 'from pathlib import Path' 'time.sleep(1)' \
    'Path("../loaded").touch()' 'def test_one():' '    assert 1 == 1' >test_load.py

  PYTHONPATH="${PWD}" run -143 --separate-stderr purba test_load.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
1 case: 1 unreached
LINES
  [[ ! -e ../loaded ]] || false
}

@test "an interrupt that lands as a test's process prepares its load stops that load" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  # The open file makes the test's process load the module again.
  printf '%s\n' 'import os' 'import signal' 'import warnings' 'from pathlib import Path' \
    'FILTER = warnings.simplefilter' \
    'def struck(*args, **kwargs):' '    FILTER(*args, **kwargs)' \
    '    if Path("../first").exists() and not Path("../struck").exists():' \
    '        Path("../struck").touch()' '        os.kill(os.getpid(), signal.SIGTERM)' \
    'warnings.simplefilter = struck' >sitecustomize.py
  printf '%s\n' 'from pathlib import Path' 'KEPT = open("/dev/null")' \
    'Path("../second" if Path("../first").exists() else "../first").touch()' \
    'def test_one():' '    assert 1 == 1' >test_again.py

  PYTHONPATH="${PWD}" run -143 --separate-stderr purba test_again.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_again.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_again.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -e ../struck ]] || false
  [[ ! -e ../second ]] || false
}

@test "after an interrupt that a fixture catches, no later fixture starts" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os' 'import signal' 'from pathlib import Path' 'from purba import use' \
    'def one() -> int:' '    try:' '        os.kill(os.getpid(), signal.SIGTERM)' \
    '    except KeyboardInterrupt:' '        Path("../caught").touch()' '    return 1' \
    'def two() -> int:' '    Path("../later").touch()' '    return 2' \
    'def test_one(n: int = use(one), m: int = use(two)):' '    got = n + m' \
    '    assert got == 3' >test_later.py

  run -143 --separate-stderr purba test_later.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_later.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_later.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -e ../caught ]] || false
  [[ ! -e ../later ]] || false
}

@test "an interrupt that a fixture of a replay catches starts no call of the replay" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os' 'import signal' 'from pathlib import Path' 'from purba import use' \
    'def one() -> int:' '    if Path("../held").exists():' '        try:' \
    '            os.kill(os.getpid(), signal.SIGTERM)' '        except KeyboardInterrupt:' \
    '            Path("../caught").touch()' '    return 1' \
    'def test_one(n: int = use(one)):' '    replayed = Path("../held").exists()' \
    '    held = open("../held", "w")' '    Path(f"../ended {replayed}").touch()' \
    '    got = n + 1' '    assert got == 2' '    assert held.name == "held"' \
    '    assert held.close() is None' >test_replay.py

  run -143 --separate-stderr purba test_replay.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_replay.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_replay.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -e ../caught ]] || false
  [[ -e '../ended False' ]] || false
  [[ ! -e '../ended True' ]] || false
}

@test "purba waits for a thread of a test that an interrupt stopped" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os' 'import signal' 'import threading' 'import time' \
    'from pathlib import Path' \
    'def late() -> None:' '    time.sleep(1)' '    Path("../thread").touch()' \
    'def test_one():' '    threading.Thread(target=late).start()' \
    '    os.kill(os.getpid(), signal.SIGTERM)' '    assert 1 == 1' >test_thread.py

  run -143 --separate-stderr purba test_thread.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_thread.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_thread.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -e ../thread ]] || false
}

@test "a second interrupt ends the replay of a test that met the first" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal' 'import time' 'from pathlib import Path' \
    'def test_one():' '    replayed = Path("../marker").exists()' '    held = open("/dev/null")' \
    '    signal.signal(signal.SIGINT, lambda *_: None)' \
    '    Path("../marker").touch()' '    time.sleep([1, 2][replayed])' \
    '    Path(f"../ended {replayed}").touch()' \
    '    assert 1 == 1' '    assert held.name == "/dev/null"' >test_second.py

  run -0 --separate-stderr interrupt test_second.py 0 alone INT INT
  # A replay that outlives purba would write its file by then.
  sleep 2

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_second.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_second.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == "${SIGINT_LINE}"$'\npurba ended by SIGINT' ]] || false
  [[ -e '../ended False' ]] || false
  [[ ! -e '../ended True' ]] || false
}

# Writes `struck.py`. After `strike()`, the process that next looks up the
# warning filters sends itself <signal>, once. purba looks them up after each
# statement before the first expectation, as a piece ends, and after a load, so
# the signal lands in purba's call.
struck() {
  cat >struck.py <<PY
import signal
import types
import warnings
from pathlib import Path


class Struck(types.ModuleType):
    def __getattribute__(self, name: str) -> object:
        if name in {"filters", "_get_filters"} and not Path("../struck").exists():
            Path("../struck").touch()
            signal.raise_signal(signal.$1)
        return super().__getattribute__(name)


def strike() -> None:
    warnings.__class__ = Struck
PY
}

@test "a Ctrl-C that lands while purba compares the warning filters stops the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  struck SIGINT
  printf '%s\n' 'from pathlib import Path' 'from struck import strike' \
    'def test_one():' '    n = 1' '    strike()' '    Path("../ran on").touch()' \
    '    assert n == 1' \
    >test_filters.py

  run -0 --separate-stderr interrupt test_filters.py 0 none

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_filters.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_filters.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ ! -e "../ran on" ]]
}

@test "a raise of the test's own signal handler as purba compares the filters reaches it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  struck SIGUSR1
  printf '%s\n' 'import signal' 'from pathlib import Path' 'from struck import strike' \
    'def late(*_):' '    raise TimeoutError("late")' \
    'def test_one():' '    n = 1' '    signal.signal(signal.SIGUSR1, late)' '    strike()' \
    '    Path("../ran on").touch()' '    assert n == 1' >test_filters.py

  run -0 --separate-stderr interrupt test_filters.py 0 none

  [[ "${output}" == *'test_filters.py::test_one raised: TimeoutError: late'* ]] || false
  [[ ! -e "../ran on" ]]
}

@test "a raise of the test's own signal handler as a with begins still ends its manager" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  struck SIGUSR1
  printf '%s\n' 'import signal' 'from pathlib import Path' 'from struck import strike' \
    'def late(*_):' '    raise TimeoutError("late")' \
    'class Gate:' '    def __enter__(self):' '        strike()' \
    '    def __exit__(self, *_):' '        Path("../closed").touch()' \
    'def test_one():' '    signal.signal(signal.SIGUSR1, late)' '    with Gate():' \
    '        got = 1' '    assert got == 1' >test_gate.py

  run -0 --separate-stderr interrupt test_gate.py 0 none

  [[ "${output}" == *'test_gate.py::test_one raised: TimeoutError: late'* ]] || false
  [[ -e ../closed ]]
}

@test "a Ctrl-C that lands while purba lists the threads stops the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal' 'import threading' 'from pathlib import Path' \
    'class Lock:' \
    '    def __enter__(self):' '        signal.raise_signal(signal.SIGINT)' '        str(1)' \
    '    def __exit__(self, *_):' '        pass' \
    'class Rows:' '    def __eq__(self, other):' \
    '        Path("../read").touch()' '        return True' \
    'def test_one():' '    rows = Rows()' '    vars(threading)["_active_limbo_lock"] = Lock()' \
    '    assert rows == 1' \
    'def test_two():' '    n = 1' '    assert n == 1' >test_threads.py

  run -0 --separate-stderr interrupt test_threads.py 0 none

  [[ ! -e ../read ]] || false
  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_threads.py::test_one interrupted
2 cases: 1 interrupted, 1 unreached
rerun: purba test_threads.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a Ctrl-C that lands while purba asks whether a value is an iterator stops the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal' 'from pathlib import Path' \
    'class Rows:' \
    '    def __iter__(self):' '        signal.raise_signal(signal.SIGINT)' '        str(1)' \
    '        return self' \
    '    def __next__(self):' '        raise StopIteration' \
    '    def __eq__(self, other):' '        Path("../read").touch()' '        return True' \
    'def test_one():' '    rows = Rows()' '    assert rows == 1' >test_iterator.py

  run -0 --separate-stderr interrupt test_iterator.py 0 none

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_iterator.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_iterator.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ ! -e ../read ]]
}

@test "a Ctrl-C that lands as a raises ends stops the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  struck SIGINT
  printf '%s\n' 'from pathlib import Path' 'from purba import raises' 'from struck import strike' \
    'def refuse():' '    strike()' '    raise ValueError("no")' \
    'def test_one():' '    with raises(ValueError) as caught:' '        refuse()' \
    '    Path("../ran on").touch()' '    assert str(caught.value) == "no"' >test_raises.py

  run -0 --separate-stderr interrupt test_raises.py 0 none

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_raises.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_raises.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ ! -e "../ran on" ]]
}

@test "a raise of a test's signal handler as a warns ends reaches it after the cleanup" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  struck SIGUSR1
  printf '%s\n' 'import signal' 'import warnings' 'from pathlib import Path' \
    'from purba import warns' 'from struck import strike' \
    'def late(*_):' '    raise TimeoutError("late")' \
    'def heed():' '    strike()' '    raise ValueError("no")' \
    'def test_one():' '    signal.signal(signal.SIGUSR1, late)' \
    '    before = warnings.filters' '    try:' \
    '        with warns(DeprecationWarning) as caught:' '            heed()' \
    '    finally:' '        Path(f"../back {warnings.filters is before}").touch()' \
    '    assert str(caught.value) == "old"' >test_warns.py

  run -0 --separate-stderr interrupt test_warns.py 0 none

  [[ "${output}" == *'test_warns.py::test_one raised: TimeoutError: late'* ]] || false
  [[ -e "../back True" ]]
}

@test "a raise of the test's own signal handler as a raises fails reaches the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  struck SIGUSR1
  printf '%s\n' 'import signal' 'from purba import raises' 'from struck import strike' \
    'def late(*_):' '    raise TimeoutError("late")' \
    'def refuse():' '    strike()' '    raise ValueError("no")' \
    'def test_one():' '    signal.signal(signal.SIGUSR1, late)' \
    '    with raises(ValueError, match="yes") as caught:' '        refuse()' \
    '    assert str(caught.value) == "yes"' >test_match.py

  run -0 --separate-stderr interrupt test_match.py 0 none

  [[ "${output}" == *'test_match.py::test_one raised: TimeoutError: late'* ]]
}

@test "a Ctrl-C that lands while purba asks a class for a name stops the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal' 'from pathlib import Path' \
    'class Meta(type):' '    def __getattr__(cls, name):' '        if name == "__next__":' \
    '            signal.raise_signal(signal.SIGINT)' '            str(1)' \
    '        raise AttributeError(name)' \
    'class Rows(metaclass=Meta):' \
    '    def __eq__(self, other):' '        Path("../read").touch()' '        return True' \
    'def test_one():' '    rows = Rows()' '    assert rows == 1' >test_meta.py

  run -0 --separate-stderr interrupt test_meta.py 0 none

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_meta.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_meta.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ ! -e ../read ]]
}

@test "a Ctrl-C that lands while purba asks for the class of a value stops the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal' 'from pathlib import Path' \
    'class Rows:' \
    '    @property' '    def __class__(self):' '        signal.raise_signal(signal.SIGINT)' \
    '        str(1)' '        return Rows' \
    '    def __iter__(self):' '        return self' \
    '    def __next__(self):' '        raise StopIteration' \
    '    def __eq__(self, other):' '        Path("../read").touch()' '        return True' \
    'def test_one():' '    rows = Rows()' '    assert rows == 1' >test_class.py

  run -0 --separate-stderr interrupt test_class.py 0 none

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_class.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_class.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ ! -e ../read ]]
}

@test "a warning filter whose comparison raises gives its raise to the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import warnings' \
    'class Filter:' '    def __eq__(self, other):' '        raise LookupError("no order")' \
    'def swap(filters):' '    filters[0] = Filter()' \
    'def test_one():' '    n = 1' '    swap(warnings.filters)' '    assert n == 1' >test_filter.py

  run -0 --separate-stderr interrupt test_filter.py 0 none

  [[ "${output}" == *'test_filter.py::test_one raised: LookupError: no order'* ]]
}

@test "a raise of a module's own signal handler as purba compares the filters ends its load" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  struck SIGUSR1
  printf '%s\n' 'import signal' 'from struck import strike' \
    'def late(*_):' '    raise TimeoutError("late")' \
    'signal.signal(signal.SIGUSR1, late)' 'strike()' \
    'def test_one():' '    n = 1' '    assert n == 1' >test_load.py

  run -0 --separate-stderr interrupt test_load.py 0 none

  [[ "${output}" == *'test_load.py project error: TimeoutError: late'* ]]
}

@test "a module whose threads do not list after its load loads again for each test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os' 'import threading' 'from pathlib import Path' \
    'with Path("../loads").open("a") as loads:' '    print(os.getpid(), file=loads)' \
    'FIRST = Path("../loads").read_text().split()[0]' \
    'class Lock:' \
    '    def __enter__(self):' '        if str(os.getpid()) == FIRST:' \
    '            raise RuntimeError("no list")' \
    '    def __exit__(self, *_):' '        pass' \
    'vars(threading)["_active_limbo_lock"] = Lock()' \
    'def test_one():' '    n = 1' '    assert n == 1' \
    'def test_two():' '    n = 1' '    assert n == 1' >test_l.py

  run -0 --separate-stderr interrupt test_l.py 0 none

  local loads
  loads=$(wc -l <../loads)
  [[ "${loads}" -eq 3 ]] || false
  [[ "${output}" == $'test_l.py::test_one passed\ntest_l.py::test_two passed\n2 cases: 2 passed' ]]
}

@test "a value whose __iter__ raises is no iterator, and its expectation is read" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'class Rows:' \
    '    def __iter__(self):' '        raise TypeError("closed")' \
    '    def __next__(self):' '        raise StopIteration' \
    '    def __eq__(self, other):' '        return True' \
    'def test_one():' '    rows = Rows()' '    assert rows == 1' >test_closed.py

  run -0 --separate-stderr interrupt test_closed.py 0 none

  [[ "${output}" == $'test_closed.py::test_one passed\n1 case: 1 passed' ]]
}

@test "a caught raise as purba lists the threads leaves each later expectation read alone" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal' 'import threading' 'from contextlib import suppress' \
    'def late(*_):' '    raise TimeoutError("late")' \
    'class Lock:' \
    '    def __enter__(self):' '        signal.raise_signal(signal.SIGUSR1)' '        str(1)' \
    '    def __exit__(self, *_):' '        pass' \
    'def test_one():' '    rows = [1]' '    signal.signal(signal.SIGUSR1, late)' \
    '    vars(threading)["_active_limbo_lock"] = Lock()' \
    '    with suppress(TimeoutError):' '        assert rows == [1]' \
    '    assert rows.pop() == 1' '    assert rows == []' >test_caught.py

  run -0 --separate-stderr interrupt test_caught.py 0 none

  local differs='test_caught.py::test_one project error: [readings-differ]'
  [[ "${output}" == *"${differs}"*'rows == []'* ]] || false
  local list='purba cannot list the threads of the test: TimeoutError: late'
  [[ "${output}" == *"test_caught.py::test_one project error: ${list}"* ]]
}

@test "a test whose threads do not list as purba joins them prints a project error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import threading' 'import time' \
    'class Lock:' '    def __enter__(self):' '        raise RuntimeError("no list")' \
    '    def __exit__(self, *_):' '        pass' \
    'class Breaks:' '    def __enter__(self):' '        return self' \
    '    def __exit__(self, *_):' '        vars(threading)["_active_limbo_lock"] = Lock()' \
    'def fail():' '    time.sleep(0.3)' '    raise ValueError("lost")' \
    'def test_one():' '    n = 1' '    with Breaks():' \
    '        threading.Thread(target=fail, name="T").start()' '        assert n == 1' >test_join.py

  run -0 --separate-stderr interrupt test_join.py 0 none

  local list='purba cannot list the threads of the test: RuntimeError: no list'
  [[ "${output}" == *"test_join.py::test_one project error: ${list}"* ]]
}

@test "the error of the join of the threads prints before the error of a thread" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import threading' \
    'class Lock:' '    def __enter__(self):' '        raise RuntimeError("no list")' \
    '    def __exit__(self, *_):' '        pass' \
    'class Breaks:' '    def __enter__(self):' '        return self' \
    '    def __exit__(self, *_):' '        vars(threading)["_active_limbo_lock"] = Lock()' \
    'def fail():' '    raise ValueError("lost")' \
    'def test_one():' '    n = 1' '    with Breaks():' \
    '        thread = threading.Thread(target=fail, name="T")' '        thread.start()' \
    '        thread.join()' '        assert n == 1' >test_two_lines.py

  run -4 --separate-stderr purba test_two_lines.py

  local list='purba cannot list the threads of the test: RuntimeError: no list'
  screen_is <<LINES
test_two_lines.py::test_one passed
test_two_lines.py::test_one project error: ${list}
test_two_lines.py::test_one project error: thread T raised ValueError: lost
    wrote:
      Exception in thread T:
      ValueError: lost
1 case: 1 passed; 2 project errors
rerun 2 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

# purba lists the threads that the test left, and then lists them again to join them.
@test "a Ctrl-C while purba lists the threads of the join prints no line of the join" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import threading' 'import time' 'from pathlib import Path' 'lists = []' \
    'class Lock:' '    def __enter__(self):' '        lists.append(1)' \
    '        if len(lists) == 2:' '            Path("../marker").touch()' \
    '            time.sleep(3)' \
    '    def __exit__(self, *_):' '        pass' \
    'class Breaks:' '    def __enter__(self):' '        return self' \
    '    def __exit__(self, *_):' '        vars(threading)["_active_limbo_lock"] = Lock()' \
    'def test_one():' '    n = 1' '    with Breaks():' '        assert n == 1' >test_slow_list.py

  run -0 --separate-stderr interrupt test_slow_list.py 0

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_slow_list.py::test_one passed
1 case: 1 passed
rerun: purba test_slow_list.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr##*$'\n'}" == 'purba ended by SIGINT' ]]
}

@test "a Ctrl-C that lands while purba asks the class of a with item for its entry stops the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import signal' 'from pathlib import Path' \
    'class Meta(type):' '    def __getattribute__(cls, name):' \
    '        if name == "__enter__" and not Path("../asked").exists():' \
    '            Path("../asked").touch()' '            signal.raise_signal(signal.SIGINT)' \
    '            str(1)' '        return super().__getattribute__(name)' \
    'class Box(metaclass=Meta):' '    def __enter__(self):' '        return self' \
    '    def __exit__(self, *_):' '        pass' \
    'def test_one():' '    n = 1' '    with Box():' '        Path("../ran on").touch()' \
    '    assert n == 1' >test_with.py

  run -0 --separate-stderr interrupt test_with.py 0 none

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_with.py::test_one interrupted
1 case: 1 interrupted
rerun: purba test_with.py --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -e ../asked ]] || false
  [[ ! -e "../ran on" ]]
}

@test "a with item whose class raises as purba looks up its entry runs as in Python" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'class Entry:' '    def __get__(self, held, owner):' \
    '        if held is None:' '            raise TypeError("instance only")' \
    '        return lambda: held' \
    'class Box:' '    __enter__ = Entry()' '    def __exit__(self, *_):' '        pass' \
    'def test_one():' '    rows = []' '    with Box():' '        rows.append(1)' \
    '    assert rows == [1]' >test_entry.py

  run -0 --separate-stderr interrupt test_entry.py 0 none

  [[ "${output}" == $'test_entry.py::test_one passed\n1 case: 1 passed' ]]
}

# Runs `purba test_file.py` in a terminal of its own. The leader of the session
# plays the shell. Once the file `marker` exists, it sends purba alone <signals>
# SIGTERMs, one second apart. A Ctrl-C also reaches the prompt of `pdb`, which can
# then turn the echo on before purba kills it. At that prompt, the helper makes
# the marker once the echo is off. <place> is one of these:
#
#   foreground     purba has the foreground of the terminal.
#   to-background  purba starts in the foreground. Before the signals, the shell
#                  takes the foreground back, and turns the echo off, as a line
#                  editor does.
#   to-foreground  the shell turns the echo off, and starts purba in the
#                  background. Before the signals, it turns the echo on, and gives
#                  purba the foreground.
#   piped          purba has the foreground, and its stdout is no terminal. The
#                  shell turns the echo off before purba starts, as `less` does
#                  when it reads that stdout, and on before the signals.
#   stdout-elsewhere  purba has the foreground, its stdout is no terminal, and
#                  no other program changes the settings.
#
# It prints how purba ended, and whether the terminal then has the settings that
# it had before purba, or that the shell last gave it. `PENDIN` is no setting:
# macOS turns it on when a program turns `ICANON` on.
# https://github.com/apple-oss-distributions/xnu/blob/f6217f89/bsd/kern/tty.c#L1358-L1361
in_terminal() {
  local purba
  purba=$(command -v purba)
  "${purba%/*}/python" - "${purba}" "$@" <<'PY'
import os, pty, select, signal, sys, termios, time

purba, place, signals = sys.argv[1:]
said, say = os.pipe()
shell, terminal = pty.fork()

def settings():
    now = termios.tcgetattr(0)
    now[3] &= ~termios.PENDIN
    return now

def echo(on):
    now = settings()
    now[3] = now[3] | termios.ECHO if on else now[3] & ~termios.ECHO
    termios.tcsetattr(0, termios.TCSANOW, now)

def play_the_shell():
    signal.signal(signal.SIGTTOU, signal.SIG_IGN)
    if place in ("to-foreground", "piped"):
        echo(False)
    before = settings()
    go, start = os.pipe()
    child = os.fork()
    if child == 0:
        os.setpgid(0, 0)
        os.read(go, 1)
        signal.signal(signal.SIGTTOU, signal.SIG_DFL)
        if place in ("piped", "stdout-elsewhere"):
            os.dup2(os.open(os.devnull, os.O_WRONLY), 1)
        os.execv(purba, [purba, "test_file.py"])
    os.setpgid(child, child)
    if place != "to-foreground":
        os.tcsetpgrp(0, child)
    os.write(start, b"1")
    deadline = time.monotonic() + 30
    while not os.path.exists("../marker"):
        if time.monotonic() > deadline:
            os.killpg(child, signal.SIGKILL)
            return "never made the marker\n"
        time.sleep(0.01)
    if place == "to-background":
        os.tcsetpgrp(0, os.getpgrp())
        echo(False)
        before = settings()
    if place in ("to-foreground", "piped"):
        echo(True)
        before = settings()
        os.tcsetpgrp(0, child)
    for sent in range(int(signals)):
        time.sleep(1 if sent else 0)
        os.kill(child, signal.SIGTERM)
    for _ in range(1000):
        ended, status = os.waitpid(child, os.WNOHANG | os.WUNTRACED)
        if ended:
            break
        time.sleep(0.01)
    if ended and os.WIFSIGNALED(status):
        how = "ended by " + signal.Signals(os.WTERMSIG(status)).name
    elif ended and os.WIFEXITED(status):
        how = f"exited {os.WEXITSTATUS(status)}"
    else:
        how = "lived 10 seconds after the last signal"
        if ended:
            how = "stopped by " + signal.Signals(os.WSTOPSIG(status)).name
        os.killpg(child, signal.SIGKILL)
    return f"{how}\n{'the same' if settings() == before else 'other'} settings\n"

if shell == 0:
    try:
        os.write(say, f"purba {play_the_shell()}".encode())
    finally:
        os._exit(0)

os.close(say)
text = b""
while not select.select([said], [], [], 0)[0]:
    if select.select([terminal], [], [], 0.01)[0]:
        try:
            text += os.read(terminal, 65536)
        except OSError:
            break  # the shell ended, and closed the terminal
    if b"(Pdb) " in text and not termios.tcgetattr(terminal)[3] & termios.ECHO:
        open("../marker", "w").close()
sys.stdout.write(os.read(said, 4096).decode() or f"the terminal showed {text!r}\n")
PY
}

@test "a second interrupt at the prompt of pdb puts the settings of the terminal back" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'def test_stops():' '    total = 41' '    breakpoint()' \
    '    assert total == 41' >test_file.py

  run -0 in_terminal foreground 2

  diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'the same settings') <(echo "${output}")
}

@test "it puts them back where purba's stdout is no terminal too" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'def test_stops():' '    total = 41' '    breakpoint()' \
    '    assert total == 41' >test_file.py

  run -0 in_terminal stdout-elsewhere 2

  diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'the same settings') <(echo "${output}")
}

@test "a first interrupt keeps the settings that a test gave the terminal" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import os' 'import termios' 'import time' '' '' 'def test_sleeps():' \
    '    terminal = open("/dev/tty")' '    now = termios.tcgetattr(terminal)' \
    '    now[3] &= ~termios.ECHO' '    termios.tcsetattr(terminal, termios.TCSANOW, now)' \
    "    open('../marker', 'w').close()" '    time.sleep(60)' >test_file.py

  run -0 in_terminal foreground 1

  diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'other settings') <(echo "${output}")
}

@test "a second interrupt ends a purba that moved to the background, and changes no setting" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' '' '' 'def test_sleeps():' "    open('../marker', 'w').close()" \
    '    try:' '        time.sleep(60)' '    finally:' '        time.sleep(60)' >test_file.py

  run -0 in_terminal to-background 2

  diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'the same settings') <(echo "${output}")
}

@test "a purba that started in the background changes no setting at a second interrupt" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' '' '' 'def test_sleeps():' "    open('../marker', 'w').close()" \
    '    try:' '        time.sleep(60)' '    finally:' '        time.sleep(60)' >test_file.py

  run -0 in_terminal to-foreground 2

  diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'the same settings') <(echo "${output}")
}

@test "a purba whose stdout is no terminal changes no setting at a second interrupt" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import time' '' '' 'def test_sleeps():' "    open('../marker', 'w').close()" \
    '    try:' '        time.sleep(60)' '    finally:' '        time.sleep(60)' >test_file.py

  run -0 in_terminal piped 2

  diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'the same settings') <(echo "${output}")
}

# Writes `sites.py`, whose objects send the test's process <signal> as purba runs
# their code inside a test's call. `arm()` gives SIGUSR1 a signal handler that
# raises. `Next()` makes the file `ran on` when the test goes on after its raise.
# It does so only in the test's own process, since purba also reads each later
# expectation alone in a fork.
sites() {
  cat >sites.py <<PY
import os
import signal
from pathlib import Path

HOME = []


def late(*_):
    raise TimeoutError("late")


def arm():
    HOME.append(os.getpid())
    signal.signal(signal.SIGUSR1, late)


def strike():
    if os.getpid() in HOME:
        signal.raise_signal(signal.$1)
        str(1)


class Next:
    def __eq__(self, other):
        if os.getpid() in HOME:
            Path("../ran on").touch()
        return True


class Shown:
    def __eq__(self, other):
        return False

    def __repr__(self):
        strike()
        return "Shown()"


class Apart(float):
    def __sub__(self, other):
        return self

    def __abs__(self):
        return self

    def __format__(self, spec):
        strike()
        return "4"


class Meta(type):
    def __getattribute__(cls, name):
        if name == "__qualname__":
            strike()
        return super().__getattribute__(name)


class Kind(metaclass=Meta):
    pass


class Rows:
    def __iter__(self):
        strike()
        return self

    def __next__(self):
        raise StopIteration

    def __eq__(self, other):
        return True


class Entry:
    def __get__(self, held, owner):
        if held is None:
            strike()
        return lambda *_: held


class Box:
    __enter__ = Entry()

    def __exit__(self, *_):
        pass
PY
  cat >test_sites.py <<'PY'
from pathlib import Path

from purba import approx, case
from sites import Apart, Box, Kind, Next, Rows, Shown, arm, strike


class Called:
    def __init__(self, asked):
        self.asked = asked

    def __call__(self):
        return 1

    def __getattr__(self, name):
        if name == self.asked:
            strike()
        raise AttributeError(name)


def test_repr():
    shown = Shown()
    after = Next()
    arm()
    assert shown == 1
    assert after == 1


def test_approx():
    number = Apart(5.0)
    after = Next()
    arm()
    assert number == approx(1.0, abs=0.1)
    assert after == 1


def test_func():
    called = Called("__func__")
    arm()
    got = called()
    Path("../ran on").touch()
    assert got == 1


def test_code():
    called = Called("__code__")
    arm()
    got = called()
    Path("../ran on").touch()
    assert got == 1


def test_iter():
    rows = Rows()
    after = Next()
    arm()
    assert rows == 1
    assert after == 1


def test_with():
    after = Next()
    arm()
    with Box():
        Path("../ran on").touch()
    assert after == 1


def test_class(kind: type) -> None:
    number = 1
    after = Next()
    arm()
    assert isinstance(number, kind)
    assert after == 1


one = case(test_class, kind=Kind)
PY
}

@test "a Ctrl-C that lands as purba runs the code of a test's value stops the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  sites SIGINT

  local site said=""
  for site in repr approx func code class; do
    rm -f "../ran on"
    run -0 --separate-stderr interrupt "test_sites.py::test_${site}" 0 none
    said+="${site}: ${lines[0]##* }"
    if [[ -e "../ran on" ]]; then
      said+=", and it ran on"
    fi
    said+=$'\n'
  done

  diff -u - <(printf '%s' "${said}") <<'LINES'
repr: interrupted
approx: interrupted
func: interrupted
code: interrupted
class: interrupted
LINES
}

@test "a raise of the test's own signal handler as purba runs the code of its value reaches it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  sites SIGUSR1

  run -0 --separate-stderr interrupt test_sites.py 0 none

  local lines
  lines=$(grep '^test_sites\.py::\|^[0-9]' <<<"${output}")
  diff -u - <(printf '%s\n' "${lines}") <<'LINES' || false
test_sites.py::test_repr raised: TimeoutError: late
test_sites.py::test_approx raised: TimeoutError: late
test_sites.py::test_func raised: TimeoutError: late
test_sites.py::test_code raised: TimeoutError: late
test_sites.py::test_iter raised: TimeoutError: late
test_sites.py::test_with raised: TimeoutError: late
test_sites.py::test_class::one raised: TimeoutError: late
7 cases: 7 raised
LINES
  [[ ! -e "../ran on" ]]
}

@test "a raise of the test's own signal handler in the words of each expectation reaches it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  sites SIGUSR1
  cat >test_words.py <<'PY'
from sites import Shown, arm, strike


class Refused(ValueError):
    def __str__(self):
        strike()
        return "no"


class Raises(Shown):
    def __repr__(self):
        raise Refused


class Row:
    def __init__(self):
        self.held = Shown()


def test_not():
    shown = Shown()
    arm()
    assert not shown


def test_isinstance():
    shown = Shown()
    arm()
    assert isinstance(shown, int)


def test_all():
    rows = [Shown()]
    arm()
    assert all(row == 1 for row in rows)


def test_any():
    rows = [Row()]
    arm()
    assert any(row.held == 1 for row in rows)


def test_message():
    shown = Raises()
    arm()
    assert shown == 1
PY

  run -0 --separate-stderr interrupt test_words.py 0 none

  local lines
  lines=$(grep '^test_words\.py::\|^[0-9]' <<<"${output}")
  diff -u - <(printf '%s\n' "${lines}") <<'LINES'
test_words.py::test_not raised: TimeoutError: late
test_words.py::test_isinstance raised: TimeoutError: late
test_words.py::test_all raised: TimeoutError: late
test_words.py::test_any raised: TimeoutError: late
test_words.py::test_message raised: TimeoutError: late
5 cases: 5 raised
LINES
}

@test "a raise of the test's own signal handler as purba looks up a name of a class reaches it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  sites SIGUSR1
  cat >test_names.py <<'PY'
import signal
from pathlib import Path

from purba import Fingerprints, Samples
from sites import Entry, arm, strike


class Box:
    __exit__ = Entry()

    def __enter__(self):
        return self


class Made(type):
    def __getattribute__(cls, name):
        if name == "__init__":
            strike()
        return super().__getattribute__(name)


class Row(metaclass=Made):
    def __init__(self):
        self.n = 1


class Taken(type):
    def __getattribute__(cls, name):
        if name == "sample":
            strike()
        return super().__getattribute__(name)


class Stock(Samples, Fingerprints, metaclass=Taken):
    def sample(self):
        return 1

    def discard(self, value):
        pass

    def fingerprint(self, value):
        return value


class Kept:
    __next__ = Entry()


def gone(*_):
    raise AttributeError("late")


def test_exit():
    n = 1
    arm()
    with Box():
        Path("../ran on").touch()
    assert n == 1


def test_init():
    arm()
    row = Row()
    Path("../ran on").touch()
    assert row.n == 1


def test_stock():
    arm()
    stock = Stock()
    assert stock.sample() == 1


def test_next():
    kept = Kept()
    arm()
    signal.signal(signal.SIGUSR1, gone)
    assert kept != 1
PY

  run -0 --separate-stderr interrupt test_names.py 0 none

  local lines
  lines=$(grep '^test_names\.py::\|^[0-9]' <<<"${output}")
  # Python can add a suggestion to an `AttributeError`.
  lines=${lines/. Did you mean: *\?/}
  diff -u - <(printf '%s\n' "${lines}") <<'LINES' || false
test_names.py::test_exit raised: TimeoutError: late
test_names.py::test_init raised: TimeoutError: late
test_names.py::test_stock raised: TimeoutError: late
test_names.py::test_next raised: AttributeError: late
4 cases: 4 raised
LINES
  [[ ! -e "../ran on" ]]
}

@test "a TypeError of the test's own signal handler as purba subtracts for an approx reaches it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  sites SIGUSR1
  printf '%s\n' 'import signal' 'from purba import approx' 'from sites import arm, strike' \
    'def wrong(*_):' '    raise TypeError("late")' \
    'class Number(float):' '    def __sub__(self, other):' '        strike()' '        return 4.0' \
    'def test_one():' '    number = Number(5.0)' '    arm()' \
    '    signal.signal(signal.SIGUSR1, wrong)' \
    '    assert number == approx(1.0, abs=0.1)' >test_subtracts.py

  run -0 --separate-stderr interrupt test_subtracts.py 0 none

  [[ "${output}" == *'test_subtracts.py::test_one raised: TypeError: late'* ]]
}

# `waits(<text>)` is a callable in C alone. It gives <text>, and leaves SIGUSR1
# waiting, once. No line of Python runs before it returns, so the signal handler
# runs at the next call that asks for one, such as `str()`.
@test "a signal that waits as purba takes a text gives its raise to the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  sites SIGUSR1
  cat >waits.py <<'PY'
import _thread
import signal
from collections import defaultdict
from functools import partial


def waits(text):
    sent = defaultdict(partial(_thread.interrupt_main, signal.SIGUSR1))
    return staticmethod(partial(f"{text}{{x.__class__.__name__}}".format_map, sent))
PY
  cat >test_waits.py <<'PY'
import warnings

from purba import raises, warns
from sites import arm
from waits import waits


class Shown:
    __repr__ = waits("Shown ")

    def __eq__(self, other):
        return False


class Warned(str):
    __repr__ = waits("Warned ")


class Raised(str):
    __repr__ = waits("Raised ")


class Old(DeprecationWarning):
    def __str__(self):
        return Warned("old")


class Late(DeprecationWarning):
    def __str__(self):
        Late.__str__ = waits("late ")
        return "late"


class Refused(Exception):
    def __str__(self):
        return Raised("no")


def heed(warning):
    warnings.warn(warning)


def refuse():
    raise Refused


def test_repr():
    shown = Shown()
    arm()
    assert shown == 1


def test_warns():
    arm()
    with warns(DeprecationWarning, match="new") as caught:
        heed(Old())
    assert str(caught.value) == "new"


def test_warning():
    n = 1
    arm()
    heed(Late())
    assert n == 1


def test_raises():
    arm()
    with raises(Refused, match="yes") as caught:
        refuse()
    assert str(caught.value) == "yes"
PY

  run -0 --separate-stderr interrupt test_waits.py 0 none

  local lines
  lines=$(grep '^test_waits\.py::\|^[0-9]\|cleanup' <<<"${output}")
  diff -u - <(printf '%s\n' "${lines}") <<'LINES'
test_waits.py::test_repr raised: TimeoutError: late
test_waits.py::test_warns failed
    the cleanup of the with at line 55 raised TimeoutError: late
test_waits.py::test_warning raised: TimeoutError: late
test_waits.py::test_raises raised: TimeoutError: late
4 cases: 1 failed, 3 raised
LINES
}

@test "a raise of the test's own signal handler as a warns looks for its module reaches the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  sites SIGUSR1
  cat >test_lazy.py <<'PY'
import sys
import types
import warnings

from purba import warns
from sites import arm, strike


class Lazy(types.ModuleType):
    def __getattribute__(self, name):
        if name == "__dict__":
            strike()
        return super().__getattribute__(name)


def put(modules):
    modules["site"] = Lazy("site")


def heed():
    warnings.warn("old", DeprecationWarning)
    warnings.warn("new", UserWarning)


def test_one():
    put(sys.modules)
    arm()
    with warns(DeprecationWarning) as caught:
        heed()
    assert str(caught.value) == "old"
PY

  run -0 --separate-stderr interrupt test_lazy.py 0 none

  [[ "${output}" == *'the cleanup of the with at line '*' raised TimeoutError: late'* ]]
}

@test "purba runs no __import__ of the test as it checks its hooks, or looks for its approx" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  cat >test_import.py <<'PY'
import builtins
import sys
from pathlib import Path

from purba import case

REAL = builtins.__import__


def swap(space):
    def asks(name, *rest, **more):
        at = sys._getframe(1).f_code
        if at is test_one.__code__ and name in {"purba", "threading"}:
            Path("../asked").touch()
        return REAL(name, *rest, **more)

    space["__import__"] = asks


def total(rows):
    return sum(rows)


def test_one(rows: list[int]) -> None:
    swap(vars(builtins))
    assert total(rows) == 1


one = case(test_one, rows=[1])
PY

  run -0 --separate-stderr interrupt test_import.py 0 none

  [[ "${output}" == $'test_import.py::test_one::one passed\n1 case: 1 passed' ]] || false
  [[ ! -e ../asked ]]
}

@test "purba knows the raise of a signal handler of each shape" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  sites SIGUSR1
  cat >test_shapes.py <<'PY'
import functools
import signal

from sites import Shown, arm


def late(said, signum, frame):
    raise TimeoutError(said)


def more(signum, frame, said="a default"):
    raise TimeoutError(said)


def named(signum, frame):
    signum = signal.Signals(signum).name
    raise TimeoutError(signum)


def deletes(signum, frame):
    del signum, frame
    raise TimeoutError("no argument")


class Late:
    def __call__(self, signum, frame):
        raise TimeoutError("an object")

    def method(self, signum, frame):
        raise TimeoutError("a method")


def test_object():
    shown = Shown()
    arm()
    signal.signal(signal.SIGUSR1, Late())
    assert shown == 1


def test_method():
    shown = Shown()
    arm()
    signal.signal(signal.SIGUSR1, Late().method)
    assert shown == 1


def test_partial():
    shown = Shown()
    arm()
    signal.signal(signal.SIGUSR1, functools.partial(late, "a partial"))
    assert shown == 1


def test_calls():
    shown = Shown()
    arm()
    signal.signal(signal.SIGUSR1, lambda signum, frame: late("a call", None, None))
    assert shown == 1


def test_more():
    shown = Shown()
    arm()
    signal.signal(signal.SIGUSR1, more)
    assert shown == 1


def test_named():
    shown = Shown()
    arm()
    signal.signal(signal.SIGUSR1, named)
    assert shown == 1


def test_deletes():
    shown = Shown()
    arm()
    signal.signal(signal.SIGUSR1, deletes)
    assert shown == 1
PY

  run -0 --separate-stderr interrupt test_shapes.py 0 none

  local lines
  lines=$(grep '^test_shapes\.py::\|^[0-9]' <<<"${output}")
  diff -u - <(printf '%s\n' "${lines}") <<'LINES'
test_shapes.py::test_object raised: TimeoutError: an object
test_shapes.py::test_method raised: TimeoutError: a method
test_shapes.py::test_partial raised: TimeoutError: a partial
test_shapes.py::test_calls raised: TimeoutError: a call
test_shapes.py::test_more raised: TimeoutError: a default
test_shapes.py::test_named raised: TimeoutError: SIGUSR1
test_shapes.py::test_deletes raised: TimeoutError: no argument
7 cases: 7 raised
LINES
}

@test "a repr that raises itself leaves its case failed, though its helper takes a frame" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  cat >test_own.py <<'PY'
import sys


def blame(frame):
    raise ValueError(frame.f_code.co_name)


def before(line, frame):
    raise ValueError(f"line {line}")


def after(frame, line):
    raise ValueError(f"after line {line}")


class Shown:
    def __init__(self, tell):
        self.tell = tell

    def __eq__(self, other):
        return False

    def __repr__(self):
        return self.tell()


def test_frame():
    shown = Shown(lambda: blame(sys._getframe()))
    assert shown == 1


def test_other_frame():
    shown = Shown(lambda: before(7, sys._getframe(1)))
    assert shown == 1


def test_frame_first():
    shown = Shown(lambda: after(sys._getframe(), 7))
    assert shown == 1
PY

  run -0 --separate-stderr interrupt test_own.py 0 none

  local lines
  lines=$(grep 'reading\|^[0-9]' <<<"${output}")
  diff -u - <(printf '%s\n' "${lines}") <<'LINES'
      reading   (repr raised ValueError: <lambda>)
      reading   (repr raised ValueError: line 7)
      reading   (repr raised ValueError: after line 7)
3 cases: 3 failed
LINES
}

@test "a raise of the tester's own code in each call of purba keeps the meaning that it has" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  cat >test_meaning.py <<'PY'
import signal
import sys


def logged(function):
    def wrapper(*args):
        return function(*args)

    return wrapper


def listed(function):
    def wrapper(*args):
        args = list(args)
        return function(*args)

    return wrapper


@logged
def blame(frame):
    raise ValueError(frame.f_code.co_name)


class Called:
    def __init__(self, asked):
        self.asked = asked

    def __call__(self):
        return 1

    def __getattr__(self, name):
        if name == self.asked:
            raise ValueError("closed")
        raise AttributeError(name)


class Rows(list):
    def __eq__(self, other):
        return False

    def __getitem__(self, index):
        raise ValueError("closed")


class Refused(Exception):
    def __str__(self):
        raise ValueError("closed")


class Shown:
    def __repr__(self):
        raise Refused


class Asked:
    @logged
    def __iter__(self):
        raise ValueError("closed")

    def __next__(self):
        raise StopIteration


class Listed(Asked):
    @listed
    def __iter__(self):
        raise ValueError("closed")


class Blamed:
    def __repr__(self):
        return blame(sys._getframe())


class Named(type):
    def __getattribute__(cls, name):
        if name == "__qualname__":
            raise ValueError("closed")
        return super().__getattribute__(name)


class Odd(Exception, metaclass=Named):
    pass


class Oddly:
    def __repr__(self):
        raise Odd("no")


def test_func():
    called = Called("__func__")
    got = called()
    assert got == 1


def test_code():
    called = Called("__code__")
    got = called()
    assert got == 1


def test_item():
    rows = Rows([1])
    assert rows == [1]


def test_message():
    shown = Shown()
    assert shown == 1


def test_name():
    shown = Oddly()
    assert shown == 1


def test_shared():
    asked = Asked()
    signal.signal(signal.SIGUSR1, logged(print))
    assert asked != 1


def test_listed():
    asked = Listed()
    signal.signal(signal.SIGUSR1, listed(print))
    assert asked != 1


def test_frame():
    shown = Blamed()
    signal.signal(signal.SIGUSR1, logged(print))
    assert shown == 1
PY

  run -0 --separate-stderr interrupt test_meaning.py 0 none

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_meaning.py::test_func passed
test_meaning.py::test_code passed
test_meaning.py::test_item failed
    assert rows == [1]
      expected  [1] (list)
      reading   [1] (Rows)
test_meaning.py::test_message failed
    assert shown == 1
      expected  1
      reading   (repr raised Refused: <exception str() failed>)
test_meaning.py::test_name failed
    assert shown == 1
      expected  1
      reading   (repr raised Odd: no)
test_meaning.py::test_shared passed
test_meaning.py::test_listed passed
test_meaning.py::test_frame failed
    assert shown == 1
      expected  1
      reading   (repr raised ValueError: __repr__)
8 cases: 4 passed, 4 failed
rerun 4 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a SystemExit that a repr raises ends the test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'class Shown:' '    def __eq__(self, other):' '        return False' \
    '    def __repr__(self):' '        raise SystemExit(3)' \
    'def test_one():' '    shown = Shown()' '    assert shown == 1' >test_exit.py

  run -0 --separate-stderr interrupt test_exit.py 0 none

  [[ "${output}" == *'test_exit.py::test_one raised: SystemExit: 3'* ]]
}

@test "a test that catches a raise inside a call of purba for a false expectation stays failed" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  sites SIGUSR1
  cat >test_caught.py <<'PY'
from contextlib import suppress

from purba import approx
from sites import Apart, Rows, Shown, arm


def test_repr():
    shown = Shown()
    n = 1
    arm()
    with suppress(TimeoutError):
        assert shown == 1
    assert n == 1


def test_approx():
    number = Apart(5.0)
    n = 1
    arm()
    with suppress(TimeoutError):
        assert number == approx(1.0, abs=0.1)
    assert n == 1


def test_iter():
    rows = Rows()
    n = 1
    arm()
    with suppress(TimeoutError):
        assert rows != 1
    assert n == 1
PY

  run -0 --separate-stderr interrupt test_caught.py 0 none

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_caught.py::test_repr failed
    assert shown == 1
test_caught.py::test_approx failed
    assert number == approx(1.0, abs=0.1)
test_caught.py::test_iter failed
    assert rows != 1
      raised TimeoutError: late
      raised in late() at sites.py:9
      the with at line 29 swallowed it
3 cases: 3 failed
rerun 3 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "purba runs no __eq__ of an object that took the place of its hook" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'import sys' 'from pathlib import Path' \
    'class Hook:' '    def __call__(self, args):' '        pass' \
    '    def __eq__(self, other):' '        Path("../asked").touch()' '        return True' \
    'def swap(space):' '    space["unraisablehook"] = Hook()' \
    'def test_one():' '    n = 1' '    swap(vars(sys))' '    assert n == 1' >test_hook.py

  run -0 --separate-stderr interrupt test_hook.py 0 none

  [[ "${output}" == *'test_hook.py::test_one project error: [hook-replaced]'* ]] || false
  [[ ! -e ../asked ]]
}

@test "purba shows the text that a repr gave, and runs no __str__ of it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  printf '%s\n' 'class Text(str):' '    def __str__(self):' '        return "other"' \
    'class Shown:' '    def __eq__(self, other):' '        return False' \
    '    def __repr__(self):' '        return Text("Shown()")' \
    'def test_one():' '    shown = Shown()' '    assert shown == 1' >test_text.py

  run -0 --separate-stderr interrupt test_text.py 0 none

  [[ "${output}" == *'reading   Shown()'* ]]
}

@test "a Ctrl-C leaves no temporary directory of the case that it stops" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  mkdir ../tmp
  printf '%s\n' 'import tempfile' 'import time' 'from pathlib import Path' \
    'def test_sleeps():' '    (Path(tempfile.gettempdir()) / "row").touch()' \
    '    Path("../marker").touch()' '    time.sleep(20)' '    assert 1 == 1' >test_sleep.py

  TMPDIR="${BATS_TEST_TMPDIR}/tmp" run -0 --separate-stderr interrupt test_sleep.py 0

  [[ "${output}" == 'test_sleep.py::test_sleeps interrupted'* ]] || false
  # This removes the folder only when it is empty.
  rmdir ../tmp
}

# CPython ignores a KeyboardInterrupt that lands in a callback of its own import.
@test "purba imports nothing while a test runs, so no interrupt is lost in an import" {
  cd "${BATS_TEST_TMPDIR:?set by bats}/run"
  cat >test_it.py <<'PYTHON'
import sys
from collections.abc import Iterator

IMPORTED: list[str] = []


def notes(event: str, args: tuple[object, ...]) -> None:
    if event == "import":
        IMPORTED.append(str(args[0]))


sys.addaudithook(notes)


def pears() -> Iterator[int]:
    yield 3


def count() -> int:
    return sum(pears())


def test_counts() -> None:
    IMPORTED.clear()
    count()
    assert IMPORTED == []
PYTHON

  run -0 purba

  [[ "${output}" == $'test_it.py::test_counts passed\n1 case: 1 passed' ]]
}

#   the decision:
# editorconfig-checker-disable-next-line
# docs/decisions/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md
#   the decision:
# editorconfig-checker-disable-next-line
# docs/decisions/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once.md
#   the decision:
# editorconfig-checker-disable-next-line
# docs/decisions/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md
#   the decision:  docs/decisions/a-case-that-takes-a-stock-runs-alone.md
#   the decision:
# docs/decisions/side-by-side-purba-charges-no-case-with-a-changed-file.md
#   the decision:  docs/decisions/cases-run-one-at-a-time-if-a-load-leaves-a-process-alive.md
#   the decision:  docs/decisions/cases-run-one-at-a-time-if-each-test-loads-the-module.md
#   the decision:  docs/decisions/purba-interrupts-each-case-that-still-runs-at-a-refused-write.md
#
# Each test runs `run`, a copy of the folder tests/cases_at_once. The cases log their start and
# their end beside it, and wait for each other there, so they pass only side by side.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0
load internal_error.sh
load terminal.sh

setup() {
  export HOME="${BATS_TEST_TMPDIR:?set by bats}/home"
  unset XDG_CONFIG_HOME
  cp -R "${BATS_TEST_DIRNAME}/cases_at_once" "${BATS_TEST_TMPDIR}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return
}

# bats removes the folder, and a test can lock one in it.
teardown() {
  chmod -R u+rwx "${BATS_TEST_TMPDIR}/run"
}

# Checks that the run printed the lines of stdin on stdout, and nothing on stderr.
screen_is() {
  diff -u - <(printf '%s\n' "${output}") || return 1
  [[ -z "${stderr}" ]]
}

# Whether exactly the pairs of cases on stdin ran at one time, each with its first name first.
met() {
  awk '{ name = substr($0, 2) }
    /^-/ { delete runs[name] }
    /^\+/ { for (other in runs) print (other < name ? other " " name : name " " other)
      runs[name] = 1 }' ../log.txt >../pairs || return 1
  LC_ALL=C sort -o ../pairs ../pairs || return 1
  diff -u - ../pairs
}

# Checks that `purba <argument>...` runs exactly <count> cases of test_count.py at once.
#
#   at_once <count> [<argument>...]
at_once() {
  local count=$1 most
  shift
  rm -f ../log.txt
  MEET="${count}" run -0 purba test_count.py "$@"
  most=$(awk '/^\+/ { now++ } /^-/ { now-- } now > most { most = now } END { print most }' \
    ../log.txt)
  [[ "${most}" == "${count}" ]]
}

# Makes the setting <setting> the only one of the project.
project() {
  printf '%s\n' '[tool.purba]' "$@" >pyproject.toml
}

# Checks that `<command>...` runs no test, and prints <line> alone on stderr.
#
#   refuses <line> <command>...
refuses() {
  local line=$1
  shift
  run -3 --separate-stderr "$@"
  diff -u - <(printf '%s\n' "${stderr}") <<<"${line}" || return 1
  [[ -z "${output}" ]]
}

# Runs `<purba> --cases-at-once 3 test_refused.py`, prints the first line of its stdout, and
# closes that half a second after the two cases that hang logged their start, once they sleep.
# `ignored` makes purba start with SIGINT ignored, as a shell starts a background job. The
# file `../took` holds the whole seconds from the close until purba ended, and `../at-exit`
# what the log held as it ended.
#
#   refused <purba> [ignored]
refused() {
  "${1%/*}/python" - "$@" <<'PY'
import signal, subprocess, sys, time
from pathlib import Path

purba, *ignored = sys.argv[1:]
run = subprocess.Popen(
    [purba, "--cases-at-once", "3", "test_refused.py"],
    stdout=subprocess.PIPE,
    preexec_fn=lambda: signal.signal(signal.SIGINT, signal.SIG_IGN if ignored else signal.SIG_DFL),
)
print(run.stdout.readline().decode(), end="")
log = Path("../log.txt")
deadline = time.monotonic() + 20
while not log.exists() or len(log.read_text().splitlines()) < 2:
    if time.monotonic() > deadline:
        run.kill()
        sys.exit("the two cases that hang never ran")
    time.sleep(0.01)
time.sleep(0.5)
run.stdout.close()
Path("../closed").touch()
start = time.monotonic()
code = run.wait(60)
Path("../at-exit").write_text("".join(sorted(log.read_text().splitlines(keepends=True))))
Path("../took").write_text(str(int(time.monotonic() - start)))
sys.exit(code)
PY
}

# Whether each case that hung had ended its cleanup as purba ended, and no later test started.
both_cleaned_up() {
  diff -u - ../at-exit < <(printf '%s\n' '+hangs' '+hangs too' '-hangs' '-hangs too')
}

# Runs `purba <argument>...`, and keeps its stdout in a file that a case can read.
to_a_file() {
  local code=0
  purba "$@" >../screen || code=$?
  cat ../screen
  return "${code}"
}

# Runs the given tests of test_files.py, two at once or AT_ONCE. The lines of the module must be
# those of stdin, each after `test_files.py project error: `. There, `{f}` stands for the name of
# the check, and `{1}` for what to do once the files are as they were.
#
#   module_says <test>...
module_says() {
  local query
  sed -e 's/{f}/[file-changed-in-tree]/' \
    -e 's/{1}/then run with --cases-at-once 1 to see which/' >../wanted || return 1
  printf -v query 'test_files.py::%s | ' "$@"
  run -4 --separate-stderr to_a_file --cases-at-once "${AT_ONCE:-2}" "${query% | }"
  [[ -z "${stderr}" ]] || return 1
  sed -n 's/^test_files.py project error: //p' <<<"${output}" >../said || return 1
  diff -u ../wanted ../said
}

@test "a run with no count runs one case at a time, and each level that sets a count runs more" {
  at_once 1
  PURBA_CASES_AT_ONCE=2 at_once 2
  project 'cases-at-once = 3'
  at_once 3
  PURBA_CASES_AT_ONCE='' at_once 3
  PURBA_CASES_AT_ONCE=2 at_once 2
  PURBA_CASES_AT_ONCE=2 at_once 4 --cases-at-once=4
  PURBA_CASES_AT_ONCE=2 at_once 1 --cases-at-once 1
}

@test "the lines keep the order of the tests, and the next test starts as a case ends" {
  run -1 --separate-stderr purba --cases-at-once 2 test_order.py

  screen_is <<'LINES'
test_order.py::test_first failed
    assert got == 2
      expected  2
      reading   1
    wrote:
      the first one, as it starts
      the first one, once the last one ran
test_order.py::test_second failed
    assert got == 2
      expected  2
      reading   1
    assert got == 3
      expected  3
      reading   1
    wrote:
      the second one
test_order.py::test_last passed
3 cases: 1 passed, 2 failed
rerun 2 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a test starts as a case ends, however far it stands behind a case that still runs" {
  run -0 --separate-stderr purba --cases-at-once 2 test_far_ahead.py

  grep -Fxq '12 cases: 12 passed' <<<"${output}"
}

@test "side by side, each line that a case gives stands where a run of one at a time prints it" {
  local at_1
  run -1 --separate-stderr purba test_beside_lines.py
  at_1=$(sed -E 's/pid [0-9]+/pid N/' <<<"${output}")
  grep -Fxq '7 cases: 4 passed, 2 failed, 1 raised; 2 project errors' <<<"${at_1}"
  rm ../log.txt

  WAITS=yes run -1 --separate-stderr purba --cases-at-once 4 test_beside_lines.py

  output=$(sed -E 's/pid [0-9]+/pid N/' <<<"${output}")
  screen_is <<<"${at_1}"
}

@test "the modules go in turn, and each has room for its own cases" {
  run -0 --separate-stderr purba --cases-at-once 3 'test_module_one.py | test_module_two.py'

  met <<'PAIRS'
a b
a c
b c
PAIRS
}

@test "a count far above the number of the tests runs them all at once" {
  ulimit -n 128

  at_once 4 --cases-at-once 1000
}

@test "under a pdb that starts before purba, and watches, the cases run one at a time" {
  local purba
  purba=$(command -v purba)

  # The condition of the breakpoint is false, so pdb watches and never stops.
  MEET=1 run -0 typing q env PYTHONPATH=. "${purba%/*}/python" -m pdb \
    -c 'break test_count.py:12, False' -c continue "${purba}" --cases-at-once 4 test_count.py

  grep -Fxq '4 cases: 4 passed' <<<"${output}"
  met </dev/null
  rm ../log.txt

  # With no breakpoint, pdb stops watching at its first continue.
  MEET=4 run -0 typing q env PYTHONPATH=. "${purba%/*}/python" -m pdb \
    -c continue "${purba}" --cases-at-once 4 test_count.py

  grep -Fxq '4 cases: 4 passed' <<<"${output}"
}

@test "a case that takes a stock or suppresses file-changed-in-tree runs alone" {
  run -0 --separate-stderr purba --cases-at-once 4 test_alone.py

  screen_is <<LINES
test_alone.py::test_pair_1_a passed
test_alone.py::test_pair_1_b passed
test_alone.py::test_checkpoints passed
test_alone.py::test_pair_2_a passed
test_alone.py::test_pair_2_b passed
test_alone.py::test_samples passed
test_alone.py::test_plain_1 passed
test_alone.py::test_shared passed
test_alone.py::test_plain_2 passed
test_alone.py::test_of_a_stock passed
test_alone.py::test_plain_3 passed
test_alone.py::test_of_a_fixture passed
test_alone.py::test_plain_4 passed
test_alone.py::test_suppressed passed
    ⚠ suppressed [file-changed-in-tree] the case made made.txt: delete it, then write \
it in a temporary directory
      reason: a later run reads the file
test_alone.py::test_pair_3_a passed
test_alone.py::test_cased::plain_value passed
test_alone.py::test_cased::stock_value passed
test_alone.py::test_cased::nested_value passed
test_alone.py::test_plain_5 passed
19 cases: 19 passed; 1 suppressed
LINES
  met <<'PAIRS'
1a 1b
2a 2b
3a 3b
PAIRS
  # purba plans the cases with no call of a fixture, so only the case itself called it.
  run -0 grep -cx plain ../log.txt
  [[ "${output}" == 1 ]]
}

@test "a case whose inputs purba refuses gives the same lines side by side, and stops no other" {
  local at_1
  run -4 --separate-stderr purba test_refused_inputs.py
  at_1=${output}
  grep -Fxq '4 cases: 2 passed, 2 blocked; 2 project errors' <<<"${at_1}"

  run -4 --separate-stderr purba --cases-at-once 4 test_refused_inputs.py

  screen_is <<<"${at_1}"
}

@test "a suppression of file-changed-in-tree for a module runs each of its cases alone" {
  run -0 --separate-stderr purba --cases-at-once 2 test_suppressed_module.py

  grep -Fxq '2 cases: 2 passed; 2 suppressed' <<<"${output}"
  met </dev/null
}

@test "each set of cases has its line below it, and a case alone answers for its own file" {
  local at_1='then run with --cases-at-once 1 to see which'
  run -4 --separate-stderr purba --cases-at-once 2 test_tree.py

  met <<'PAIRS'
beside again writes again
beside writes
PAIRS
  screen_is <<LINES
test_tree.py::test_writes passed
test_tree.py::test_beside passed
test_tree.py project error: [file-changed-in-tree] written.txt was made while test_writes, \
test_beside ran: delete it, ${at_1} test made it
test_tree.py::test_alone passed
test_tree.py::test_writes_alone passed
test_tree.py::test_writes_alone project error: [file-changed-in-tree] the case made alone.txt: \
delete it, then write it in a temporary directory
    the case took Name
test_tree.py::test_writes_between passed
test_tree.py::test_writes_between project error: [file-changed-in-tree] the case made \
between.txt: delete it, then write it in a temporary directory
test_tree.py::test_alone_again passed
test_tree.py::test_writes_again passed
test_tree.py::test_beside_again passed
test_tree.py project error: [file-changed-in-tree] written.txt changed while test_writes_again, \
test_beside_again ran: put it back, ${at_1} test changed it
8 cases: 8 passed; 4 project errors
rerun 4 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a file that is made, changed or removed side by side is an error of the module" {
  touch kept.txt gone.txt

  module_says test_beside test_one_of_each <<'LINES'
{f} gone.txt was removed: put it back, {1} test removed it
{f} kept.txt changed while test_beside, test_one_of_each ran: put it back, {1} test changed it
{f} made.txt was made while test_beside, test_one_of_each ran: delete it, {1} test made it
LINES
  run -0 grep -E '^test_files.py::|cases:' <<<"${output}"
  screen_is <<'LINES'
test_files.py::test_beside passed
test_files.py::test_one_of_each passed
2 cases: 2 passed; 3 project errors
LINES
}

@test "the files of one folder share a line, which names three of them" {
  mkdir shelf
  touch shelf/{a,b,c}

  module_says test_beside test_several <<LINES
{f} shelf/a, shelf/b, shelf/c changed while test_beside, test_several ran: \
put the files back, {1} tests changed them
{f} a.txt, b.txt, c.txt and 1 more were made while test_beside, test_several ran: \
delete the files, {1} tests made them
LINES
  grep -Fxq '2 cases: 2 passed; 2 project errors' <<<"${output}"
}

@test "a folder that the cases made or removed whole shares one line with the folders in it" {
  mkdir -p shelf/in full/in empty
  touch {shelf,full}/{a,in/b}

  module_says test_beside test_whole_folders <<LINES
{f} full/a, full/in/b were removed: put the files back, {1} tests removed them
{f} shelf/a, shelf/in/b were removed: put the files back, {1} tests removed them
{f} empty/a, empty/in/b were made while test_beside, test_whole_folders ran: \
delete the files, {1} tests made them
{f} site/about/index, site/about/team/index, site/index and 1 more in site/ were made while \
test_beside, test_whole_folders ran: delete the files, {1} tests made them
LINES
}

@test "a file and a folder that take the place of each other keep the lines of both" {
  mkdir -p shelf/in
  touch kept.txt plain shelf/{a,in/b}

  module_says test_beside test_swaps <<LINES
{f} kept.txt, plain were removed: put the files back, {1} tests removed them
{f} shelf/a, shelf/in/b were removed: put the files back, {1} tests removed them
{f} kept.txt/a, kept.txt/in/b were made while test_beside, test_swaps ran: \
delete the files, {1} tests made them
{f} shelf was made while test_beside, test_swaps ran: delete it, {1} test made it
LINES
}

@test "each folder that keeps a file, or had one, has a line of its own" {
  mkdir -p box/a box/b shelf/in
  touch box/a/old box/b/old shelf/a shelf/b shelf/in/c shelf/in/d

  module_says test_beside test_parts_of_folders <<LINES
{f} box/a/old changed while test_beside, test_parts_of_folders ran: \
put it back, {1} test changed it
{f} box/b/old changed while test_beside, test_parts_of_folders ran: \
put it back, {1} test changed it
{f} shelf/a was removed: put it back, {1} test removed it
{f} shelf/in/c, shelf/in/d were removed: put the files back, {1} tests removed them
{f} box/a/new was made while test_beside, test_parts_of_folders ran: delete it, {1} test made it
{f} box/b/new was made while test_beside, test_parts_of_folders ran: delete it, {1} test made it
LINES
}

@test "the line of a made file names the cases that ran as it was made, and not a later writer" {
  module_says test_beside test_makes_the_log test_adds_to_the_log <<'LINES'
{f} shop.log was made while test_beside, test_makes_the_log ran: delete it, {1} test made it
LINES
}

@test "a line names each case that ran as one of its files was made, in the order of the tests" {
  AT_ONCE=4 module_says test_waits test_makes_a test_makes_b <<LINES
{f} shop/a, shop/b were made while test_waits::one, test_waits::two, test_waits::three, \
test_makes_a, test_makes_b ran: delete the files, {1} tests made them
LINES
}

@test "the line names no case that ended before the file changed, and keeps its form for one" {
  touch kept.txt

  module_says test_ends test_ends_too test_changes_last <<'LINES'
{f} kept.txt changed while test_changes_last ran: put it back, {1} test changed it
{f} made.txt was made while test_changes_last ran: delete it, {1} test made it
LINES
}

@test "the line of a file that a case writes in a replay too names that case" {
  touch rows.txt

  module_says test_beside_a_replay test_writes_in_a_replay <<LINES
{f} rows.txt changed while test_beside_a_replay, test_writes_in_a_replay ran: \
put it back, {1} test changed it
{f} made.txt was made while test_beside_a_replay, test_writes_in_a_replay ran: \
delete it, {1} test made it
LINES
  grep -Fxq '2 cases: 2 passed; 2 project errors' <<<"${output}"
}

@test "a file in a folder that a case locks, or makes a virtual environment, gets no line" {
  mkdir vault environment
  touch vault/a environment/a

  module_says test_beside test_locks <<'LINES'
{f} made.txt was made while test_beside, test_locks ran: delete it, {1} test made it
LINES
}

@test "a child process and a database make files of the line, and a file that is gone does not" {
  module_says test_beside test_writes_from_afar test_removes <<LINES
{f} child.txt, shop.db were made while test_beside, test_writes_from_afar ran: \
delete the files, {1} tests made them
LINES
}

@test "a file made before the run, and moved in by a case, names the cases that ran then" {
  touch ../ready.txt

  module_says test_beside test_moves_in <<'LINES'
{f} ready.txt was made while test_beside, test_moves_in ran: delete it, {1} test made it
LINES
}

@test "the line of a link names the cases that ran as the link was made" {
  touch ../ready.txt

  module_says test_beside test_links <<'LINES'
{f} link.txt was made while test_beside, test_links ran: delete it, {1} test made it
LINES
}

@test "a file with an old time that a case set names the cases that ran then" {
  touch kept.txt
  touch -t 200001010000 ../old.txt

  module_says test_beside test_sets_old_times <<'LINES'
{f} kept.txt changed while test_beside, test_sets_old_times ran: put it back, {1} test changed it
{f} copied.txt was made while test_beside, test_sets_old_times ran: delete it, {1} test made it
LINES
}

@test "the line of a changed file names a case of a test as purba prints it" {
  module_says test_beside test_label::mug <<'LINES'
{f} mug.txt was made while test_beside, test_label::mug ran: delete it, {1} test made it
LINES
}

@test "the line of a changed file prints before the line of a module's process that died" {
  module_says test_beside test_kills test_never_starts <<'LINES'
{f} made.txt was made while test_beside, test_kills ran: delete it, {1} test made it
the module's process died by SIGKILL
LINES
}

@test "a line names no case that the end of the module's process kept from starting" {
  mkdir ../tmp

  TMPDIR="${BATS_TEST_TMPDIR}/tmp" \
    module_says test_ends_at_a_sign test_kills_before_a_start test_never_starts <<'LINES'
{f} made.txt was made while test_kills_before_a_start ran: delete it, {1} test made it
LINES
}

@test "the cases of a module that each test loads run one at a time" {
  run -1 --separate-stderr purba --cases-at-once 2 test_loads_thread.py

  grep -Fxq '2 cases: 1 passed, 1 failed' <<<"${output}"
  # The second run of the first one is its replay.
  diff -u - ../log.txt < <(printf '%s\n' +one -one +one -one +two -two)

  rm ../log.txt
  run -0 --separate-stderr purba --cases-at-once 2 test_loads_loop.py
  diff -u - ../log.txt < <(printf '%s\n' +one -one +two -two)
}

@test "the cases of a module whose load leaves a process alive run one at a time" {
  run -0 purba --cases-at-once 2 test_loads_process.py

  grep -Fxq '2 cases: 2 passed; 2 suppressed' <<<"${output}"
  diff -u - ../log.txt < <(printf '%s\n' +one -one +two -two)
}

@test "when the module's process dies, a case that runs keeps its outcome, and no test starts" {
  run -1 --separate-stderr purba --cases-at-once 2 test_zygote.py

  screen_is <<'LINES'
test_zygote.py::test_kills passed
test_zygote.py::test_runs_on failed
    assert got == 2
      expected  2
      reading   1
test_zygote.py project error: the module's process died by SIGKILL
test_zygote.py::test_never_starts blocked: the module's process died by SIGKILL
3 cases: 1 passed, 1 failed, 1 blocked; 1 project error
rerun 1 failed, 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  run -1 grep -q never ../log.txt
}

@test "a count that needs more file descriptors than purba may open stops the module" {
  # Each case lives until the one past the limit has to start.
  {
    printf 'import time\n'
    printf 'def test_%d():\n    time.sleep(2)\n    assert 1 == 1\n' {1..60}
  } >test_many.py
  ulimit -n 128

  run -4 --separate-stderr purba --cases-at-once 60 test_many.py

  local error='purba cannot fork: Too many open files (os error 24)'
  [[ "${lines[0]}" == "test_many.py project error: ${error}" ]] || false
  grep -Fxq '60 cases: 60 blocked; 1 project error' <<<"${output}"
}

@test "a refused write interrupts each case that runs, starts no test, and purba exits 3" {
  local purba
  purba=$(command -v purba)

  run -3 --separate-stderr refused "${purba}"

  [[ "${output}" == 'test_refused.py::test_first passed' ]] || false
  grep -Fq 'purba: invocation error: cannot write to stdout: ' <<<"${stderr}"
  both_cleaned_up
  (($(<../took) < 10))
}

@test "a refused write interrupts each case of a run that ignores SIGINT" {
  local purba
  purba=$(command -v purba)

  run -3 --separate-stderr refused "${purba}" ignored

  both_cleaned_up
  (($(<../took) < 10))
}

@test "a refused write interrupts each case, and purba exits 125 after an internal error" {
  local fault_purba="${FAULT_PURBA:?set by mise run test:wheel and the wheel job}"

  PURBA_FAULT=assert run -125 --separate-stderr refused "${fault_purba}"

  local expected last
  expected=$(report_lines "${fault_purba}")
  last=$(tail -n 2 <<<"${stderr}")
  diff -u - <(printf '%s\n' "${last}") <<<"${expected}"
  both_cleaned_up
}

@test "an interrupted run names the typed --cases-at-once in its rerun line" {
  HOW=itself run -143 --separate-stderr purba --cases-at-once 3 test_signals.py

  local last
  last=$(tail -n 3 <<<"${output}")
  diff -u - <(printf '%s\n' "${last}") <<'LINES'
4 cases: 3 interrupted, 1 unreached
rerun: purba test_signals.py --cases-at-once 3 --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a wrong count on the command line or in the environment is an invocation error" {
  local error='purba: invocation error:' must='must be a whole number of 1 or more' wrong
  local one='to run one case at a time, or 4 to run 4 at once'

  for wrong in 0 2.5 -3 4x '٤' 99999999999999999999; do
    refuses "${error} --cases-at-once ${must}, not ${wrong}: pass --cases-at-once 1 ${one}" \
      purba --cases-at-once "${wrong}"
    refuses "${error} PURBA_CASES_AT_ONCE ${must}, not ${wrong}: set PURBA_CASES_AT_ONCE=1 ${one}" \
      env PURBA_CASES_AT_ONCE="${wrong}" purba
  done
  refuses "${error} --cases-at-once ${must}: pass --cases-at-once 1 ${one}" purba --cases-at-once
  local auto='not auto: purba has no "auto"'
  refuses "${error} --cases-at-once ${must}, ${auto}; pass --cases-at-once 4" \
    purba --cases-at-once auto
  refuses "${error} PURBA_CASES_AT_ONCE ${must}, ${auto}; set PURBA_CASES_AT_ONCE=4" \
    env PURBA_CASES_AT_ONCE=auto purba

  run -3 --separate-stderr purba --cases-at-once 1 --cases-at-once 1
  [[ "${stderr}" == "${error} usage: purba "* ]]
}

@test "a wrong count in the project's file is a project error, and no test runs" {
  local must='must be a whole number of 1 or more' wrong shown
  local one='write cases-at-once = 1 to run one case at a time, or 4 to run 4 at once'

  while read -r wrong shown; do
    project "cases-at-once = ${wrong}"
    run -4 --separate-stderr purba
    screen_is <<LINES
pyproject.toml project error: cases-at-once under [tool.purba] ${must}, not ${shown//_/ }: ${one}
0 cases; 1 project error
LINES
  done <<'VALUES'
0 0
-3 -3
2.5 2.5
"4" "4"
true a_boolean
[4] a_list
VALUES

  project 'cases-at-once = "auto"'
  run -4 --separate-stderr purba
  screen_is <<LINES
pyproject.toml project error: cases-at-once under [tool.purba] ${must}, not "auto": \
purba has no "auto"; write cases-at-once = 4
0 cases; 1 project error
LINES
}

@test "a count in the user's file is a project error, since it can change an outcome" {
  mkdir -p "${HOME}/.config/purba"
  printf 'cases-at-once = 4\n' >"${HOME}/.config/purba/purba.toml"

  run -4 --separate-stderr purba

  screen_is <<LINES
~/.config/purba/purba.toml project error: cases-at-once can change an outcome, so this file may \
not set it: move it to [tool.purba] of pyproject.toml, or pass --cases-at-once
0 cases; 1 project error
LINES
}

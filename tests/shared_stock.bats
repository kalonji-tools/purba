#   the decision:  docs/decisions/the-cases-of-a-run-can-share-one-stock.md
#
# A stock that the cases of a run share, in the modules of tests/shared_stock. Each test
# runs a copy of that folder. A stock writes its files and the log of its calls beside the
# copy, since purba charges a case with a file that it writes in the folder of the run.
# Each case matches the exit code and the whole stdout and stderr.
#
# A change that lands late lands once a later test lets it, so no case but that of
# test_plants_slowly waits for a clock. purba still watches the run of the earlier test alone
# for as long as the change took to show.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

setup() {
  cp -R "${BATS_TEST_DIRNAME}/shared_stock" "${BATS_TEST_TMPDIR:?set by bats}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return
}

# Whether `output` is the text on stdin, and then the two lines that end a run with errors
# under the seed of the suite. `stderr` must be empty.
#
#   screen_is <counts of the line of the rerun>
screen_is() {
  local screen
  screen=$(</dev/stdin)
  diff -u - <(printf '%s\n' "${output:?set by run}") <<LINES || return 1
${screen}
rerun $1: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

# Whether the log of the calls holds the lines given, and no other.
log_is() {
  diff -u - ../log.txt < <(printf '%s\n' "$@")
}

# Runs the tests of test_late.py named, and then its `test_reads`, which takes a new start.
late() {
  local query='test_late.py::test_reads' name
  for name in "$@"; do
    query+=" | test_late.py::${name}"
  done
  # An earlier run of the same test lets its row land.
  rm -f ../land-*
  run -4 --separate-stderr purba "${query}"
}

# Whether a process with each pid of the file ends within 5 seconds.
ended() {
  local pid tries
  for pid in $(<"$1"); do
    for ((tries = 0; tries < 250; tries++)); do
      kill -0 "${pid}" 2>/dev/null || continue 2
      sleep 0.02
    done
    echo "the process ${pid} still lives" >&2
    return 1
  done
}

@test "the cases of two modules, and a replay, share one start, and the run ends with its stop" {
  run -0 --separate-stderr purba 'test_first.py | test_second.py'

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_first.py::test_one passed
test_first.py::test_plain passed
test_first.py::test_two passed
test_second.py::test_three passed
test_second.py::test_four passed
5 cases: 5 passed
LINES
  [[ -z "${stderr}" ]] || false
  # The second line of test_four is that of its replay.
  log_is Web.start test_one test_plain test_two test_three test_four test_four Web.stop
}

@test "a run whose cases take no shared stock starts none" {
  run -0 --separate-stderr purba test_first.py::test_plain

  log_is test_plain
}

@test "a shared stock lives in a process of its own, and each case gets a copy of its value" {
  run -0 --separate-stderr purba test_apart.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_apart.py::test_server passed
test_apart.py::test_process passed
test_apart.py::test_copy passed
test_apart.py::test_environment passed
4 cases: 4 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a shared stock on another starts after it, stops before it, and starts anew with it" {
  run -4 --separate-stderr purba \
    'test_two_stocks.py & !test_two_stocks.py::test_adds_to_both'

  screen_is '1 project error' <<LINES
test_two_stocks.py::test_both passed
test_two_stocks.py::test_adds passed
test_two_stocks.py::test_adds project error: [stock-left-changed] Web after the case: give \
test_adds a stock of its own on Web, which undoes the change
    expected  ''
    reading   'x'
test_two_stocks.py::test_shop passed
3 cases: 3 passed; 1 project error
LINES
  # purba runs test_adds again on a new start of Web. It stops each stock that this run took,
  # Kept too, since what the run does late would else charge the next test.
  log_is Web.start 'Shop.start on rows.txt' Kept.start Shop.stop Web.stop \
    Web.start Web.stop Kept.stop \
    Web.start 'Shop.start on rows.txt' Kept.start Kept.stop Shop.stop Web.stop
}

@test "a change that two shared stocks read gets a line for each, the upper one first" {
  run -4 --separate-stderr purba test_two_stocks.py::test_adds_to_both

  local way='a stock of its own on @, which undoes the change'
  screen_is '2 project errors' <<LINES
test_two_stocks.py::test_adds_to_both passed
test_two_stocks.py::test_adds_to_both project error: [stock-left-changed] Counts after the case: \
give test_adds_to_both ${way/@/Counts}
    expected  0
    reading   1
test_two_stocks.py::test_adds_to_both project error: [stock-left-changed] Web after the case: give \
test_adds_to_both ${way/@/Web}
    expected  ''
    reading   'x'
1 case: 1 passed; 2 project errors
LINES
}

@test "a test that changes a shared stock is named, and the next test takes a new start" {
  run -1 --separate-stderr purba test_changes.py

  local way='after the case: give @ a stock of its own on Web, which undoes the change'
  screen_is '1 failed, 1 blocked, 3 project errors' <<LINES
test_changes.py::test_quiet passed
test_changes.py::test_adds passed
test_changes.py::test_adds project error: [stock-left-changed] Web ${way/@/test_adds}
    expected  ''
    reading   'x'
test_changes.py::test_undoes passed
test_changes.py::test_keeps passed
test_changes.py::test_keeps project error: [stock-left-changed] Idle after restore at stocks.py:95
    expected  ''
    reading   'x'
test_changes.py::test_keeps_later blocked: test_changes.py::test_keeps left Idle changed
test_changes.py::test_fails failed
    assert got == "xx"
      expected  'xx'
      reading   'x'
test_changes.py::test_fails project error: [stock-left-changed] Web ${way/@/test_fails}
    expected  ''
    reading   'x'
test_changes.py::test_reads passed
7 cases: 5 passed, 1 failed, 1 blocked; 3 project errors
LINES
  # The second start is that of the run of test_adds alone. No earlier test took the start
  # of test_fails, so purba does not run that one again.
  log_is Web.start Web.stop Web.start Web.stop Web.start Web.stop Web.start Web.stop \
    Web.start Web.stop
}

@test "a test takes a shared stock through a fixture or a case, and the line names the case" {
  run -4 --separate-stderr purba test_reach.py

  screen_is '1 project error' <<LINES
test_reach.py::test_through_a_fixture passed
test_reach.py::test_given::picked passed
test_reach.py::test_given::picked project error: [stock-left-changed] Web after the case: give \
test_given::picked a stock of its own on Web, which undoes the change
    expected  ''
    reading   'x'
2 cases: 2 passed; 1 project error
LINES
  # The second start is that of the run of test_given::picked alone.
  log_is Web.start Web.stop Web.start Web.stop
}

@test "a module that each test loads itself takes a shared stock, and a run of one alone too" {
  run -4 --separate-stderr purba test_loads.py

  screen_is '1 project error' <<LINES
test_loads.py::test_quiet passed
test_loads.py::test_adds passed
test_loads.py::test_adds project error: [stock-left-changed] Web after the case: give test_adds a \
stock of its own on Web, which undoes the change
    expected  ''
    reading   'x'
test_loads.py::test_reads passed
3 cases: 3 passed; 1 project error
LINES
  log_is Web.start Web.stop Web.start Web.stop Web.start Web.stop
}

# Writes a module own.py with a stock Same, and a test of it, in each of the folders `one` and
# `two`. The stock gives the name of its folder.
@test "two shared stocks of one name are two, in two files or in two classes of one file" {
  local name
  for name in one two; do
    mkdir "${name}"
    printf '%s\n' 'from purba import Fingerprints, Shared' '' '' \
      'class Same(Shared[str], Fingerprints[str]):' '    def start(self) -> str:' \
      "        return '${name}'" '' '    def stop(self, value: str, /) -> None:' '        pass' \
      '' '    def fingerprint(self, value: str, /) -> object:' '        return 0' \
      >"${name}/own.py"
    printf '%s\n' 'from own import Same' 'from purba import use' '' '' \
      'def test_own(value: str = use(Same)) -> None:' '    got = value' \
      "    assert got == '${name}'" >"${name}/test_own.py"
  done

  run -0 --separate-stderr purba 'one/test_own.py | two/test_own.py | test_keys.py'

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
one/test_own.py::test_own passed
test_keys.py::test_one passed
test_keys.py::test_two passed
two/test_own.py::test_own passed
4 cases: 4 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a shared stock whose file goes by two module names is one stock" {
  mkdir pack
  ln -s ../stocks.py pack/stocks.py
  printf '%s\n' 'from pathlib import Path' 'from pack.stocks import Web' 'from purba import use' \
    '' '' 'def test_one(rows: Path = use(Web)) -> None:' '    got = rows.read_text()' \
    "    assert got == ''" >test_zpack.py

  run -0 --separate-stderr purba 'test_first.py::test_one | test_zpack.py'

  log_is Web.start test_one Web.stop
}

@test "a late change names the earlier test, when a run of that test alone changes the stock too" {
  late test_plants test_lands test_plants_again test_lands_again

  local late='[stock-left-changed] Web after the case, late: test_late.py'
  screen_is '2 project errors' <<LINES
test_late.py::test_plants passed
test_late.py::test_lands passed
test_late.py::test_plants project error: ${late}::test_lands alone leaves it as it was: let \
test_plants wait for the change
    expected  ''
    reading   'x'
test_late.py::test_plants_again passed
test_late.py::test_lands_again passed
test_late.py::test_plants_again project error: ${late}::test_lands_again alone leaves it as it \
was: let test_plants_again wait for the change
    expected  ''
    reading   'x'
test_late.py::test_reads passed
5 cases: 5 passed; 2 project errors
LINES
}

@test "purba watches a run of the earlier test alone for as long as its change took to show" {
  # Web starts slowly in that run, and the test runs slowly. Neither time counts.
  late test_plants_slowly test_sleeps

  screen_is '1 project error' <<LINES
test_late.py::test_plants_slowly passed
test_late.py::test_sleeps passed
test_late.py::test_plants_slowly project error: [stock-left-changed] Web after the case, late: \
test_late.py::test_sleeps alone leaves it as it was: let test_plants_slowly wait for the change
    expected  ''
    reading   'x'
test_late.py::test_reads passed
3 cases: 3 passed; 1 project error
LINES
}

@test "a test that ends a shared stock late is named, and not the test that ran" {
  late test_plants_the_end test_lands_the_end

  screen_is '1 project error' <<LINES
test_late.py::test_plants_the_end passed
test_late.py::test_lands_the_end passed
test_late.py::test_plants_the_end project error: Web: its process exited 3 before its fingerprint \
after the case, late: test_late.py::test_lands_the_end alone leaves it as it was: look in \
test_plants_the_end for what ends Web
test_late.py::test_reads passed
3 cases: 3 passed; 1 project error
LINES
}

@test "a late change that lands between two tests names the one before" {
  late test_plants test_lands_with_no_stock

  screen_is '1 project error' <<LINES
test_late.py::test_plants passed
test_late.py::test_lands_with_no_stock passed
test_late.py::test_reads passed
test_late.py::test_plants project error: [stock-left-changed] Web before the next case that takes \
it: let test_plants wait for the change
    expected  ''
    reading   'x'
3 cases: 3 passed; 1 project error
LINES
}

@test "a late change that no run of one test alone repeats is a line of the module" {
  late test_plants test_quick test_lands

  screen_is '1 project error' <<LINES
test_late.py::test_plants passed
test_late.py::test_quick passed
test_late.py::test_lands passed
test_late.py project error: [stock-left-changed] Web after test_late.py::test_lands, which alone \
leaves it as it was: an earlier test changed it late
    expected  ''
    reading   'x'
test_late.py::test_reads passed
4 cases: 4 passed; 1 project error
LINES
  # A start for the three tests, one for the run of test_lands alone, one for that of
  # test_quick, and one for test_reads: no test takes a start that such a run used.
  log_is Web.start Web.stop Web.start Web.stop Web.start Web.stop Web.start Web.stop

  rm ../log.txt
  late test_plants test_quick test_lands_with_no_stock

  screen_is '1 project error' <<LINES
test_late.py::test_plants passed
test_late.py::test_quick passed
test_late.py::test_lands_with_no_stock passed
test_late.py::test_reads passed
test_late.py project error: [stock-left-changed] Web before the next case that takes it: an \
earlier test changed it late
    expected  ''
    reading   'x'
4 cases: 4 passed; 1 project error
LINES
  log_is Web.start Web.stop Web.start Web.stop Web.start Web.stop
}

@test "a late change of a test of an earlier module is a line of the module that it shows in" {
  run -4 --separate-stderr purba 'test_late.py::test_plants | test_late_elsewhere.py::test_lands
    | test_late_elsewhere.py::test_reads'

  screen_is '1 project error' <<LINES
test_late.py::test_plants passed
test_late_elsewhere.py::test_lands passed
test_late_elsewhere.py project error: [stock-left-changed] Web after \
test_late_elsewhere.py::test_lands, which alone leaves it as it was: an earlier test changed it \
late
    expected  ''
    reading   'x'
test_late_elsewhere.py::test_reads passed
3 cases: 3 passed; 1 project error
LINES
}

@test "a run alone that never takes the stock names no other test, and the line says what to do" {
  run -4 --separate-stderr purba test_no_rerun.py

  screen_is '1 project error' <<LINES
test_no_rerun.py::test_takes passed
test_no_rerun.py::test_adds passed
test_no_rerun.py::test_adds project error: [stock-left-changed] Web after the case: run test_adds \
alone to see whether it changes Web
    expected  ''
    reading   'x'
test_no_rerun.py::test_reads passed
3 cases: 3 passed; 1 project error
LINES
}

@test "a new start that differs or fails blocks each later test, and the line says what to repair" {
  run -4 --separate-stderr purba test_cannot_judge.py

  local differs='a new start of Kept gives another fingerprint'
  local raised="Once.start raised FileExistsError: [Errno 17] File exists: '../once.txt'"
  screen_is '2 blocked, 3 project errors' <<LINES
test_cannot_judge.py::test_kept passed
test_cannot_judge.py::test_kept_adds passed
test_cannot_judge.py::test_kept_adds project error: [stock-left-changed] Kept after the case, and \
${differs}: let stop remove what start reads
    expected  ''
    reading   'x'
test_cannot_judge.py::test_kept_reads blocked: test_cannot_judge.py::test_kept_adds left Kept \
changed, and ${differs}: expected '', reading 'x': let stop remove what start reads
test_cannot_judge.py::test_once passed
test_cannot_judge.py::test_once_adds passed
test_cannot_judge.py::test_once_adds project error: [stock-left-changed] Once after the case, and \
a new start of Once fails: let stop free what start needs
    expected  ''
    reading   'x'
test_cannot_judge.py::test_once_adds project error: ${raised}
    raised in start() at stocks.py:141
test_cannot_judge.py::test_once_reads blocked: Once did not start for \
test_cannot_judge.py::test_once_adds
6 cases: 4 passed, 2 blocked; 3 project errors
LINES
}

@test "a late change names no earlier test that purba cannot run again" {
  run -4 --separate-stderr purba test_cannot_judge_earlier.py

  screen_is '1 blocked, 1 project error' <<LINES
test_cannot_judge_earlier.py::test_plants passed
test_cannot_judge_earlier.py::test_lands passed
test_cannot_judge_earlier.py::test_reads blocked: an earlier test left KeptLate changed, and a new \
start of KeptLate gives another fingerprint: expected '', reading 'x': let stop remove what start \
reads
test_cannot_judge_earlier.py project error: [stock-left-changed] KeptLate before the next case \
that takes it: an earlier test changed it late
    expected  ''
    reading   'x'
3 cases: 2 passed, 1 blocked; 1 project error
LINES
}

@test "a new start that differs blocks the next test, also when purba ran no test again" {
  run -4 --separate-stderr purba \
    'test_cannot_judge.py::test_kept_adds | test_cannot_judge.py::test_kept_reads'

  screen_is '1 blocked, 1 project error' <<LINES
test_cannot_judge.py::test_kept_adds passed
test_cannot_judge.py::test_kept_adds project error: [stock-left-changed] Kept after the case: give \
test_kept_adds a stock of its own on Kept, which undoes the change
    expected  ''
    reading   'x'
test_cannot_judge.py::test_kept_reads blocked: test_cannot_judge.py::test_kept_adds left Kept \
changed, and a new start of Kept gives another fingerprint: expected '', reading 'x': let stop \
remove what start reads
2 cases: 1 passed, 1 blocked; 1 project error
LINES
}

@test "a start that fails blocks each later test, and a test that ends its stock is named" {
  run -4 --separate-stderr purba test_faults.py

  screen_is '5 blocked, 2 project errors' <<LINES
test_faults.py::test_no_start project error: NoStart.start raised OSError: no port
    raised in start() at test_faults.py:28
    wrote:
      looking for a port
test_faults.py::test_no_start_later blocked: NoStart did not start for test_faults.py::test_no_start
test_faults.py::test_gives_process project error: GivesProcess.start gave a Popen, which \
cannot reach the process of a case: TypeError: cannot pickle '_thread.lock' object; give an \
address, and let each case connect
test_faults.py::test_no_print project error: NoPrint.fingerprint raised OSError: no reply
    raised in fingerprint() at test_faults.py:42
    wrote:
      asking
test_faults.py::test_no_print_later blocked: NoPrint did not start for test_faults.py::test_no_print
test_faults.py::test_ends passed
test_faults.py::test_ends project error: Ends.fingerprint raised FileNotFoundError: [Errno 2] \
No such file or directory: '../kept.txt' after the case: look in test_ends for what ends Ends
    raised in fingerprint() at test_faults.py:47
test_faults.py::test_ends_later passed
test_faults.py::test_kills passed
test_faults.py::test_kills project error: Dies: its process died by SIGKILL after the case: look \
in test_kills for what ends Dies
test_faults.py::test_kills_later passed
9 cases: 4 passed, 5 blocked; 5 project errors
LINES
  # purba tried the start that raised once, and ended the program of the one that it refused.
  log_is NoStart.start Kept.start Kept.stop Kept.start Kept.stop || false
  ended ../pid
}

@test "a value that pickle cannot load again is refused, and a long one and None reach the case" {
  run -1 --separate-stderr purba test_values.py

  # What Talks wrote shows nowhere, since no line names Talks.
  screen_is '1 failed, 1 blocked' <<LINES
test_values.py::test_refusal project error: the value that GivesRefusal.start gave does not reach \
the process of the case: TypeError: Refusal.__init__() missing 1 required positional argument: \
'code'; give an address, and let each case connect
test_values.py::test_long passed
test_values.py::test_nothing passed
test_values.py::test_talks failed
    assert got == "down"
      expected  'down'
      reading   'up'
4 cases: 2 passed, 1 failed, 1 blocked; 1 project error
LINES
}

@test "what stop raises or leaves alive is a project error of the module that took it first" {
  run -4 --separate-stderr purba 'test_stops.py | test_first.py::test_plain'

  output=$(sed -E 's/pid [0-9]+/pid N/g' <<<"${output}")
  screen_is '3 project errors' <<LINES
test_first.py::test_plain passed
test_stops.py::test_stop_raises passed
test_stops.py::test_leaves_one passed
test_stops.py::test_leaves_two passed
test_stops.py::test_wheel passed
test_stops.py::test_wheel_later passed
test_stops.py project error: [stock-left-process] LeavesTwo.stop left 2 processes alive (pid N: \
sleep 62; pid N: sleep 62): end them in stop
test_stops.py project error: [stock-left-process] LeavesOne.stop left sleep alive (pid N: sleep \
61): end it in stop
test_stops.py project error: StopRaises.stop raised OSError: still busy
    raised in stop() at test_stops.py:24
    wrote:
      closing
6 cases: 6 passed; 3 project errors
LINES
  ended ../pids
}

@test "a stop in the middle of a run has its lines on the module that took the stock first" {
  run -4 --separate-stderr purba 'test_stops.py::test_stop_raises | test_stops.py::test_wheel |
    test_stops_later.py'

  local way='after the case: give @ a stock of its own on'
  local raised='test_stops.py project error: StopRaises.stop raised OSError: still busy
    raised in stop() at test_stops.py:24
    wrote:
      closing'
  # The start that test_busy changed ends, and then that of the run of test_busy alone.
  screen_is '6 project errors' <<LINES
test_stops.py::test_stop_raises passed
test_stops.py::test_wheel passed
test_stops_later.py::test_busy passed
test_stops_later.py::test_busy project error: [stock-left-changed] StopRaises \
${way/@/test_busy} StopRaises, which undoes the change
    expected  False
    reading   True
${raised}
${raised}
test_stops_later.py::test_busy_later passed
test_stops_later.py::test_uses_the_wheel passed
test_stops_later.py::test_uses_the_wheel project error: [stock-left-changed] Wheel \
${way/@/test_uses_the_wheel} Wheel, which undoes the change
    expected  False
    reading   True
test_stops_later.py::test_no_stock passed
test_stops_later.py::test_writes passed
test_stops_later.py::test_writes project error: [file-changed-in-tree] the case changed \
prints.txt: put it back, then change a copy in a temporary directory
test_stops_later.py::test_no_stock_later passed
${raised}
8 cases: 8 passed; 6 project errors
LINES
}

@test "each call of a shared stock has a clock of its own" {
  run -0 --separate-stderr purba test_slow.py --timeout 2s

  log_is Slow.stop
}

@test "a call past the limit of the run ends its stock, and a test past its limit ends none" {
  run -4 --separate-stderr purba test_limits.py --timeout 2s

  screen_is '2 timed out, 2 blocked, 3 project errors' <<LINES
test_limits.py::test_slow_start project error: SlowStart.start ran past 2 s
    in start() at test_limits.py:11
test_limits.py::test_slow_start_later blocked: SlowStart did not start for \
test_limits.py::test_slow_start
test_limits.py::test_slow_print passed
test_limits.py::test_slow_print project error: SlowPrint.fingerprint ran past 2 s after the case: \
look in test_slow_print for what ends SlowPrint
    in fingerprint() at test_limits.py:22
test_limits.py::test_slow_stop passed
test_limits.py::test_hangs timed out: 2 s
    in test_hangs() at test_limits.py:49
test_limits.py::test_hangs_later passed
test_limits.py::test_adds_and_hangs timed out: 2 s
    in test_adds_and_hangs() at test_limits.py:61
test_limits.py::test_adds_and_hangs project error: [stock-left-changed] Web after the case: give \
test_adds_and_hangs a stock of its own on Web, which undoes the change
    expected  ''
    reading   'x'
test_limits.py::test_reads passed
test_limits.py project error: SlowStop.stop ran past 2 s
    in stop() at test_limits.py:17
8 cases: 4 passed, 2 timed out, 2 blocked; 4 project errors
LINES
  # purba runs test_adds_and_hangs again.
  log_is Web.start Web.stop Web.start Web.stop Web.start Web.stop
}

@test "purba refuses each wrong use of a shared stock before it starts anything" {
  run -4 --separate-stderr purba test_refused.py

  local sets='[stock-parameter-set] use(Port, …) sets number, a parameter of the stock Port'
  local each='give each value a stock of its own, as a subclass of Port'
  local below='[stock-parameter-set] use(number, …) sets at of number, which Below takes, and'
  below+=' the cases of a run share Below: give the case a fixture of its own'
  local one='which the cases of a run share, takes'
  local async='gave a coroutine: make @ a plain def, which can call asyncio.run'
  local lacks='NoStart at test_refused.py:77 lacks start of Shared: rename starts at'
  lacks+=' test_refused.py:78 to start'
  screen_is '19 blocked' <<LINES
test_refused.py::test_sets project error: ${sets} (line 133): ${each}
test_refused.py::test_sets_suppressed project error: ${sets} (line 139): ${each}
test_refused.py::test_sets_below project error: ${below}
test_refused.py::test_sets_below_suppressed project error: ${below}
test_refused.py::test_on_samples project error: OnSamples, ${one} Folder, a stock of one case: \
give OnSamples a value that outlives a case
test_refused.py::test_on_checkpoints project error: OnCheckpoints, ${one} Table, a stock of one \
case: give OnCheckpoints a value that outlives a case
test_refused.py::test_async project error: Async.start at test_refused.py:58 ${async/@/start}
test_refused.py::test_async_too project error: Async.start at test_refused.py:58 ${async/@/start}
test_refused.py::test_async_stop project error: AsyncStop.stop at test_refused.py:63 \
${async/@/stop}
test_refused.py::test_yields_print project error: YieldsPrint.fingerprint yields at \
test_refused.py:69: make fingerprint a plain def
test_refused.py::test_yields project error: Yields.start yields at test_refused.py:74: return the \
value, and end it in stop
test_refused.py::test_no_start project error: ${lacks}
test_refused.py::test_no_start_second project error: ${lacks}
test_refused.py::test_no_fingerprints project error: [stock-without-fingerprints] NoFingerprints \
at test_refused.py:88 subclasses Shared and no Fingerprints: add Fingerprints and def \
fingerprint(self, value, /)
test_refused.py::test_two_bases project error: TwoBases at test_refused.py:96 subclasses Samples \
and Shared: drop Samples, as TwoBases has no method of it
test_refused.py::test_three_bases project error: ThreeBases at test_refused.py:107 subclasses \
Samples, Checkpoints and Shared: drop two of them
test_refused.py::test_made project error: make.<locals>.Made at test_refused.py:113 is made by a \
function: write its class at the top of the file
test_refused.py::test_first project error: Same at test_refused.py:122 is not what the name Same \
gives in its file: write its class at the top of the file, under a name of its own
test_refused.py::test_right passed
test_refused.py::test_async_twice project error: AsyncTwice.stop at test_refused.py:233 \
${async/@/stop}; AsyncTwice.fingerprint at test_refused.py:236 ${async/@/fingerprint}
20 cases: 1 passed, 19 blocked; 19 project errors
LINES
  # Only test_right starts a stock.
  log_is Port.start
}

@test "a change of a replay alone, and one of a reading, show after the case" {
  run -4 --separate-stderr purba test_replays.py

  local way='after the case: give @ a stock of its own on Web, which undoes the change'
  screen_is '3 project errors' <<LINES
test_replays.py::test_adds passed
test_replays.py::test_adds project error: [stock-left-changed] Web ${way/@/test_adds}
    expected  ''
    reading   'x'
test_replays.py::test_replay_adds passed
test_replays.py::test_replay_adds project error: [stock-left-changed] Web ${way/@/test_replay_adds}
    as purba ran the test again, for assert len(got) + add_later(rows) == 0 alone
    expected  ''
    reading   'x'
test_replays.py::test_reads passed
test_replays.py::test_reading_adds passed
test_replays.py::test_reading_adds project error: [stock-left-changed] Web \
${way/@/test_reading_adds}
    expected  ''
    reading   'x'
4 cases: 4 passed; 3 project errors
LINES
  # No run reads on from a stock that changed: test_adds gets no replay, and test_replay_adds
  # one of two. After the last change, purba starts Web for the run of that test alone, and
  # not for a later test.
  log_is Web.start test_adds Web.stop \
    Web.start test_replay_adds test_replay_adds Web.stop \
    Web.start Web.stop Web.start Web.stop
}

@test "a run holds 64 shared stocks, and one more is a project error of its case" {
  local number inputs='' name
  {
    printf '%s\n' 'from purba import use' 'from test_faults import Right' ''
    for ((number = 1; number <= 65; number++)); do
      printf '\n%s\n' "class Stock${number}(Right):" '    pass' ''
      inputs+="    s${number}: object = use(Stock${number}),"$'\n'
    done
    printf '\n%s\n' 'def test_many(' "${inputs}) -> None:" '    got = s64' \
      '    assert got == "up"' '' '' 'def test_one(s1: object = use(Stock1)) -> None:' \
      '    got = s1' '    assert got == "up"'
  } >test_many.py

  run -4 --separate-stderr purba test_many.py

  screen_is '1 blocked' <<'LINES'
test_many.py::test_many project error: Stock65 did not start: a run holds at most 64 shared stocks
test_many.py::test_one passed
2 cases: 1 passed, 1 blocked; 1 project error
LINES
}

@test "a type checker reads Shared and the overload of use that takes it from the wheel" {
  local purelib
  # As in tests/use.bats, ty reads an empty venv, and finds purba on the search path.
  purelib=$(python -c 'import sysconfig; print(sysconfig.get_path("purelib"))')
  python -m venv empty
  printf '%s\n' 'from pathlib import Path' 'from purba import use' 'from stocks import Shop, Web' \
    '' '' 'def test_one(shop: str = use(Shop), rows: Path = use(Web)) -> None:' '    pass' \
    >good.py
  printf '%s\n' 'from purba import use' 'from stocks import Web' '' '' \
    'def test_one(rows: str = use(Web)) -> None:' '    pass' >bad.py

  run -0 ty check --python empty --extra-search-path "${purelib}" stocks.py good.py
  run -1 ty check --python empty --extra-search-path "${purelib}" bad.py

  [[ "${output}" == *'error[invalid-parameter-default]'* ]]
}

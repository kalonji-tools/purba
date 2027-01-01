#   the decisions, in docs/decisions: purba checks a stock's undo; fixtures undoes
#   stocks in reverse order; a replay undoes each stock. Each name is too long
#   for a line.
#
# The bases of a stock, in the modules of tests/stock. Each test runs a copy of
# that folder. A stock writes its files and the log of its calls beside the copy, since
# purba charges a case with a file that it writes in the folder of the run.
# Each case matches the exit code and the whole stdout and stderr.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0
load held_output.sh

setup() {
  cp -R "${BATS_TEST_DIRNAME}/stock" "${BATS_TEST_TMPDIR:?set by bats}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return
}

@test "a case builds each stock in order, undoes each in reverse order, and passes" {
  run -0 --separate-stderr purba test_restore.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_restore.py::test_join passed
1 case: 1 passed
LINES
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
Users.restore
Users.fingerprint
Server.discard url
LINES
  [[ ! -s ../users.txt ]] || false
  [[ -z "${stderr}" ]]
}

@test "the text of a raise reads a stock as the test left it, and the undo then puts it back" {
  run -4 --separate-stderr purba test_raise_text.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_raise_text.py::test_text raised: Sold: the rows are tea, milk
test_raise_text.py::test_later passed
2 cases: 1 passed, 1 raised
rerun 1 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

# The object in the frame of the raise changes the stock as it goes. A fingerprint
# prints how many rows the stock holds before the call, and after the undo.
@test "what the frames of a raise hold goes before the undo of the stocks" {
  printf '%s\n' 'from purba import Checkpoints, Fingerprints, use' '' 'ROWS = []' '' '' \
    'class Shelf(Checkpoints[list, int], Fingerprints[int]):' \
    '    def open(self):' '        return ROWS' '' \
    '    def checkpoint(self, value, /):' '        return len(value)' '' \
    '    def restore(self, value, mark, /):' '        del value[mark:]' '' \
    '    def fingerprint(self, value, /):' '        print(len(value), flush=True)' \
    '        return len(value)' '' '' \
    'class Holder:' '    def __del__(self):' '        print("gone", flush=True)' \
    '        ROWS.append(2)' '' '' \
    'def fill(rows):' '    held = Holder()' '    rows.append(1)' \
    '    raise ValueError(f"full {len(rows)}")' '' '' \
    'def test_one(rows=use(Shelf)):' '    got = fill(rows)' '    assert got == 1' >test_holds.py

  run -4 --separate-stderr purba test_holds.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_holds.py::test_one raised: ValueError: full 1
    raised in fill() at test_holds.py:30
    wrote:
      0
      gone
      0
1 case: 1 raised
rerun 1 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a case that a stock blocks leaves no temporary directory" {
  mkdir tmp

  run -4 --separate-stderr env TMPDIR="${PWD}/tmp" purba test_leak.py

  [[ "${output}" == *'4 cases: 2 passed, 2 blocked'* ]] || false
  # This removes the folder only when it is empty.
  rmdir tmp
}

@test "a stock left changed is a project error of its case, and blocks each later case of it" {
  run -4 --separate-stderr purba 'test_leak.py | test_through.py | test_twin.py'

  local by='test_leak.py::test_leak left Leaky changed'
  local changed='[stock-left-changed] Leaky after restore at stocks.py:61'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_leak.py::test_leak passed
test_leak.py::test_leak project error: ${changed}
    expected  []
    reading   ['a']
test_leak.py::test_later blocked: ${by}
test_leak.py::test_via blocked: ${by}
test_leak.py::test_plain passed
test_through.py::test_other_module blocked: ${by}
test_through.py::test_through_stock blocked: ${by}
test_through.py::test_other_stock passed
test_twin.py::test_twin passed
8 cases: 4 passed, 4 blocked; 1 project error
rerun 4 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  # A blocked case builds no stock. Another stock of the module of Leaky runs, and so
  # does a class of that name in another module.
  diff -u - ../log.txt <<'LINES'
Leaky.open
Leaky.restore
Server.sample
Server.fingerprint
Server.fingerprint
Server.discard url
test_twin.Leaky.open
LINES
  [[ ! -e ../later && ! -e ../via && ! -e ../other && ! -e ../through ]] || false
  [[ -z "${stderr}" ]]
}

@test "a case that leaves its stock changed gets no replay" {
  run -1 --separate-stderr purba test_leak_replay.py

  local changed='[stock-left-changed] Leaky after restore at stocks.py:61'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_leak_replay.py::test_leaks failed
    assert got == 3
      expected  3
      reading   2
test_leak_replay.py::test_leaks project error: ${changed}
    expected  []
    reading   ['a']
1 case: 1 failed; 1 project error
rerun 1 failed, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  diff -u - ../log.txt <<'LINES'
Leaky.open
Leaky.restore
LINES
  [[ -z "${stderr}" ]]
}

@test "each broken stock is a project error of each case that takes it, and no fixture runs" {
  run -4 --separate-stderr purba test_broken.py

  local both='Both at test_broken.py:12 subclasses Samples and Checkpoints: drop one of them'
  local neither='Neither at test_broken.py:50 subclasses Fingerprints, and none of Samples,'
  neither+=' Checkpoints and Shared: add Samples, Checkpoints or Shared'
  local samples='[stock-without-fingerprints] BareSamples at test_broken.py:55 subclasses Samples'
  samples+=' and no Fingerprints: add Fingerprints and def fingerprint(self, value, /)'
  local lacking='Lacking at test_broken.py:120 lacks restore of Checkpoints:'
  lacking+=' add def restore(self, value, mark, /)'
  local no_print='NoPrint at test_broken.py:63 lacks fingerprint of Fingerprints:'
  no_print+=' add def fingerprint(self, value, /)'
  # Of the two async methods of Async, the line names the first alone.
  local async_sample='Async.sample at test_broken.py:132 gave a coroutine, and test_async is not'
  async_sample+=' async: make test_async async'
  local async_open='AsyncOpen.open at test_broken.py:75 gave a coroutine, and test_async_open is'
  async_open+=' not async: make test_async_open async'
  local async_gen='AsyncGen.discard yields at test_broken.py:147: make discard a plain def'
  local gen='Gen.restore yields at test_broken.py:161: make restore a plain def'
  local gen_checkpoint='GenCheckpoint.checkpoint yields at test_broken.py:172:'
  gen_checkpoint+=' make checkpoint a plain def'
  local gen_sample='GenSample.sample yields at test_broken.py:184:'
  gen_sample+=' return the value, and undo it in discard'
  local gen_open='GenOpen.open yields at test_broken.py:195:'
  gen_open+=' return the value, and undo it in restore'
  local async_gen_sample='AsyncGenSample.sample yields at test_broken.py:209:'
  async_gen_sample+=' return the value, and undo it in discard'
  local async_gen_open='AsyncGenOpen.open yields at test_broken.py:220:'
  async_gen_open+=' return the value, and undo it in restore'
  local no_sample='NoSample at test_broken.py:232 lacks sample of Samples: add def sample(self)'
  local no_discard='NoDiscard at test_broken.py:240 lacks discard of Samples:'
  no_discard+=' add def discard(self, value, /)'
  local no_open='NoOpen at test_broken.py:251 lacks open of Checkpoints: add def open(self)'
  local no_checkpoint='NoCheckpoint at test_broken.py:262 lacks checkpoint of Checkpoints:'
  no_checkpoint+=' add def checkpoint(self, value, /)'
  local orphan='the parameter url of Orphan at test_broken.py:89 has no default, and purba'
  orphan+=' cannot see which fixture builds it: give url a default,'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  orphan+=' `url: str = use(…)`, or a value'
  local loop='a cycle of fixtures: Loop → Loop (test_broken.py:117): drop one use(…) of it'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_broken.py::test_both project error: ${both}
test_broken.py::test_both_through_a_fixture project error: ${both}
test_broken.py::test_both_through_a_stock project error: ${both}
test_broken.py::test_neither project error: ${neither}
test_broken.py::test_bare_samples project error: ${samples}
test_broken.py::test_lacking project error: ${lacking}
test_broken.py::test_no_print project error: ${no_print}
test_broken.py::test_async project error: ${async_sample}
test_broken.py::test_async_open project error: ${async_open}
test_broken.py::test_async_gen project error: ${async_gen}
test_broken.py::test_gen project error: ${gen}
test_broken.py::test_gen_checkpoint project error: ${gen_checkpoint}
test_broken.py::test_gen_sample project error: ${gen_sample}
test_broken.py::test_gen_open project error: ${gen_open}
test_broken.py::test_async_gen_sample project error: ${async_gen_sample}
test_broken.py::test_async_gen_open project error: ${async_gen_open}
test_broken.py::test_no_sample project error: ${no_sample}
test_broken.py::test_no_discard project error: ${no_discard}
test_broken.py::test_no_open project error: ${no_open}
test_broken.py::test_no_checkpoint project error: ${no_checkpoint}
test_broken.py::test_orphan project error: ${orphan}
test_broken.py::test_loop project error: ${loop}
test_broken.py::test_other passed
23 cases: 1 passed, 22 blocked; 22 project errors
rerun 22 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ ! -e ../touched ]] || false
  [[ -z "${stderr}" ]]
}

@test "a broken stock names each of its faults, joined by ; and each with its exact way out" {
  run -4 --separate-stderr purba test_faults.py

  local both='BothBases at test_faults.py:6 subclasses Samples and Checkpoints:'
  both+=' drop Checkpoints, as BothBases has no method of it'
  local printless='[stock-without-fingerprints] Printless at test_faults.py:17 subclasses'
  printless+=' Samples and no Fingerprints: add Fingerprints'
  local misspelled='Misspelled at test_faults.py:28 lacks discard of Samples:'
  misspelled+=' rename discad at test_faults.py:32 to discard'
  local ported='Ported at test_faults.py:39 lacks discard of Samples:'
  ported+=' add def discard(self, value, /); Ported.sample yields at test_faults.py:42:'
  ported+=' return the value, and undo it in discard'
  local two='[stock-without-fingerprints] PrintlessMisspelled at test_faults.py:49 subclasses'
  two+=' Samples and no Fingerprints: add Fingerprints; PrintlessMisspelled at'
  two+=' test_faults.py:49 lacks discard of Samples: rename discad at test_faults.py:53'
  two+=' to discard'
  local opaque='[stock-without-fingerprints] Opaque at test_faults.py:65 subclasses Samples'
  opaque+=' and no Fingerprints: add Fingerprints and def fingerprint(self, value, /);'
  opaque+=' LookupError: odd'
  local lacked='TwoLacked at test_faults.py:102 lacks checkpoint of Checkpoints:'
  lacked+=' add def checkpoint(self, value, /); TwoLacked at test_faults.py:102 lacks'
  lacked+=' restore of Checkpoints: add def restore(self, value, mark, /)'
  local kinds='TwoKinds.sample yields at test_faults.py:112: return the value, and undo it'
  kinds+=' in discard; TwoKinds.discard at test_faults.py:114 gave a coroutine, and'
  kinds+=' test_two_kinds is not async: make test_two_kinds async'
  local checkpointed='Checkpointed at test_faults.py:125 subclasses Samples and Checkpoints:'
  checkpointed+=' drop Samples, as Checkpointed has no method of it'
  local methodless='Methodless at test_faults.py:139 subclasses Samples and Checkpoints:'
  methodless+=' drop one of them'
  local print_only='PrintOnly at test_faults.py:144 subclasses Fingerprints, and none of'
  print_only+=' Samples, Checkpoints and Shared: add Samples, Checkpoints or Shared'
  # card is three edits from discard, past a third of its seven letters.
  local carded='Carded at test_faults.py:180 lacks discard of Samples:'
  carded+=' add def discard(self, value, /)'
  local twice='Twice at test_faults.py:191 lacks discard of Samples: rename discad at'
  twice+=' test_faults.py:195 or discord at test_faults.py:198 to discard'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_faults.py::test_both_bases project error: ${both}
test_faults.py::test_printless project error: ${printless}
test_faults.py::test_misspelled project error: ${misspelled}
test_faults.py::test_ported project error: ${ported}
test_faults.py::test_printless_misspelled project error: ${two}
test_faults.py::test_opaque project error: ${opaque}
test_faults.py::test_two_lacked project error: ${lacked}
test_faults.py::test_two_kinds project error: ${kinds}
test_faults.py::test_after_a_fault project error: ${two}
test_faults.py::test_checkpointed project error: ${checkpointed}
test_faults.py::test_methodless project error: ${methodless}
test_faults.py::test_print_only project error: ${print_only}
test_faults.py::test_carded project error: ${carded}
test_faults.py::test_twice project error: ${twice}
14 cases: 14 blocked; 14 project errors
rerun 14 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a broken stock of another module names the line of its class in that module" {
  run -4 --separate-stderr purba test_elsewhere.py

  local unwatched='[stock-without-fingerprints] Unwatched at stocks.py:172 subclasses Samples'
  unwatched+=' and no Fingerprints: add Fingerprints and def fingerprint(self, value, /)'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_elsewhere.py::test_elsewhere project error: ${unwatched}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

# purba names a stock by its class and its file. Two classes with one name would share the
# block of a later case.
@test "a Checkpoints class that its own name does not give is refused, and no other class is" {
  run -4 --separate-stderr purba test_made.py

  local made='make.<locals>.Db at test_made.py:5 is made by a function: write its class at the'
  made+=' top of the file'
  local way='its file: write its class at the top of the file, under a name of its own'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_made.py::test_one project error: ${made}
test_made.py::test_two project error: ${made}
test_made.py::test_typed project error: Typing is not what the name Typing gives in ${way}
test_made.py::test_first project error: Same at test_made.py:51 is not what the name Same gives in \
${way}
test_made.py::test_same passed
test_made.py::test_top passed
test_made.py::test_nested passed
test_made.py::test_drawn passed
8 cases: 4 passed, 4 blocked; 4 project errors
rerun 4 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a fingerprint whose repr spans lines prints each fingerprint on one line" {
  run -4 --separate-stderr purba test_tall.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_tall.py::test_tall passed
test_tall.py::test_tall project error: [stock-left-changed] Tall after restore at test_tall.py:28
    expected  rows: x
    reading   rows: x y
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a build that stops at a later input undoes each stock built before it" {
  run -4 --separate-stderr purba test_early.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_early.py::test_fixture_raises project error: boom raised ConnectionError: no
    raised in boom() at test_early.py:9
test_early.py::test_stock_raises project error: Late.open raised OSError: down
    raised in open() at test_early.py:15
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  diff -u - ../log.txt <<'LINES'
Server.sample
Users.__init__ url
Users.open
Users.fingerprint
Users.checkpoint
boom
Users.restore
Users.fingerprint
Server.discard url
Server.sample
Late.open
Server.discard url
LINES
  [[ ! -e ../called ]] || false
  [[ -z "${stderr}" ]]
}

@test "a sample that raises in the standard library names its frame, and a dataclass its class" {
  run -4 --separate-stderr purba test_built.py

  local parsed='Parsed.sample raised JSONDecodeError: Expecting property name enclosed in double'
  parsed+=' quotes: line 1 column 2 (char 1)'
  local config='the parameter url of Config at test_built.py:20 has no default, and purba cannot'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  config+=' see which fixture builds it: give url a default, `url: str = use(…)`, or a value'
  # json.loads raises inside the standard library, so the frame is that of sample. The class of
  # the dataclass sits under @dataclass, at line 20.
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_built.py::test_parsed project error: ${parsed}
    raised in sample() at test_built.py:9
test_built.py::test_config project error: ${config}
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a restore that raises is a project error beside the outcome, and each other stock undoes" {
  run -4 --separate-stderr purba test_undo_raise.py

  local raised='project error: Locked.restore raised OSError: database is locked'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_undo_raise.py::test_stuck passed
test_undo_raise.py::test_stuck ${raised}
    raised in restore() at stocks.py:81
test_undo_raise.py::test_after passed
test_undo_raise.py::test_after ${raised}
    raised in restore() at stocks.py:81
2 cases: 2 passed; 2 project errors
rerun 2 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  # purba takes the fingerprint after the restore that raised. It does not
  # differ, so no case is blocked.
  diff -u - ../log.txt <<'LINES'
Server.sample
Locked.open
Locked.fingerprint
Server.fingerprint
Locked.fingerprint
Server.fingerprint
Locked.fingerprint
Locked.restore
Locked.fingerprint
Server.discard url
Locked.open
Locked.fingerprint
Locked.fingerprint
Locked.fingerprint
Locked.restore
Locked.fingerprint
LINES
  [[ -z "${stderr}" ]]
}

@test "a restore that raises and leaves its stock changed blocks each later case of it" {
  run -4 --separate-stderr purba test_undo_changed.py

  local changed='[stock-left-changed] Locked after restore at stocks.py:79'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_undo_changed.py::test_spill passed
test_undo_changed.py::test_spill project error: Locked.restore raised OSError: database is locked
    raised in restore() at stocks.py:81
test_undo_changed.py::test_spill project error: ${changed}
    expected  []
    reading   ['a']
test_undo_changed.py::test_next blocked: test_undo_changed.py::test_spill left Locked changed
2 cases: 1 passed, 1 blocked; 2 project errors
rerun 1 blocked, 2 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  diff -u - ../log.txt <<'LINES'
Locked.open
Locked.fingerprint
Locked.fingerprint
Locked.fingerprint
Locked.restore
Locked.fingerprint
LINES
  [[ ! -e ../next ]] || false
  [[ -z "${stderr}" ]]
}

@test "a fingerprint that raises after restore blocks each later case of its stock" {
  run -4 --separate-stderr purba 'test_undo_fingerprint.py | test_undo_unchecked.py'

  local by='test_undo_fingerprint.py::test_blind left Blind unchecked'
  local raised="project error: Blind.fingerprint raised KeyError: 'rows' after restore"
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_undo_fingerprint.py::test_blind passed
test_undo_fingerprint.py::test_blind ${raised}
    raised in fingerprint() at stocks.py:122
test_undo_fingerprint.py::test_later blocked: ${by}
test_undo_fingerprint.py::test_plain passed
test_undo_unchecked.py::test_other_module blocked: ${by}
4 cases: 2 passed, 2 blocked; 1 project error
rerun 2 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  diff -u - ../log.txt <<'LINES'
Server.sample
Blind.open
Blind.fingerprint
Server.fingerprint
Blind.fingerprint
Server.fingerprint
Blind.fingerprint
Blind.restore
Blind.fingerprint
Server.discard url
LINES
  [[ ! -e ../later && ! -e ../other ]] || false
  [[ -z "${stderr}" ]]
}

@test "a restore that raises, then a fingerprint that raises, gives both lines and the block" {
  run -4 --separate-stderr purba test_undo_jammed.py

  local fingerprint="project error: Jammed.fingerprint raised KeyError: 'rows' after restore"
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_undo_jammed.py::test_jammed passed
test_undo_jammed.py::test_jammed project error: Jammed.restore raised OSError: database is locked
    raised in restore() at stocks.py:162
test_undo_jammed.py::test_jammed ${fingerprint}
    raised in fingerprint() at stocks.py:167
test_undo_jammed.py::test_later blocked: test_undo_jammed.py::test_jammed left Jammed unchecked
2 cases: 1 passed, 1 blocked; 2 project errors
rerun 1 blocked, 2 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  diff -u - ../log.txt <<'LINES'
Server.sample
Jammed.open
Jammed.fingerprint
Server.fingerprint
Jammed.fingerprint
Server.fingerprint
Jammed.fingerprint
Jammed.restore
Jammed.fingerprint
Server.discard url
LINES
  [[ ! -e ../later ]] || false
  [[ -z "${stderr}" ]]
}

@test "a discard that raises is a project error beside the outcome, and blocks no case" {
  run -4 --separate-stderr purba test_undo_discard.py

  local raised='project error: Held.discard raised RuntimeError: still in use'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_undo_discard.py::test_held passed
test_undo_discard.py::test_held ${raised}
    raised in discard() at stocks.py:96
test_undo_discard.py::test_again passed
test_undo_discard.py::test_again ${raised}
    raised in discard() at stocks.py:96
2 cases: 2 passed; 2 project errors
rerun 2 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  diff -u - ../log.txt <<'LINES'
Server.sample
Held.sample
Server.fingerprint
Server.fingerprint
Held.discard held
Server.discard url
Held.sample
Held.discard held
LINES
  [[ -z "${stderr}" ]]
}

@test "the line under the raise of an undo names its innermost frame outside the standard library" {
  run -4 --separate-stderr purba test_undo_frame.py

  local gone='Gone.discard raised FileNotFoundError: [Errno 2] No such file or directory:'
  gone+=" 'gone.txt'"
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_undo_frame.py::test_nested passed
test_undo_frame.py::test_nested project error: Nested.restore raised OSError: database is locked
    raised in wipe() at test_undo_frame.py:7
test_undo_frame.py::test_gone passed
test_undo_frame.py::test_gone project error: ${gone}
    raised in discard() at test_undo_frame.py:33
2 cases: 2 passed; 2 project errors
rerun 2 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a case whose undo raised gets no replay" {
  run -1 --separate-stderr purba test_undo_replay.py

  local blind="project error: Blind.fingerprint raised KeyError: 'rows' after restore"
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_undo_replay.py::test_locked failed
    assert got == 1
      expected  1
      reading   0
test_undo_replay.py::test_locked project error: Locked.restore raised OSError: database is locked
    raised in restore() at stocks.py:81
test_undo_replay.py::test_held failed
    assert got == 5
      expected  5
      reading   4
test_undo_replay.py::test_held project error: Held.discard raised RuntimeError: still in use
    raised in discard() at stocks.py:96
test_undo_replay.py::test_blind failed
    assert got == 1
      expected  1
      reading   0
test_undo_replay.py::test_blind ${blind}
    raised in fingerprint() at stocks.py:122
3 cases: 3 failed; 3 project errors
rerun 3 failed, 3 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  diff -u - ../log.txt <<'LINES'
Locked.open
Locked.fingerprint
Locked.fingerprint
Locked.fingerprint
Locked.fingerprint
Locked.fingerprint
Locked.restore
Locked.fingerprint
Held.sample
Held.discard held
Blind.open
Blind.fingerprint
Blind.fingerprint
Blind.fingerprint
Blind.fingerprint
Blind.fingerprint
Blind.restore
Blind.fingerprint
LINES
  [[ -z "${stderr}" ]]
}

@test "a replay whose undo raises keeps its verdict, names its expectation, and stops the replays" {
  run -4 --separate-stderr purba test_replay_undo.py

  local differs='[readings-differ] assert seen == 1 holds when read alone, and not after the'
  differs+=' expectations before it'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_replay_undo.py::test_picky project error: ${differs}
test_replay_undo.py::test_picky project error: Picky.restore raised OSError: database is locked
    as purba ran the test again, for assert seen == 1 alone
    raised in restore() at test_replay_undo.py:24
1 case: 1 blocked; 2 project errors
rerun 1 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  # The case, then the replay of `seen == 1`, whose restore raises. Its undo
  # still takes the fingerprint after the restore, and discards Server. No
  # replay reads `got == 2`.
  diff -u - ../log.txt <<'LINES'
Server.sample
Picky.open
Picky.fingerprint
Server.fingerprint
Picky.fingerprint
Server.fingerprint
Picky.fingerprint
Server.fingerprint
Picky.fingerprint
Server.fingerprint
Picky.fingerprint
Server.fingerprint
Picky.fingerprint
Server.fingerprint
Picky.fingerprint
Picky.restore
Picky.fingerprint
Server.discard url
Server.sample
Picky.open
Picky.fingerprint
Server.fingerprint
Picky.fingerprint
Server.fingerprint
Picky.fingerprint
Picky.restore
Picky.fingerprint
Server.discard url
LINES
  [[ -z "${stderr}" ]]
}

@test "a line of an undo ends the replays, before or after the line of a thread" {
  run -4 --separate-stderr purba test_undo_beside_thread.py

  local module='test_undo_beside_thread.py'
  local boom='thread T raised ValueError: boom'
  screen_is <<LINES
${module}::test_undo_first passed
${module}::test_undo_first project error: Held.discard raised RuntimeError: still in use
    raised in discard() at stocks.py:96
${module}::test_undo_first project error: ${boom}
    wrote:
      Exception in thread T:
      ValueError: boom
${module}::test_thread_first passed
${module}::test_thread_first project error: ${boom}
${module}::test_thread_first project error: Once.discard raised OSError: still open
    as purba ran the test again, for assert got > 3 alone
    raised in discard() at ${module}:23
    wrote:
      Exception in thread T:
      ValueError: boom
2 cases: 2 passed; 4 project errors
rerun 4 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  # The case of Held alone. Then the case of Once, and the replay of `got > 3`,
  # whose discard raises. No replay reads `got < 5`.
  diff -u - ../log.txt <<'LINES'
Held.sample
Held.discard held
Once.sample
Once.discard
Once.sample
Once.discard
LINES
  [[ -z "${stderr}" ]]
}

@test "a case whose undo gives a coroutine gets no replay" {
  run -4 --separate-stderr purba test_undo_coroutine.py

  local lazy='Lazy.discard at test_undo_coroutine.py:16 gave a coroutine, and test_lazy is not'
  lazy+=' async: make test_lazy async'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_undo_coroutine.py::test_lazy passed
test_undo_coroutine.py::test_lazy project error: ${lazy}
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  diff -u - ../log.txt <<'LINES'
Lazy.sample
Lazy.discard
LINES
  [[ -z "${stderr}" ]]
}

@test "a case whose process dies after its undo raised keeps the line, and gets no replay" {
  run -4 --separate-stderr purba test_undo_dies.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_undo_dies.py::test_dies passed
test_undo_dies.py::test_dies project error: Held.discard raised RuntimeError: still in use
    raised in discard() at stocks.py:96
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  diff -u - ../log.txt <<'LINES'
Held.sample
Held.discard held
LINES
  [[ -z "${stderr}" ]]
}

@test "the undo of a case whose build stops prints its line, and blocks a later case" {
  run -4 --separate-stderr purba test_undo_build.py

  local blind="Blind.fingerprint raised KeyError: 'rows' after restore"
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_undo_build.py::test_stops project error: Late.sample raised OSError: down
    raised in sample() at test_undo_build.py:10
test_undo_build.py::test_stops project error: ${blind}
    raised in fingerprint() at stocks.py:122
test_undo_build.py::test_later blocked: test_undo_build.py::test_stops left Blind unchecked
2 cases: 2 blocked; 2 project errors
rerun 2 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  diff -u - ../log.txt <<'LINES'
Blind.open
Blind.fingerprint
Late.sample
Blind.restore
Blind.fingerprint
LINES
  [[ -z "${stderr}" ]]
}

@test "a KeyboardInterrupt that an undo raises with no signal is a raise of the undo" {
  run -4 --separate-stderr purba test_undo_ctrl.py

  local by='test_undo_ctrl.py::test_flinch left Flinch unchecked'
  local flinch='Flinch.fingerprint raised KeyboardInterrupt: after restore'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_undo_ctrl.py::test_breaks passed
test_undo_ctrl.py::test_breaks project error: Breaks.restore raised KeyboardInterrupt:
    raised in restore() at stocks.py:139
test_undo_ctrl.py::test_snaps passed
test_undo_ctrl.py::test_snaps project error: Snaps.discard raised KeyboardInterrupt:
    raised in discard() at test_undo_ctrl.py:15
test_undo_ctrl.py::test_flinch passed
test_undo_ctrl.py::test_flinch project error: ${flinch}
    raised in fingerprint() at test_undo_ctrl.py:42
test_undo_ctrl.py::test_later blocked: ${by}
test_undo_ctrl.py::test_next passed
5 cases: 4 passed, 1 blocked; 3 project errors
rerun 1 blocked, 3 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  diff -u - ../log.txt <<'LINES'
Server.sample
Breaks.open
Breaks.fingerprint
Server.fingerprint
Breaks.fingerprint
Server.fingerprint
Breaks.fingerprint
Breaks.restore
Breaks.fingerprint
Server.discard url
Snaps.sample
Snaps.discard
Flinch.open
Flinch.fingerprint
Flinch.fingerprint
Flinch.fingerprint
Flinch.restore
Flinch.fingerprint
LINES
  [[ ! -e ../later ]] || false
  [[ -z "${stderr}" ]]
}

@test "a replay builds each stock again, and takes the fingerprint after restore" {
  run -1 --separate-stderr purba test_replay.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_replay.py::test_replayed failed
    assert got == 3
      expected  3
      reading   2
1 case: 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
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
Server.fingerprint
Users.fingerprint
Server.fingerprint
Users.fingerprint
Users.restore
Users.fingerprint
Server.discard url
LINES
  [[ ! -s ../users.txt ]] || false
  [[ -z "${stderr}" ]]
}

@test "a stock whose sample raises only in a replay names its expectation, and no replay follows" {
  run -4 --separate-stderr purba test_replay_build.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_replay_build.py::test_replayed project error: Late.sample raised OSError: down in the replay
    as purba ran the test again, for assert got == 2 alone
    raised in sample() at test_replay_build.py:13
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  diff -u - ../log.txt <<'LINES'
Server.sample
Late.sample
Server.fingerprint
Server.fingerprint
Server.fingerprint
Server.fingerprint
Server.fingerprint
Server.fingerprint
Late.discard
Server.discard url
Server.sample
Late.sample
Server.discard url
LINES
  [[ -z "${stderr}" ]]
}

@test "a stock that a replay leaves changed blocks each later case of it, and no replay follows" {
  run -4 --separate-stderr purba test_replay_changed.py

  local changed='[stock-left-changed] Sloppy after restore at stocks.py:192'
  local by='test_replay_changed.py::test_writes left Sloppy changed'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_replay_changed.py::test_writes passed
test_replay_changed.py::test_writes project error: ${changed}
    as purba ran the test again, for assert got > 0 alone
    expected  []
    reading   ['a']
test_replay_changed.py::test_reads blocked: ${by}
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  # The case, then the replay of `got > 0`, whose restore puts nothing back. No
  # replay reads `got < 2`, and `test_reads` builds no stock.
  diff -u - ../log.txt <<'LINES'
Sloppy.open
Sloppy.fingerprint
Sloppy.fingerprint
Sloppy.fingerprint
Sloppy.fingerprint
Sloppy.fingerprint
Sloppy.fingerprint
Sloppy.fingerprint
Sloppy.restore
Sloppy.fingerprint
Sloppy.open
Sloppy.fingerprint
Sloppy.fingerprint
Sloppy.fingerprint
Sloppy.restore
Sloppy.fingerprint
LINES
  [[ -z "${stderr}" ]]
}

@test "the undo of a replay whose act raises names its expectation, and blocks a later case" {
  run -4 --separate-stderr purba test_replay_act.py

  local differs='[readings-differ] assert got > 0 holds after the expectations before it, and'
  differs+=' raises when read alone'
  local changed='[stock-left-changed] Sloppy after restore at stocks.py:192'
  local by='test_replay_act.py::test_writes left Sloppy changed'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_replay_act.py::test_writes project error: ${differs}
test_replay_act.py::test_writes project error: ${changed}
    as purba ran the test again, for assert got > 0 alone
    expected  []
    reading   ['a']
test_replay_act.py::test_reads blocked: ${by}
2 cases: 2 blocked; 2 project errors
rerun 2 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  # The case, then the replay of `got > 0`, whose act raises before it reads.
  # Its undo runs after the test, and takes the fingerprint after the restore.
  diff -u - ../log.txt <<'LINES'
Sloppy.open
Sloppy.fingerprint
Sloppy.fingerprint
Sloppy.fingerprint
Sloppy.fingerprint
Sloppy.fingerprint
Sloppy.restore
Sloppy.fingerprint
Sloppy.open
Sloppy.fingerprint
Sloppy.restore
Sloppy.fingerprint
LINES
  [[ -z "${stderr}" ]]
}

@test "a line of the second replay names the expectation that the second replay read" {
  run -4 --separate-stderr purba test_replay_second.py

  local raised='Third.sample raised OSError: down in the second replay'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_replay_second.py::test_second project error: ${raised}
    as purba ran the test again, for assert got > 0 alone
    raised in sample() at test_replay_second.py:16
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  # The case, the replay of `got >= 1`, then the replay of `got > 0`, whose
  # build stops.
  diff -u - ../log.txt <<'LINES'
Third.sample
Third.discard
Third.sample
Third.discard
Third.sample
LINES
  [[ -z "${stderr}" ]]
}

@test "the undo of a replay whose build stops names its expectation, and blocks a later case" {
  run -4 --separate-stderr purba test_replay_build_changed.py

  local module='test_replay_build_changed.py'
  local changed="[stock-left-changed] Scribble after restore at ${module}:20"
  diff -u - <(printf '%s\n' "${output}") <<LINES
${module}::test_writes project error: Late.sample raised OSError: down in the replay
    as purba ran the test again, for assert got > 0 alone
    raised in sample() at ${module}:39
${module}::test_writes project error: ${changed}
    as purba ran the test again, for assert got > 0 alone
    expected  []
    reading   ['b']
${module}::test_reads blocked: ${module}::test_writes left Scribble changed
2 cases: 2 blocked; 2 project errors
rerun 2 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  # The case, then the replay of `got > 0`, whose build of Late stops. Its undo
  # takes the fingerprint after the restore of Scribble. No replay reads
  # `got < 2`, and `test_reads` builds no stock.
  diff -u - ../log.txt <<'LINES'
Scribble.open
Scribble.fingerprint
Late.sample
Scribble.fingerprint
Scribble.fingerprint
Scribble.fingerprint
Scribble.fingerprint
Scribble.fingerprint
Scribble.fingerprint
Late.discard
Scribble.restore
Scribble.fingerprint
Scribble.open
Scribble.fingerprint
Late.sample
Scribble.restore
Scribble.fingerprint
LINES
  [[ -z "${stderr}" ]]
}

@test "the child of a fork that returns from a test undoes no stock of its case" {
  run -0 --separate-stderr purba 'test_fork.py::test_in_call'

  local path='and the lines before the first expectation take one path'
  local one="line 68 reaches line 11 of fork, which went one way only, ${path}"
  local unrun="line 68 reaches line 14 of fork, which did not run, ${path}"
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_fork.py::test_in_call passed
    ⚠ suppressed [second-path] ${one}; ${unrun}
      reason: the child of the fork returns from the test
1 case: 1 passed; 1 suppressed
LINES
  diff -u - ../log.txt <<'LINES'
First.sample case
Rows.open case
Rows.fingerprint case
Rows.checkpoint case
Rows.fingerprint case
Rows.fingerprint case
Rows.restore case
Rows.fingerprint case
First.discard case
LINES
  [[ -z "${stderr}" ]]
}

@test "the child of a fork in a build undoes only each stock that it built" {
  run -0 --separate-stderr purba 'test_fork.py::test_in_build'

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_fork.py::test_in_build passed
1 case: 1 passed
LINES
  diff -u - ../log.txt <<'LINES'
First.sample case
Second.sample child
Second.discard child
Second.sample case
Second.discard case
First.discard case
LINES
  [[ -z "${stderr}" ]]
}

@test "the child of a fork whose build stops undoes no stock of its case" {
  run -0 --separate-stderr purba 'test_fork.py::test_in_stopped_build'

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_fork.py::test_in_stopped_build passed
1 case: 1 passed
LINES
  diff -u - ../log.txt <<'LINES'
First.sample case
late child
late case
First.discard case
LINES
  [[ -z "${stderr}" ]]
}

@test "outside a run, the kit refuses to build a stock that lacks a method of its base" {
  local code
  code=$'from purba import Checkpoints, Fingerprints\n\n\n'
  code+=$'class Lacking(Checkpoints[int, int], Fingerprints[int]):\n'
  code+=$'    def open(self):\n        return 1\n\n'
  code+=$'    def checkpoint(self, value, /):\n        return 0\n\n'
  code+=$'    def fingerprint(self, value, /):\n        return value\n\n\n'
  code+=$'class Whole(Lacking):\n    def restore(self, value, mark, /):\n        pass\n\n\n'
  code+=$'Whole()\ntry:\n    Lacking()\nexcept TypeError as error:\n'
  code+=$'    if str(error) != "Lacking lacks restore of Checkpoints":\n'
  code+=$'        raise SystemExit(f"the kit said: {error}")\n'
  code+=$'else:\n    raise SystemExit("the kit built a stock that lacks restore")'

  run -0 --separate-stderr python -c "${code}"

  [[ -z "${output}" && -z "${stderr}" ]]
}

@test "a type checker reads the bases and the overloads of use that take a stock from the wheel" {
  local purelib
  # As in tests/use.bats, ty reads an empty venv, and finds purba on the search path.
  purelib=$(python -c 'import sysconfig; print(sysconfig.get_path("purelib"))')
  python -m venv empty
  printf '%s\n' 'from pathlib import Path' 'from purba import use' \
    'from stocks import Server, Users' '' '' \
    'def test_one(url: str = use(Server), users: Path = use(Users)) -> None:' '    pass' >good.py
  printf '%s\n' 'from pathlib import Path' 'from purba import use' 'from stocks import Server' \
    '' '' 'def test_one(url: Path = use(Server)) -> None:' '    pass' >bad.py

  run -0 ty check --python empty --extra-search-path "${purelib}" stocks.py good.py
  run -1 ty check --python empty --extra-search-path "${purelib}" bad.py

  [[ "${output}" == *'error[invalid-parameter-default]'* ]]
}

@test "a stock left changed blocks no stock of its name in another file of that name" {
  printf '%s\n' '[tool.purba]' 'pythonpath = ["."]' >pyproject.toml
  PYTHONPATH=pack run -4 --separate-stderr purba 'same/test_base.py | test_base.py'

  local changed='[stock-left-changed] Rows after restore at stocks.py:61'
  diff -u - <(printf '%s\n' "${output}") <<LINES
same/test_base.py::test_leaves passed
same/test_base.py::test_leaves project error: ${changed}
    expected  []
    reading   ['a']
test_base.py::test_own passed
2 cases: 2 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a stock left changed blocks a case that imports its file under another name" {
  PYTHONPATH=pack run -4 --separate-stderr purba 'test_name_long.py | test_name_short.py'

  local changed='[stock-left-changed] Kept after restore at stocks.py:61'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_name_long.py::test_long passed
test_name_long.py::test_long project error: ${changed}
    expected  []
    reading   ['a']
test_name_short.py::test_short blocked: test_name_long.py::test_long left Kept changed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a stock left changed blocks a case that reaches its file by another path" {
  ln -s pack linked
  PYTHONPATH=pack run -4 --separate-stderr purba 'test_name_dotted.py | test_name_short.py'

  local changed='[stock-left-changed] Kept after restore at stocks.py:61'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_name_dotted.py::test_dotted passed
test_name_dotted.py::test_dotted project error: ${changed}
    expected  []
    reading   ['a']
test_name_short.py::test_short blocked: test_name_dotted.py::test_dotted left Kept changed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a stock left changed blocks a later case, also when an input before it dropped its module" {
  PYTHONPATH=pack run -4 --separate-stderr purba test_name_early.py

  local changed='[stock-left-changed] Kept after restore at stocks.py:61'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_name_early.py::test_forgets passed
test_name_early.py::test_forgets project error: ${changed}
    expected  []
    reading   ['kept']
test_name_early.py::test_later blocked: test_name_early.py::test_forgets left Kept changed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a stock left unchecked blocks a later case, also when its case dropped its module" {
  PYTHONPATH=pack run -4 --separate-stderr purba test_name_unread.py

  local raised="Unread.fingerprint raised KeyError: 'rows' after restore"
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_name_unread.py::test_forgets passed
test_name_unread.py::test_forgets project error: ${raised}
    raised in fingerprint() at stocks.py:122
test_name_unread.py::test_later blocked: test_name_unread.py::test_forgets left Unread unchecked
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a stock left changed, whose module has no file, blocks each later case of it alone" {
  PYTHONPATH=pack run -4 --separate-stderr purba test_name_bare.py

  local changed='[stock-left-changed] Bare after restore at stocks.py:61'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_name_bare.py::test_leaves passed
test_name_bare.py::test_leaves project error: ${changed}
    expected  []
    reading   ['a']
test_name_bare.py::test_later blocked: test_name_bare.py::test_leaves left Bare changed
test_name_bare.py::test_other passed
3 cases: 2 passed, 1 blocked; 1 project error
rerun 1 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a stock left changed blocks no stock of its name in another class of its file" {
  PYTHONPATH=pack run -4 --separate-stderr purba test_name_nested.py

  local changed='[stock-left-changed] One.Rows after restore at stocks.py:61'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_name_nested.py::test_leaves passed
test_name_nested.py::test_leaves project error: ${changed}
    expected  []
    reading   ['a']
test_name_nested.py::test_other passed
2 cases: 2 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

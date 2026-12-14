#   the decisions, in docs/decisions: purba checks a stock's undo; fixtures undoes
#   stocks in reverse order; a replay undoes each stock. Each name is too long
#   for a line.
#
# The bases of a stock, in the modules of tests/stock. Each test runs a copy of
# that folder, since a stock writes its files and the log of its calls there.
# `PYTHONPATH=.` lets each module import the stocks of `stocks.py`. Each case
# matches the exit code and the whole stdout and stderr.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

setup() {
  cp -R "${BATS_TEST_DIRNAME}/stock/." "${BATS_TEST_TMPDIR:?set by bats}"
  cd "${BATS_TEST_TMPDIR}" || return
  export PYTHONPATH=.
}

@test "a case builds each stock in order, undoes each in reverse order, and passes" {
  run -0 --separate-stderr purba test_restore.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_restore.py::test_join passed
1 case: 1 passed
LINES
  diff -u - log.txt <<'LINES'
Server.sample
Users.__init__ url
Users.open
Users.fingerprint
Users.checkpoint
Users.restore
Users.fingerprint
Server.discard url
LINES
  [[ ! -s users.txt ]] || false
  [[ -z "${stderr}" ]]
}

@test "a stock left changed is a project error of its case, and blocks each later case of it" {
  run -4 --separate-stderr purba 'test_leak.py | test_through.py | test_twin.py'

  local by='test_leak.py::test_leak left Leaky changed'
  local changed="[stock-left-changed] Leaky after restore at stocks.py:61: ['a'] != []"
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_leak.py::test_leak passed
test_leak.py::test_leak project error: ${changed}
test_leak.py::test_later blocked: ${by}
test_leak.py::test_via blocked: ${by}
test_leak.py::test_plain passed
test_through.py::test_other_module blocked: ${by}
test_through.py::test_through_stock blocked: ${by}
test_through.py::test_other_stock passed
test_twin.py::test_twin passed
8 cases: 4 passed, 4 blocked; 1 project error
rerun 4 blocked: purba @.purba/failed.q
LINES
  # A blocked case builds no stock. Another stock of the module of Leaky runs, and so
  # does a class of that name in another module.
  diff -u - log.txt <<'LINES'
Leaky.open
Leaky.restore
Server.sample
Server.discard url
test_twin.Leaky.open
LINES
  [[ ! -e later && ! -e via && ! -e other && ! -e through ]] || false
  [[ -z "${stderr}" ]]
}

@test "a case that leaves its stock changed gets no replay" {
  run -1 --separate-stderr purba test_leak_replay.py

  local changed="[stock-left-changed] Leaky after restore at stocks.py:61: ['a'] != []"
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_leak_replay.py::test_leaks failed
    assert got == 3
      expected  3
      reading   2
test_leak_replay.py::test_leaks project error: ${changed}
1 case: 1 failed; 1 project error
rerun 1 failed: purba @.purba/failed.q
LINES
  diff -u - log.txt <<'LINES'
Leaky.open
Leaky.restore
LINES
  [[ -z "${stderr}" ]]
}

@test "each broken stock is a project error of each case that takes it, and no fixture runs" {
  run -4 --separate-stderr purba test_broken.py

  local both='Both subclasses Samples and Checkpoints'
  local neither='Neither subclasses Fingerprints, and neither Samples nor Checkpoints'
  local samples='[stock-without-fingerprints] BareSamples subclasses Samples and no Fingerprints'
  local orphan='the parameter url of Orphan has no default, and purba cannot see which fixture'
  orphan+=' builds it'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_broken.py::test_both project error: ${both}
test_broken.py::test_both_through_a_fixture project error: ${both}
test_broken.py::test_both_through_a_stock project error: ${both}
test_broken.py::test_neither project error: ${neither}
test_broken.py::test_bare_samples project error: ${samples}
test_broken.py::test_lacking project error: Lacking lacks restore of Checkpoints
test_broken.py::test_no_print project error: NoPrint lacks fingerprint of Fingerprints
test_broken.py::test_async project error: Async.sample is async
test_broken.py::test_async_open project error: AsyncOpen.open is async
test_broken.py::test_async_gen project error: AsyncGen.discard is async
test_broken.py::test_gen project error: Gen.restore yields
test_broken.py::test_gen_checkpoint project error: GenCheckpoint.checkpoint yields
test_broken.py::test_orphan project error: ${orphan}
test_broken.py::test_loop project error: a cycle of fixtures: Loop → Loop
test_broken.py::test_other passed
15 cases: 1 passed, 14 blocked; 14 project errors
rerun 14 blocked: purba @.purba/failed.q
LINES
  [[ ! -e touched ]] || false
  [[ -z "${stderr}" ]]
}

@test "a build that stops at a later input undoes each stock built before it" {
  run -4 --separate-stderr purba test_early.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_early.py::test_fixture_raises project error: boom raised ConnectionError: no
test_early.py::test_stock_raises project error: Late.open raised OSError: down
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q
LINES
  diff -u - log.txt <<'LINES'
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
  [[ ! -e called ]] || false
  [[ -z "${stderr}" ]]
}

@test "a restore that raises is a project error beside the outcome, and each other stock undoes" {
  run -4 --separate-stderr purba test_undo_raise.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_undo_raise.py::test_stuck passed
test_undo_raise.py::test_stuck project error: Stuck.restore raised OSError: database is locked
1 case: 1 passed; 1 project error
LINES
  diff -u - log.txt <<'LINES'
Server.sample
Server.discard url
LINES
  [[ -z "${stderr}" ]]
}

@test "a replay builds each stock again, and undoes it with no fingerprint after restore" {
  run -1 --separate-stderr purba test_replay.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_replay.py::test_replayed failed
    assert got == 3
      expected  3
      reading   2
1 case: 1 failed
rerun 1 failed: purba @.purba/failed.q
LINES
  diff -u - log.txt <<'LINES'
Server.sample
Users.__init__ url
Users.open
Users.fingerprint
Users.checkpoint
Users.restore
Users.fingerprint
Server.discard url
Server.sample
Users.__init__ url
Users.open
Users.fingerprint
Users.checkpoint
Users.restore
Server.discard url
LINES
  [[ ! -s users.txt ]] || false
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

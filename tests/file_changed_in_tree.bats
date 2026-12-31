#   the decision, in docs/decisions: purba checks a stock's undo, gives each case a
#   temporary directory of its own, and watches the tree. Its name is too long for a line.
#
# A case that makes, changes or removes a file in the folder where the run starts, in the
# modules of tests/file_changed_in_tree. Each test runs a copy of that folder. In each
# test, a case leaves a file, so its line shows that purba walked. Each run matches the
# exit code and the whole stdout and stderr.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

setup() {
  cp -R "${BATS_TEST_DIRNAME}/file_changed_in_tree" "${BATS_TEST_TMPDIR:?set by bats}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return
  line='project error: [file-changed-in-tree] the case'
  write='delete it, then write it in a temporary directory'
  repeats='--random-seed 81 repeats any random values of this run'
}

# bats removes the folder, and a test can lock one in it.
teardown() {
  chmod -R u+rwx "${BATS_TEST_TMPDIR}/run"
}

# Whether `output` is the text on stdin, and stderr is empty.
prints() {
  diff -u - <(printf '%s\n' "${output}") && [[ -z "${stderr}" ]]
}

@test "the line names each file by what the case did, and says how to undo it" {
  run -4 --separate-stderr purba test_words.py

  local temporary='in a temporary directory'
  prints <<LINES
test_words.py::test_makes_one passed
test_words.py::test_makes_one ${line} made made.txt: delete it, then write it ${temporary}
test_words.py::test_makes_two passed
test_words.py::test_makes_two ${line} made one.txt, two.txt: \
delete them, then write them ${temporary}
test_words.py::test_makes_five passed
test_words.py::test_makes_five ${line} made shelf/0.txt, shelf/1.txt, shelf/2.txt and 2 more: \
delete them, then write them ${temporary}
test_words.py::test_changes_one passed
test_words.py::test_changes_one ${line} changed shelf/emma.txt: \
put it back, then change a copy ${temporary}
test_words.py::test_changes_two passed
test_words.py::test_changes_two ${line} changed shelf/dune.txt, shelf/ulysses.txt: \
put them back, then change copies ${temporary}
test_words.py::test_removes_one passed
test_words.py::test_removes_one ${line} removed made.txt: \
put it back, then remove a copy ${temporary}
test_words.py::test_removes_two passed
test_words.py::test_removes_two ${line} removed one.txt, two.txt: \
put them back, then remove copies ${temporary}
test_words.py::test_makes_and_removes passed
test_words.py::test_makes_and_removes ${line} made made.txt, and removed shelf/0.txt: \
undo this, then do it ${temporary}
test_words.py::test_does_each passed
test_words.py::test_does_each ${line} made new.txt, and changed shelf/emma.txt, \
and removed shelf/dune.txt: undo this, then do it ${temporary}
test_words.py::test_makes_three passed
test_words.py::test_makes_three ${line} made shelf/a.txt, shelf/b.txt, shelf/c.txt: \
delete them, then write them ${temporary}
test_words.py::test_removes_four passed
test_words.py::test_removes_four ${line} removed shelf/1.txt, shelf/2.txt, shelf/3.txt \
and 1 more: put them back, then remove copies ${temporary}
test_words.py::test_makes_folders passed
test_words.py::test_makes_folders ${line} made folder/a.txt: ${write}
12 cases: 12 passed; 12 project errors
rerun 12 project errors: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "the walk starts at the folder where the run starts, and not at the root" {
  cd below

  run -4 --separate-stderr purba below/test_below.py

  prints <<LINES || false
below/test_below.py::test_makes_two passed
below/test_below.py::test_makes_two ${line} made here.txt: ${write}
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -e ../above.txt ]]
}

@test "a row names each fixture that the case took, also when no code of purba ran after it" {
  run -4 --separate-stderr purba test_fixtures.py

  prints <<LINES
test_fixtures.py::test_returns passed
test_fixtures.py::test_returns ${line} made sales.csv: ${write}
    the case took sales, report
test_fixtures.py::test_ends raised: its process exited 3 before its outcome
    ⚠ line 41 reads the private name _exit
test_fixtures.py::test_ends ${line} made ended.csv, and changed sales.csv: \
undo this, then do it in a temporary directory
    the case took Prices, sales, report
test_fixtures.py::test_is_not_called project error: broken raised OSError: the disk is full
    raised in broken() at test_fixtures.py:30
test_fixtures.py::test_is_not_called ${line} made broken.csv: ${write}
    the case took sales, broken
3 cases: 1 passed, 1 raised, 1 blocked; 4 project errors
rerun 1 raised, 1 blocked, 3 project errors: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "a case keeps its outcome beside the line, and the next case gets no line for its file" {
  run -1 --separate-stderr purba test_outcomes.py

  prints <<LINES
test_outcomes.py::test_passes passed
test_outcomes.py::test_passes ${line} made passed.txt: ${write}
test_outcomes.py::test_fails failed
    assert got == 2
      expected  2
      reading   1
test_outcomes.py::test_fails ${line} made failed.txt: ${write}
test_outcomes.py::test_raises raised: ValueError: no
test_outcomes.py::test_raises ${line} made raised.txt: ${write}
test_outcomes.py::test_next passed
4 cases: 2 passed, 1 failed, 1 raised; 3 project errors
rerun 1 failed, 1 raised, 3 project errors: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "an interrupted case gets the line of the file that it leaves" {
  run -143 --separate-stderr purba test_interrupt.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_interrupt.py::test_stops interrupted
test_interrupt.py::test_stops ${line} made stopped.txt: ${write}
1 case: 1 interrupted; 1 project error
rerun: purba test_interrupt.py --random-seed 81
${repeats}
LINES
  [[ "${stderr}" == 'purba: interrupt: SIGTERM; a second interrupt exits at once' ]]
}

@test "a file that the end of a case makes charges that case, and not the next one" {
  run -4 --separate-stderr purba test_late.py

  prints <<LINES
test_late.py::test_makes_late passed
test_late.py::test_makes_late ${line} made late.txt: ${write}
test_late.py::test_next passed
2 cases: 2 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "a case gets the line when the process of its module ended first" {
  run -4 --separate-stderr purba test_orphan.py

  prints <<LINES
test_orphan.py::test_ends_the_module passed
test_orphan.py::test_ends_the_module ${line} made orphan.txt: ${write}
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "no replay follows the line, and each replay follows a suppressed one" {
  run -4 --separate-stderr purba test_replays.py

  prints <<LINES || false
test_replays.py::test_charged passed
test_replays.py::test_charged ${line} made charged.txt: ${write}
test_replays.py::test_suppressed passed
    ⚠ suppressed [file-changed-in-tree] the case made suppressed.txt: ${write}
      reason: the next run reads the file
2 cases: 2 passed; 1 project error; 1 suppressed
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  diff -u - ../charged <<<'run' || false
  diff -u - ../suppressed <<<$'run\nrun'
}

@test "a file that only a replay leaves stays, and charges neither its case nor the next one" {
  run -4 --separate-stderr purba test_replay_leaves.py

  prints <<LINES || false
test_replay_leaves.py::test_replayed passed
test_replay_leaves.py::test_next passed
test_replay_leaves.py::test_makes passed
test_replay_leaves.py::test_makes ${line} made made.txt: ${write}
3 cases: 3 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -e scratch.txt ]]
}

@test "a file that a module writes as it loads charges no case, in whichever process it loads" {
  run -4 --separate-stderr purba loads

  prints <<LINES
loads/test_first.py::test_next passed
loads/test_first.py::test_makes passed
loads/test_first.py::test_makes ${line} made made.txt: ${write}
loads/test_raises.py::test_next project error: ValueError: a second load
loads/test_second.py::test_next passed
loads/test_third.py::test_next passed
loads/test_third.py::test_makes passed
loads/test_third.py::test_makes ${line} made own.txt: ${write}
6 cases: 5 passed, 1 blocked; 3 project errors
rerun 1 blocked, 2 project errors: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "a file that the load of a case makes and its end removes charges no case" {
  run -4 --separate-stderr purba test_server.py

  prints <<LINES
test_server.py::test_replays passed
test_server.py::test_reads passed
test_server.py::test_makes passed
test_server.py::test_makes ${line} made made.txt: ${write}
3 cases: 3 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "a file that the load of a case changed charges no case, whoever writes it next" {
  echo light >settings

  run -4 --separate-stderr purba test_settings.py

  prints <<LINES
test_settings.py::test_reads passed
test_settings.py::test_changes passed
test_settings.py::test_makes passed
test_settings.py::test_makes ${line} made made.txt: ${write}
3 cases: 3 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "a file of a load that ends its own process charges no case" {
  run -4 --separate-stderr purba test_ends.py

  prints <<LINES
test_ends.py::test_next raised: its process exited 3 before its outcome
test_ends.py::test_makes passed
test_ends.py::test_makes ${line} made made.txt: ${write}
2 cases: 1 passed, 1 raised; 1 project error
rerun 1 raised, 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "the end of a case that a stock blocks charges no later case" {
  run -4 --separate-stderr purba test_blocked.py

  prints <<LINES
test_blocked.py::test_leaves passed
test_blocked.py::test_leaves project error: [stock-left-changed] \
Drawer after restore at test_blocked.py:22
    expected  ()
    reading   (1,)
test_blocked.py::test_takes blocked: test_blocked.py::test_leaves left Drawer changed
test_blocked.py::test_next passed
test_blocked.py::test_makes passed
test_blocked.py::test_makes ${line} made made.txt: ${write}
4 cases: 3 passed, 1 blocked; 2 project errors
rerun 1 blocked, 2 project errors: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "a process that a load forks sends purba on no walk" {
  run -4 --separate-stderr purba test_forks.py

  output=$(sed -E 's/pid [0-9]+/pid N/' <<<"${output}")
  prints <<LINES
test_forks.py::test_makes passed
test_forks.py::test_makes project error: [process-left-alive] the load of test_forks.py \
left a process alive in the case (pid N: a fork of the case's process), which is ended
test_forks.py::test_makes ${line} made made.txt: ${write}
1 case: 1 passed; 2 project errors
rerun 2 project errors: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

# Runs purba on `$1`, whose load in the process of its first case stops purba, and lets
# purba go on once that case had the time to go on without it.
goes_on() {
  PYTHONPATH=. purba "$1" &
  local purba=$! state
  while state=$(ps -o state= -p "${purba}") && [[ "${state}" != [TZ]* ]]; do sleep 0.05; done
  sleep 0.5
  kill -CONT "${purba}"
  wait "${purba}"
}

@test "a case that loads its module waits for the walk, so its own file charges it" {
  run -4 --separate-stderr goes_on test_waits.py

  prints <<LINES
test_waits.py::test_makes passed
test_waits.py::test_makes ${line} made own.txt: ${write}
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "a case that dies while it waits for the walk blocks no later case" {
  run -4 --separate-stderr goes_on test_dies.py

  prints <<LINES
test_dies.py::test_dies raised: its process died by SIGALRM
test_dies.py::test_next passed
test_dies.py::test_next ${line} made next.txt: ${write}
2 cases: 1 passed, 1 raised; 1 project error
rerun 1 raised, 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "the walk passes by a virtual environment, __pycache__ and .purba, and reads .git" {
  mkdir -p sub/tools/lib sub/__pycache__ .purba .git
  touch sub/tools/pyvenv.cfg

  run -4 --separate-stderr purba test_passes_by.py

  prints <<LINES
test_passes_by.py::test_makes_five passed
test_passes_by.py::test_makes_five ${line} made .git/made: ${write}
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "the walk reads the folder where the run starts, though it is a virtual environment" {
  touch pyvenv.cfg

  run -4 --separate-stderr purba test_words.py::test_makes_one

  prints <<LINES
test_words.py::test_makes_one passed
test_words.py::test_makes_one ${line} made made.txt: ${write}
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "the files that purba's own stdout and stderr go to charge no case" {
  run -4 bash -c 'purba test_prints.py >out.txt 2>err.txt'

  diff -u - out.txt <<LINES || false
to stdout
test_prints.py::test_prints passed
test_prints.py::test_makes passed
test_prints.py::test_makes ${line} made made.txt: ${write}
2 cases: 2 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  diff -u - err.txt <<<'to stderr'
}

@test "a file in the temporary directory of a case charges no case, though that is in the tree" {
  mkdir tmp

  run -4 --separate-stderr env TMPDIR="${PWD}/tmp" purba test_temporary.py

  prints <<LINES
test_temporary.py::test_writes_in_its_directory passed
test_temporary.py::test_makes passed
test_temporary.py::test_makes ${line} made made.txt: ${write}
2 cases: 2 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "a temporary directory in the tree that purba cannot remove gives one line" {
  local user
  user=$(id -u)
  [[ "${user}" != 0 ]] || skip "no lock stops root"
  mkdir tmp

  run -4 --separate-stderr env TMPDIR="${PWD}/tmp" purba test_keeps.py

  output=$(sed -E 's#/[^ ]*/purba-[A-Za-z0-9]{6}#DIRECTORY#' <<<"${output}")
  prints <<LINES
test_keeps.py::test_locks passed
test_keeps.py::test_locks project error: [temporary-directory-left] the case left box/key \
in its temporary directory DIRECTORY, and purba cannot remove it: Permission denied; \
remove it in the act, or unlock its folder there
test_keeps.py::test_makes passed
test_keeps.py::test_makes ${line} made made.txt: ${write}
2 cases: 2 passed; 2 project errors
rerun 2 project errors: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "a file in a folder that a case locks or unlocks charges no case" {
  run -4 --separate-stderr purba test_locks.py

  prints <<LINES
test_locks.py::test_locks passed
test_locks.py::test_next passed
test_locks.py::test_next ${line} made made.txt: ${write}
test_locks.py::test_unlocks passed
test_locks.py::test_locks_all_but_the_names passed
test_locks.py::test_unlocks_again passed
5 cases: 5 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "a case that makes a folder a virtual environment gets no line for the files in it" {
  run -4 --separate-stderr purba test_environment.py

  prints <<LINES
test_environment.py::test_makes_an_environment passed
test_environment.py::test_next passed
test_environment.py::test_next ${line} made made.txt: ${write}
2 cases: 2 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "a link is a file of its own, and the walk does not follow it" {
  mkdir ../outside
  touch ../outside.txt
  ln -s ../outside.txt old

  run -4 --separate-stderr purba test_link.py

  prints <<LINES || false
test_link.py::test_links passed
test_link.py::test_links ${line} made dangling, link: \
delete them, then write them in a temporary directory
test_link.py::test_writes_behind_the_links passed
2 cases: 2 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  diff -u - ../outside.txt < <(printf 'longer') || false
  [[ -e ../outside/made.txt ]]
}

@test "a case that puts each file back with its time gets no line" {
  run -4 --separate-stderr purba test_puts_back.py

  prints <<LINES
test_puts_back.py::test_copies_the_old_file passed
test_puts_back.py::test_renames_and_locks passed
test_puts_back.py::test_removes_what_it_makes passed
test_puts_back.py::test_puts_the_time_alone_back passed
test_puts_back.py::test_puts_the_time_alone_back ${line} changed shelf/emma.txt: \
put it back, then change a copy in a temporary directory
4 cases: 4 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "a stock in the tree charges its case, though its restore puts the text back" {
  run -4 --separate-stderr purba test_stock.py

  prints <<LINES
test_stock.py::test_adds passed
test_stock.py::test_adds ${line} changed rows.txt: \
put it back, then change a copy in a temporary directory
    the case took Rows
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

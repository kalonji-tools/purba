#   the decisions, in docs/decisions: purba puts a case's temporary directory back after
#   each fork that reads an expectation alone, and purba checks a stock's undo, gives
#   each case a temporary directory of its own, and watches the tree. Their names are too
#   long for a line.
#
# The temporary directory of a case, in the modules of tests/temporary_directory. Each
# test runs `run`, a copy of that folder, with the empty folder `tmp` beside it as `TMPDIR`.
# A module counts its runs in the files `*.runs` beside `run` too, since the walk of the
# tree charges a case with a file that it makes in `run`. Each run matches the exit code and
# the whole stdout and stderr, and `DIRECTORY` stands for the directory of a case.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

setup() {
  cp -R "${BATS_TEST_DIRNAME}/temporary_directory" "${BATS_TEST_TMPDIR:?set by bats}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return
  mkdir ../tmp
  export TMPDIR="${BATS_TEST_TMPDIR}/tmp"
}

# Ends the child of a replay, if it still runs, and unlocks what a test left, so that bats
# can remove the folder.
teardown() {
  touch "${BATS_TEST_TMPDIR}/stop"
  chmod -R u+rwx "${BATS_TEST_TMPDIR}"
}

# Root removes a file from a locked folder, and reads a file that nobody can read.
needs_locks() {
  local user
  user=$(id -u)
  [[ "${user}" != 0 ]] || skip "no lock stops root"
}

# Whether `output` is the text on stdin, and stderr is empty.
prints() {
  local shown
  shown=$(sed -E "s#${TMPDIR}/purba-[A-Za-z0-9]{6}#DIRECTORY#g" <<<"${output}")
  diff -u - <(printf '%s\n' "${shown}") && [[ -z "${stderr}" ]]
}

# Whether `TMPDIR` holds <count> entries.
stay() {
  local count=$1 entries
  find "${TMPDIR}" -mindepth 1 -maxdepth 1 >entries.txt || return
  entries=$(wc -l <entries.txt)
  [[ "${entries}" -eq "${count}" ]] || {
    echo "${entries} entries stay, and not ${count}"
    return 1
  }
}

# Whether `<name>.runs` counts <count> runs.
ran() {
  local name=$1 count=$2 runs
  runs=$(wc -l <"../${name}.runs")
  [[ "${runs}" -eq "${count}" ]] || {
    echo "${name} ran ${runs} times, and not ${count}"
    return 1
  }
}

# Whether `seen.txt` names <count> different directories, each made by purba in `TMPDIR`.
seen() {
  local count=$1 directory directories
  while read -r directory; do
    [[ "${directory}" == "${TMPDIR}"/purba-?????? ]] || {
      echo "${directory} is no directory of a case"
      return 1
    }
  done <../seen.txt
  sort -u ../seen.txt >unique.txt
  directories=$(wc -l <unique.txt)
  [[ "${directories}" -eq "${count}" ]] || {
    echo "the cases saw ${directories} directories, and not ${count}"
    return 1
  }
}

@test "each case has a directory of its own, which Python and a child process read" {
  run -0 --separate-stderr purba test_own.py

  prints <<LINES || false
test_own.py::test_one passed
test_own.py::test_two passed
2 cases: 2 passed
LINES
  seen 2 || false
  stay 0
}

@test "where TMPDIR takes no directory, purba makes one in the next folder that Python tries" {
  local folder=${TMPDIR}

  run -0 --separate-stderr env TMPDIR=/missing TEMP="${folder}" purba test_late.py

  prints <<LINES || false
test_late.py::test_late passed
1 case: 1 passed
LINES
  seen 1 || false

  run -0 --separate-stderr env TMPDIR=/missing TEMP=/missing TMP="${folder}" purba test_late.py

  prints <<LINES || false
test_late.py::test_late passed
1 case: 1 passed
LINES
  seen 2 || false
  stay 0
}

@test "where TMPDIR is a relative path, the directory has an absolute one" {
  mkdir tmp
  run -0 --separate-stderr env TMPDIR=tmp purba test_relative.py

  prints <<LINES || false
test_relative.py::test_moves passed
1 case: 1 passed
LINES
  TMPDIR=$(pwd -P)/tmp
  seen 1 || false
  stay 0
}

@test "the directory is there from the first input of a case until its process ended" {
  run -0 --separate-stderr purba test_around.py

  prints <<LINES || false
test_around.py::test_a_fixture_builds_in_the_directory passed
test_around.py::test_writes_as_it_ends passed
2 cases: 2 passed
LINES
  [[ -e ../wrote ]] || false
  stay 0
}

@test "a case leaves no directory, however it ends" {
  run -1 --separate-stderr purba test_ends.py

  prints <<LINES || false
test_ends.py::test_passes passed
test_ends.py::test_fails failed
    assert got == 2
      expected  2
      reading   1
test_ends.py::test_raises raised: ValueError: invalid literal for int() with base 10: 'x'
test_ends.py::test_exits raised: its process exited 0 before its outcome
    ⚠ line 25 reads the private name _exit
test_ends.py::test_is_killed raised: its process died by SIGKILL
test_ends.py::test_is_killed_after_the_copy raised: its process died by SIGKILL
6 cases: 1 passed, 1 failed, 4 raised
rerun 1 failed, 4 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  stay 0
}

@test "a file that a reading alone writes reaches no other reading" {
  run -4 --separate-stderr purba test_rows.py

  prints <<LINES || false
test_rows.py::test_both_write project error: [readings-differ] assert append(row) == 2 \
holds after the expectations before it, and not when read alone
test_rows.py::test_only_the_second_writes passed
test_rows.py::test_the_second_and_the_third_write passed
3 cases: 2 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  stay 0
}

@test "purba puts the directory back after a fork that a wait of the test took" {
  run -4 --separate-stderr purba test_reaped.py

  local took='a wait in the test or its module took the process that purba forked'
  took+=' to read assert remove(row) == "gone" alone'
  prints <<LINES || false
test_reaped.py::test_takes_the_fork project error: [reaped] ${took}; leave purba's children unwaited
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  stay 0
}

@test "purba puts back each link, mode, time and lock, and the working directory" {
  run -0 --separate-stderr purba test_kept.py

  prints <<LINES || false
test_kept.py::test_a_link_to_nothing passed
test_kept.py::test_a_link_to_a_folder_outside passed
test_kept.py::test_a_link_that_stays passed
test_kept.py::test_the_mode_and_the_time_of_a_file passed
test_kept.py::test_the_group_of_a_file passed
test_kept.py::test_the_time_of_the_last_read passed
test_kept.py::test_the_mode_and_the_time_of_a_folder passed
test_kept.py::test_the_mode_and_the_time_of_the_directory passed
test_kept.py::test_a_folder_that_a_with_locks passed
test_kept.py::test_a_working_directory_inside passed
10 cases: 10 passed
LINES
  stay 0 || false
  [[ -e outside/kept ]]
}

@test "purba makes a directory again that a reading alone removes" {
  run -0 --separate-stderr purba test_removed.py

  prints <<LINES || false
test_removed.py::test_a_reading_removes_the_directory passed
test_removed.py::test_the_act_removes_the_directory passed
2 cases: 2 passed
LINES
  stay 0
}

@test "purba removes a link in the place of the directory, and leaves what the link names" {
  run -0 --separate-stderr purba test_swapped.py

  prints <<LINES || false
test_swapped.py::test_a_reading_swaps_the_directory passed
test_swapped.py::test_the_act_swaps_the_directory passed
test_swapped.py::test_a_file_in_the_place_of_the_directory passed
3 cases: 3 passed
LINES
  stay 0 || false
  [[ -e outside/kept ]]
}

@test "a case whose directory purba cannot copy reads each later expectation by a replay" {
  run -0 --separate-stderr purba test_kinds.py

  prints <<LINES || false
test_kinds.py::test_a_file passed
test_kinds.py::test_a_hard_link passed
test_kinds.py::test_a_hole passed
test_kinds.py::test_a_pipe passed
test_kinds.py::test_a_socket passed
5 cases: 5 passed
LINES
  ran file 1 || false
  ran hard_link 2 || false
  ran hole 2 || false
  ran pipe 2 || false
  ran socket 2 || false
  stay 0
}

@test "a case replays too when nobody can read a file, or enter its working directory again" {
  needs_locks
  run -0 --separate-stderr purba test_unreadable.py

  prints <<LINES || false
test_unreadable.py::test_a_file_that_nobody_reads passed
test_unreadable.py::test_a_working_directory_that_nobody_enters passed
2 cases: 2 passed
LINES
  ran unreadable 2 || false
  ran closed 2 || false
  stay 0
}

@test "a case replays too when its working directory is gone" {
  run -0 --separate-stderr purba test_gone.py

  prints <<LINES || false
test_gone.py::test_a_working_directory_that_is_gone passed
test_gone.py::test_one_outside_the_temporary_directory passed
2 cases: 2 passed
LINES
  ran gone 2 || false
  ran outside 2 || false
  stay 0
}

@test "a live child keeps the file that it holds, and a replay ends its child" {
  run -0 --separate-stderr purba test_child.py

  prints <<LINES || false
test_child.py::test_a_child_that_logs passed
test_child.py::test_a_child_beside_a_folder_that_is_gone passed
test_child.py::test_a_child_of_a_replay passed
3 cases: 3 passed
LINES
  ran beside 1 || false
  stay 0
}

@test "a directory that purba cannot remove is a breach, and the case keeps its outcome" {
  needs_locks
  run -1 --separate-stderr purba test_left.py

  local left='project error: [temporary-directory-left] the case left'
  local denied='in its temporary directory DIRECTORY, and purba cannot remove it: Permission denied'
  prints <<LINES || false
test_left.py::test_passes passed
test_left.py::test_passes ${left} box/key ${denied}; \
remove it in the act, or unlock its folder there
test_left.py::test_fails failed
    assert box.name == "chest"
      expected  'chest'
      reading   'box'
test_left.py::test_fails ${left} box/key ${denied}; \
remove it in the act, or unlock its folder there
test_left.py::test_unlisted passed
test_left.py::test_unlisted ${left} box ${denied}; \
remove it in the act, or unlock it there
test_left.py::test_a_link_in_a_locked_folder passed
test_left.py::test_a_link_in_a_locked_folder ${left} box/link ${denied}; \
remove it in the act, or unlock its folder there
test_left.py::test_locks_the_directory_itself passed
test_left.py::test_locks_the_directory_itself ${left} DIRECTORY ${denied}; \
remove it in the act, or unlock it there
5 cases: 4 passed, 1 failed; 5 project errors
rerun 1 failed, 5 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  stay 5 || false
  # No replay follows the breach.
  ran passes 1 || false
  ran fails 1
}

@test "a directory of a replay that purba cannot remove is a breach, and no replay follows" {
  needs_locks
  run -4 --separate-stderr purba test_replay_left.py

  local left='project error: [temporary-directory-left] the case left DIRECTORY'
  left+=' in its temporary directory DIRECTORY, and purba cannot remove it: Permission denied;'
  left+=' remove it in the act, or unlock its folder there'
  prints <<LINES || false
test_replay_left.py::test_a_replay_leaves_its_directory passed
test_replay_left.py::test_a_replay_leaves_its_directory ${left}
    as purba ran the test again, for assert len(got) == 6 alone
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  ran left 2 || false
  stay 1
}

@test "a suppressed breach is a warning, and each replay runs" {
  needs_locks
  run -0 --separate-stderr purba test_suppressed.py

  local denied='in its temporary directory DIRECTORY, and purba cannot remove it: Permission denied'
  prints <<LINES || false
test_suppressed.py::test_suppressed passed
    ⚠ suppressed [temporary-directory-left] the case left box/key ${denied}; \
remove it in the act, or unlock its folder there
      reason: the driver keeps its box
1 case: 1 passed; 1 suppressed
LINES
  ran suppressed 2 || false
  # The directory of the case, and that of its replay.
  stay 2
}

@test "each replay has a directory of its own, and unlocks it at the end of its with" {
  run -0 --separate-stderr purba test_replayed.py

  prints <<LINES || false
test_replayed.py::test_makes_a_new_file passed
test_replayed.py::test_unlocks_its_folder passed
2 cases: 2 passed
LINES
  ran makes 3 || false
  ran unlocks 2 || false
  stay 0
}

@test "a put-back that fails takes the place of the outcome, and purba forks no more" {
  run -4 --separate-stderr purba test_not_back.py

  local breach='project error: [temporary-directory-changed-in-reading]'
  local changed='changed the case'\''s temporary directory as purba read it alone, and'
  changed+=' purba cannot put DIRECTORY.first back:'
  changed+=' No such file or directory; make that change in the act'
  prints <<LINES || false
test_not_back.py::test_would_pass ${breach} assert drop_the_copy() == "dropped" ${changed}
test_not_back.py::test_would_fail ${breach} assert drop_the_copy() == "dropped" ${changed}
test_not_back.py::test_would_differ ${breach} assert drop_and_add(seen) == 2 ${changed}
test_not_back.py::test_would_raise ${breach} assert drop_both(row) == "dropped" ${changed}
4 cases: 4 blocked; 4 project errors
rerun 4 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  # Only the reading in order reads the third expectation.
  ran third 1 || false
  stay 0
}

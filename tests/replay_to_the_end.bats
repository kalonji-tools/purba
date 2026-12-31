#   the decision, in docs/decisions: a replay runs to the end of its test and undoes each
#   stock, and what it leaves is a breach of its case. Its name is too long for a line.
#
# A replay that goes on after its reading, in the modules of tests/replay_to_the_end. Each
# test runs `run`, a copy of that folder, with the empty folder `tmp` beside it as `TMPDIR`.
# A module counts its runs in the files `*.runs`, and names its processes in `pids`, beside
# `run` too, since the walk of the tree charges a case with a file that it makes in `run`.
# Each run matches the exit code and the whole stdout and stderr, where `N` stands for each
# pid, and `DIRECTORY` for the temporary directory of a replay.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

setup() {
  cp -R "${BATS_TEST_DIRNAME}/replay_to_the_end" "${BATS_TEST_TMPDIR:?set by bats}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return
  mkdir ../tmp
  export PYTHONPATH=. TMPDIR="${BATS_TEST_TMPDIR}/tmp"
  repeats='--random-seed 81 repeats any random values of this run'
}

# Ends each process that a test left, and unlocks each folder, so that bats can remove them.
teardown() {
  local pid
  if [[ -e ../pids ]]; then
    while read -r pid; do
      kill -KILL "${pid}" 2>/dev/null || true
    done <../pids
  fi
  chmod -R u+rwx "${BATS_TEST_TMPDIR}"
}

# Whether `output` is the text on stdin, and stderr is empty.
prints() {
  local shown
  shown=$(
    sed -E "s/pid [0-9]+/pid N/g; s#${TMPDIR}/purba-[A-Za-z0-9]{6}#DIRECTORY#g" <<<"${output}"
  )
  diff -u - <(printf '%s\n' "${shown}") && [[ -z "${stderr}" ]]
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

# Whether `pids` names <count> processes, and each of them ended.
gone() {
  local count=$1 pid
  while read -r pid; do
    count=$((count - 1))
    ! kill -0 "${pid}" 2>/dev/null || {
      echo "the process ${pid} is alive"
      return 1
    }
  done <../pids
  [[ "${count}" -eq 0 ]] || {
    echo "the runs started ${count} processes fewer than that"
    return 1
  }
}

@test "a server that a with stops in a replay leaves its port to the next test" {
  run -0 --separate-stderr purba test_server.py

  prints <<LINES || false
test_server.py::test_stops_its_server passed
test_server.py::test_takes_the_port_of_each_run passed
2 cases: 2 passed
LINES
  gone 2
}

@test "a replay runs the atexit functions of its test" {
  run -0 --separate-stderr purba test_atexit.py

  prints <<LINES
test_atexit.py::test_removes_its_file_at_exit passed
test_atexit.py::test_next passed
2 cases: 2 passed
LINES
}

@test "a replay leaves the with of its test before it restores a stock" {
  run -0 --separate-stderr purba test_restore.py

  prints <<LINES
test_restore.py::test_adds_a_user passed
1 case: 1 passed
LINES
}

@test "a replay waits for each thread that is no daemon" {
  run -0 --separate-stderr purba test_thread.py

  prints <<LINES || false
test_thread.py::test_leaves_a_thread passed
1 case: 1 passed
LINES
  # The case, and the replay of each later expectation.
  ran late 3
}

@test "purba ends a process that only a replay leaves, names the expectation, and stops" {
  run -4 --separate-stderr purba test_process.py

  local module='test_process.py::test_a_replay_leaves_a_process'
  prints <<LINES || false
${module} passed
${module} project error: [process-left-alive] the case left a process alive (pid N: sleep 20), \
which is ended
    as purba ran the test again, for assert pid > 1 alone
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  ran process 2 || false
  gone 2
}

@test "a file that only a replay leaves charges its case, and not the next one" {
  run -4 --separate-stderr purba test_file.py

  prints <<LINES || false
test_file.py::test_a_replay_leaves_a_file passed
test_file.py::test_a_replay_leaves_a_file project error: [file-changed-in-tree] the case made \
cache.txt: delete it, then write it in a temporary directory
test_file.py::test_next passed
2 cases: 2 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  ran file 3
}

@test "a file that only a replay leaves names the expectation where each replay loads the module" {
  run -4 --separate-stderr purba test_loads_again.py

  local module='test_loads_again.py::test_a_replay_leaves_a_file'
  prints <<LINES || false
${module} passed
${module} project error: [file-changed-in-tree] the case made cache.txt: delete it, then write it \
in a temporary directory
    as purba ran the test again, for assert path.read_text() == "a" alone
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  # A file ends no replay, and the case gets one line.
  ran loads 3
}

@test "a file that the load of a replay writes charges no case" {
  run -0 --separate-stderr purba test_load_writes.py

  prints <<LINES || false
test_load_writes.py::test_replays passed
1 case: 1 passed
LINES
  # The load of the case, and that of its replay, wrote it.
  local loads
  loads=$(wc -l <loads.txt)
  [[ "${loads}" -ge 2 ]]
}

@test "a process that ends the replays hides no file, and the next test gets no line" {
  run -4 --separate-stderr purba test_two_kinds.py

  local module='test_two_kinds.py::test_a_replay_leaves_both'
  prints <<LINES || false
${module} passed
${module} project error: [process-left-alive] the case left a process alive (pid N: sleep 20), \
which is ended
    as purba ran the test again, for assert run > -1 alone
${module} project error: [file-changed-in-tree] the case made cache.txt: delete it, then write it \
in a temporary directory
test_two_kinds.py::test_next passed
2 cases: 2 passed; 2 project errors
rerun 2 project errors: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  ran kinds 2 || false
  gone 1
}

@test "a file that only an extra run leaves charges its case, and not the next one" {
  run -4 --separate-stderr purba test_extra.py

  prints <<LINES
test_extra.py::test_differs project error: [readings-differ] assert len(SEEN) == 1 holds after \
the expectations before it, and not when read alone
test_extra.py::test_differs project error: [file-changed-in-tree] the case made extra.txt: \
delete it, then write it in a temporary directory
test_extra.py::test_next passed
2 cases: 1 passed, 1 blocked; 2 project errors
rerun 1 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "a folder that only a replay leaves locked names the expectation, and purba stops" {
  local user
  user=$(id -u)
  [[ "${user}" != 0 ]] || skip "no lock stops root"
  run -4 --separate-stderr purba test_directory.py

  local module='test_directory.py::test_a_replay_leaves_a_lock'
  prints <<LINES || false
${module} passed
${module} project error: [temporary-directory-left] the case left box/key in its temporary \
directory DIRECTORY, and purba cannot remove it: Permission denied; remove it in the act, or \
unlock its folder there
    as purba ran the test again, for assert box.is_dir() is True alone
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  ran directory 2
}

@test "a process that the case and its replay both leave gives one line, and each is ended" {
  run -4 --separate-stderr purba test_both.py

  local left='[process-left-alive] the case left a process alive (pid N: sleep 20), which is ended'
  prints <<LINES || false
test_both.py::test_each_run_leaves_one passed
test_both.py::test_each_run_leaves_one project error: ${left}
test_both.py::test_says_why passed
    ⚠ suppressed ${left}
      reason: the daemon ends by itself
2 cases: 2 passed; 1 project error; 1 suppressed
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  # The process of the first replay ends the replays, unless the test suppresses its line.
  ran both 2 || false
  ran suppressed 3 || false
  gone 5
}

@test "processes that only replays leave give one line under a suppression, and each is ended" {
  run -0 --separate-stderr purba test_only_replays.py

  prints <<LINES || false
test_only_replays.py::test_only_replays_leave_one passed
    ⚠ suppressed [process-left-alive] the case left a process alive (pid N: sleep 20), \
which is ended
      reason: the daemon ends by itself
1 case: 1 passed; 1 suppressed
LINES
  ran only 3 || false
  gone 2
}

@test "a process that the load of a replay leaves is ended" {
  run -4 --separate-stderr purba test_load_leaves.py

  local left='[process-left-alive] the load of test_load_leaves.py left a process alive in the case'
  prints <<LINES || false
test_load_leaves.py::test_leaves passed
test_load_leaves.py::test_leaves project error: ${left} (pid N: sleep 20), which is ended
test_load_leaves.py::test_says_why passed
    ⚠ suppressed ${left} (pid N: sleep 20), which is ended
      reason: the daemon ends by itself
2 cases: 2 passed; 1 project error; 1 suppressed
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  ran leaves 2 || false
  ran why 3 || false
  # The first load, in the zygote, and the load of each run.
  gone 6
}

@test "a warning, a raise, a thread's error or a hook after a replay's reading prints nothing" {
  run -0 --separate-stderr purba test_quiet.py

  prints <<LINES || false
test_quiet.py::test_a_replay_is_loud_after_its_reading passed
test_quiet.py::test_a_replay_raises_after_its_reading passed
2 cases: 2 passed
LINES
  [[ -e ../after ]] || false
  [[ -e ../raised ]]
}

@test "a replay's reading counts, though a with swallows its raise or a raise follows it" {
  run -1 --separate-stderr purba test_with.py

  prints <<LINES
test_with.py::test_a_with_swallows_the_raise passed
test_with.py::test_a_with_swallows_the_raise project error: [not-repeatable] \
assert late(run) == 1 holds, and raises when purba runs the test again
test_with.py::test_a_raise_follows_a_reading_that_fails failed
    assert one == 2
      expected  2
      reading   1
2 cases: 1 passed, 1 failed; 1 project error
rerun 1 failed, 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
}

@test "a replay whose reading reaches an assert runs on to the end of its test" {
  run -4 --separate-stderr purba test_asserts.py

  prints <<LINES || false
test_asserts.py::test_a_replay_asserts_in_its_reading project error: [assert-in-reading] \
assert checked(run) == 1 reaches an assert when read alone, and only an expectation asserts
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -e ../after ]]
}

@test "a replay that ends itself after its reading counts as one that raised" {
  run -4 --separate-stderr purba test_ends.py

  prints <<LINES || false
test_ends.py::test_a_replay_ends_itself passed
test_ends.py::test_a_replay_ends_itself project error: [not-repeatable] assert run < 9 holds, \
and raises when purba runs the test again
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  # The case, its replay, and the first extra run.
  ran ends 3
}

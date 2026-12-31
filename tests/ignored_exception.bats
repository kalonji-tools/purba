#   the decision:
# docs/decisions/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error.md
#
# An exception that no code can catch, since CPython called the function that raised it, in
# the modules of tests/ignored_exception. A thread that `_thread` starts has its tests in
# tests/skeleton.bats. Each case matches the exit code and the whole stdout and stderr.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0
load held_output.sh

setup() {
  cd "${BATS_TEST_DIRNAME}/ignored_exception" || return
  repeats='--random-seed 81 repeats any random values of this run'
  wrote=$'    wrote:\n      Exception ignored …\n      '
}

@test "an ignored exception refuses its case, whether or not the case holds, but a raise wins" {
  run -4 --separate-stderr purba test_ranks.py

  local ink='RuntimeError: ink left open' pen='RuntimeError: pen left open'
  local case='project error: [ignored-exception] Shelf.__del__ raised'
  local place='(test_ranks.py:6) at line' ignored='of the test, and Python ignored it'
  local shown="${wrote}${ink}"
  screen_is <<LINES || false
test_ranks.py::test_holds ${case} ${ink} ${place} 20 ${ignored}
${shown}
test_ranks.py::test_does_not_hold ${case} ${ink} ${place} 26 ${ignored}
${shown}
test_ranks.py::test_known_failure ${case} ${ink} ${place} 32 ${ignored}
${shown}
test_ranks.py::test_raises raised: LookupError: ink
    raised in fill() at test_ranks.py:16
${shown}
test_ranks.py::test_two ${case} ${ink} ${place} 42 of the test; \
Shelf.__del__ raised ${pen} ${place} 43 ${ignored}
${wrote}${ink}
      Exception ignored …
      ${pen}
test_ranks.py::test_twice_the_same ${case} ${ink} ${place} 50 ${ignored}
${wrote}${ink}
      Exception ignored …
      ${ink}
test_ranks.py::test_in_an_expectation ${case} ${ink} ${place} 56 ${ignored}
${shown}
7 cases: 1 raised, 6 blocked; 6 project errors
rerun 1 raised, 6 blocked: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

@test "the line says when the exception came, and names a line outside the standard library" {
  run -4 --separate-stderr purba test_places.py

  local case='project error: [ignored-exception] Shelf.__del__ raised RuntimeError:'
  local place='left open (test_places.py:14)' ignored='and Python ignored it'
  local json='JSONDecodeError: Expecting property name enclosed in double quotes: line 1'
  json+=' column 2 (char 1)'
  screen_is <<LINES || false
test_places.py::test_in_a_fixture ${case} shelf ${place} at line 23 of shelf, ${ignored}
${wrote}RuntimeError: shelf left open
test_places.py::test_in_an_undo ${case} drawer ${place} at line 41 of Drawer.restore, ${ignored}
${wrote}RuntimeError: drawer left open
test_places.py::test_in_a_with ${case} desk ${place} at line 58 of the test, ${ignored}
${wrote}RuntimeError: desk left open
test_places.py::test_in_a_thread ${case} thread ${place} in the call of the test, ${ignored}
${wrote}RuntimeError: thread left open
test_places.py::test_as_the_call_ends ${case} held ${place} in the call of the test, ${ignored}
${wrote}RuntimeError: held left open
test_places.py::test_in_the_standard_library project error: [ignored-exception] Reader.__del__ \
raised ${json} (test_places.py:19) at line 77 of the test, ${ignored}
${wrote}json.decoder.${json}
test_places.py::test_as_a_fixture_returns ${case} pen ${place} in pen, ${ignored}
${wrote}RuntimeError: pen left open
test_places.py::test_as_an_undo_returns ${case} chest ${place} in Chest.restore, ${ignored}
${wrote}RuntimeError: chest left open
8 cases: 8 blocked; 8 project errors
rerun 8 blocked: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

@test "an exception of CPython's own code says that it came, and what CPython did" {
  run -4 --separate-stderr purba test_c_code.py

  # CPython 3.14 says that it closes the generator, and an earlier one names it alone.
  local raised='RuntimeError: generator ignored GeneratorExit'
  output=$(sed -E 's/, (in|while closing generator) <generator object rows at [^>]*>/, …/' \
    <<<"${output}")
  screen_is <<LINES || false
test_c_code.py::test_first project error: [ignored-exception] ${raised} came at line 18 of the \
test, …, and Python ignored it
${wrote}${raised}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

@test "one that comes as the test's process ends stands beside the outcome of the case" {
  run -1 --separate-stderr purba test_ends.py

  local save='[ignored-exception] save raised LookupError: no file (test_ends.py:5) as its'
  save+=' process ended, and Python ignored it'
  local shown="${wrote}LookupError: no file"
  screen_is <<LINES || false
test_ends.py::test_passes passed
test_ends.py::test_passes project error: ${save}
${shown}
test_ends.py::test_fails failed
    assert got == 2
      expected  2
      reading   1
test_ends.py::test_fails project error: ${save}
${shown}
test_ends.py::test_suppressed passed
    ⚠ suppressed ${save}
      reason: the library saves nothing
${shown}
3 cases: 2 passed, 1 failed; 2 project errors; 1 suppressed
rerun 1 failed, 2 project errors: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

@test "one in a load blocks each test, and a suppression of the module lets them run" {
  run -4 --separate-stderr purba test_load.py

  local open='RuntimeError: left open'
  local shelf="[ignored-exception] Shelf.__del__ raised ${open}"
  local loaded='as the file loaded, and Python ignored it'
  screen_is <<LINES || false
test_load.py project error: ${shelf} (test_load.py:3) ${loaded}
${wrote}${open}
test_load.py::test_one blocked: test_load.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba test_load_suppressed.py

  local alone twin
  alone=$(sed -n '/^test_/,$p' <<<"${output}")
  twin="    ⚠ suppressed ${shelf} (test_load_suppressed.py:6) ${loaded}"
  twin+=$'\n      reason: the library leaves its shelf open'
  [[ "${output}" == 'Exception ignored '*$'\n'"${open}"$'\n'"${alone}" ]] || false
  diff -u - <(printf '%s\n' "${alone}") <<LINES || false
test_load_suppressed.py::test_one passed
${twin}
test_load_suppressed.py::test_two passed
${twin}
2 cases: 2 passed; 2 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "a load names a warning and an ignored exception in one line" {
  run -4 --separate-stderr purba test_load_both.py

  local open='RuntimeError: left open' text
  text='[unexpected-warning] importing the file gave UserWarning: old (test_load_both.py:10); '
  text+="[ignored-exception] Shelf.__del__ raised ${open} (test_load_both.py:6) "
  text+='as the file loaded, and Python ignored it'
  screen_is <<LINES
test_load_both.py project error: ${text}
${wrote}${open}
test_load_both.py::test_one blocked: test_load_both.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

@test "what a load leaves in a cycle charges the module, and not the test that collects it" {
  run -4 --separate-stderr purba test_garbage.py

  local open='RuntimeError: left open'
  screen_is <<LINES || false
test_garbage.py project error: [ignored-exception] Shelf.__del__ raised ${open} \
(test_garbage.py:10) as the file loaded, and Python ignored it
${wrote}${open}
test_garbage.py::test_collects blocked: test_garbage.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_garbage_warns.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_garbage_warns.py project error: [unexpected-warning] importing the file gave UserWarning: \
left open (test_garbage_warns.py:10)
test_garbage_warns.py::test_collects blocked: test_garbage_warns.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

@test "a file that a load leaves open in a cycle charges the module" {
  run -4 --separate-stderr purba test_garbage_file.py

  local gave="importing the file gave ResourceWarning: unclosed file <_io.FileIO name='/dev/null' "
  gave+="mode='rb' closefd=True>"
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_garbage_file.py project error: [unexpected-warning] ${gave}
test_garbage_file.py::test_passes blocked: test_garbage_file.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

@test "one of an input that purba lets go of stands beside the outcome of the case" {
  run -4 --separate-stderr purba test_inputs.py

  local shelf='[ignored-exception] Shelf.__del__ raised RuntimeError: left open (test_inputs.py:10)'
  local text="${shelf} as its process ended, and Python ignored it" open='RuntimeError: left open'
  screen_is <<LINES
test_inputs.py::test_of_a_class passed
test_inputs.py::test_of_a_class project error: ${text}
${wrote}${open}
test_inputs.py::test_of_a_stock passed
test_inputs.py::test_of_a_stock project error: ${text}
${wrote}${open}
test_inputs.py::test_suppressed passed
    ⚠ suppressed ${text}
      reason: the library never closes a shelf
${wrote}${open}
test_inputs.py::test_raises raised: LookupError: 3
test_inputs.py::test_raises project error: ${text}
${wrote}${open}
test_inputs.py::test_not_built project error: stops raised LookupError: 3
    raised in stops() at test_inputs.py:48
${wrote}${open}
5 cases: 3 passed, 1 raised, 1 blocked; 4 project errors; 1 suppressed
rerun 1 raised, 1 blocked, 3 project errors: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

@test "one of a fork hook, before a case starts, charges no case" {
  run -4 --separate-stderr purba test_fork_hook.py

  local text="${wrote}RuntimeError: of the hook"
  screen_is <<LINES || false
test_fork_hook.py::test_passes passed
${text}
test_fork_hook.py::test_skipped skipped: not here
${text}
test_fork_hook.py::test_not_built project error: stops raised LookupError: ink
    raised in stops() at test_fork_hook.py:15
${text}
3 cases: 1 passed, 1 skipped, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

@test "what Python's own start leaves in a cycle charges no module" {
  local start="${BATS_TEST_TMPDIR:?set by bats}/start"
  mkdir "${start}" "${BATS_TEST_TMPDIR}/run"
  printf '%s\n' 'held = [open("/dev/null")]' 'held.append(held)' 'del held' \
    >"${start}/sitecustomize.py"
  cd "${BATS_TEST_TMPDIR}/run"
  echo '[tool.purba]' >pyproject.toml
  printf '%s\n' 'def test_one() -> None:' '    got = 1' '    assert got == 1' >test_a.py

  PYTHONPATH="${start}" run -0 --separate-stderr purba

  [[ "${output}" == $'test_a.py::test_one passed\n1 case: 1 passed' ]] || false
  [[ -z "${stderr}" ]]
}

@test "one that a replay or a process that reads alone meets again adds no line" {
  run -4 --separate-stderr purba test_again.py

  local case='project error: [ignored-exception]' open='RuntimeError: left open'
  local shelf="Shelf.__del__ raised ${open} (test_again.py:7) at line"
  local ignored='and Python ignored it'
  screen_is <<LINES || false
test_again.py::test_reads_alone ${case} ${shelf} 22 of the test, ${ignored}
${wrote}${open}
test_again.py::test_replays ${case} ${shelf} 29 of the test, ${ignored}
test_again.py::test_replays ${case} save raised LookupError: no file (test_again.py:16) as its \
process ended, ${ignored}
${wrote}${open}
      Exception ignored …
      LookupError: no file
2 cases: 2 blocked; 3 project errors
rerun 2 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

@test "it stands beside each other breach of the practice tier, and a weakref can give one" {
  run -4 --separate-stderr purba test_joined.py

  local open='RuntimeError: left open' ignored='and Python ignored it'
  local shelf="[ignored-exception] Shelf.__del__ raised ${open} (test_joined.py:8) at line"
  local path='and the lines before the first expectation take one path'
  screen_is <<LINES || false
test_joined.py::test_warns_too project error: [unexpected-warning] line 29 gave UserWarning: old \
(test_joined.py:16), and a test expects a warning by warns; ${shelf} 30 of the test, ${ignored}
${wrote}${open}
test_joined.py::test_takes_two_paths project error: [second-path] line 36 went one way only, \
${path}; [second-path] line 37 did not run, ${path}; ${shelf} 38 of the test, ${ignored}
${wrote}${open}
test_joined.py::test_as_its_process_ends_too project error: ${shelf} 44 of the test, ${ignored}
test_joined.py::test_as_its_process_ends_too project error: [ignored-exception] save raised \
LookupError: no file (test_joined.py:25) as its process ended, ${ignored}
${wrote}${open}
      Exception ignored …
      LookupError: no file
test_joined.py::test_in_a_callback_of_a_weakref project error: [ignored-exception] spill raised \
LookupError: ink spilled (test_joined.py:21) at line 52 of the test, ${ignored}
${wrote}LookupError: ink spilled
4 cases: 4 blocked; 5 project errors
rerun 4 blocked, 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
  [[ -z "${stderr}" ]]
}

@test "an interrupt that lands in a __del__ stops the run, and is no ignored exception" {
  local struck='purba: interrupt: SIGTERM; a second interrupt exits at once'
  local raised='KeyboardInterrupt: '
  run -143 --separate-stderr purba test_interrupted.py

  screen_is <<LINES || false
test_interrupted.py::test_one interrupted
${wrote}${raised}
1 case: 1 interrupted
rerun: purba test_interrupted.py --random-seed 81
${repeats}
LINES
  [[ "${stderr}" == "${struck}" ]] || false

  run -143 --separate-stderr purba test_load_interrupted.py

  local alone
  alone=$(sed -n '/^1 case/,$p' <<<"${output}")
  [[ "${output}" == 'Exception ignored '*$'\n'"${raised}"$'\n'"${alone}" ]] || false
  diff -u - <(printf '%s\n' "${alone}") <<LINES || false
1 case: 1 unreached
rerun: purba test_load_interrupted.py --random-seed 81
${repeats}
LINES
  [[ "${stderr}" == "${struck}" ]]
}

@test "a suppression of ignored-exception that suppresses nothing fails the run" {
  local module breaks
  for module in test_suppresses_nothing.py test_module_suppresses_nothing.py; do
    run -4 --separate-stderr purba "${module}"

    breaks='test_one does not break'
    [[ "${module}" == test_suppresses_nothing.py ]] || breaks='no test of the module breaks'
    diff -u - <(printf '%s\n' "${output}") <<LINES || false
${module}::test_one passed
${module} project error: line 1 suppresses ignored-exception, which ${breaks}
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
${repeats}
LINES
    [[ -z "${stderr}" ]] || false
  done
}

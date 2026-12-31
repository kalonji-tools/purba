#   the decision:
# docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md
#   the decision:
# editorconfig-checker-disable-next-line
# docs/decisions/purba-removes-the-warning-filters-that-a-library-adds-and-refuses-each-that-the-test-module-adds.md
#
# Who changes the warning filters, and when purba puts them back, in the modules of
# tests/filters. Each test runs a copy of that folder, which also holds the libraries of
# the modules. Each run matches the exit code, and each but two the whole stdout and
# stderr.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

setup() {
  cp -R "${BATS_TEST_DIRNAME}/filters/." "${BATS_TEST_TMPDIR:?set by bats}"
  cd "${BATS_TEST_TMPDIR}" || return
  kept='a test keeps the filters that the run began with'
  replaced="replaced the warning filters, and ${kept}"
  expects='and a test expects a warning by warns'
  blocked='project error: [hook-replaced]'
  refused="${blocked} line"
  warned='project error: [unexpected-warning] line'
  now='gave UserWarning: now'
  hidden='gave UserWarning: hidden by hides'
  asserts='an assert ran in the act; one test checks one state; check this state in a test'
  asserts+=' of its own'
}

# Whether `output` is the text on stdin, and stderr is empty.
prints() {
  diff -u - <(printf '%s\n' "${output}") && [[ -z "${stderr}" ]]
}

@test "a module whose libraries change the filters as they load runs, and a later warning shows" {
  run -4 --separate-stderr purba test_top.py

  prints <<LINES || false
test_top.py::test_nothing_warns passed
test_top.py::test_warns_later ${warned} 11 ${hidden} (test_top.py:11), ${expects}
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a library's function that changes the filters at the module's top blocks no test" {
  run -4 --separate-stderr purba test_library_top.py

  prints <<LINES || false
test_library_top.py::test_nothing_warns passed
test_library_top.py::test_warns_later ${warned} 12 ${now} (test_library_top.py:12), ${expects}
test_library_top.py::test_edit_as_the_library_left_it ${refused} 17 ${replaced}
3 cases: 1 passed, 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "the filters go back as the outermost import ends, also when it raises or another one runs" {
  run -4 --separate-stderr purba test_imports.py

  prints <<LINES || false
test_imports.py::test_act ${warned} 15 ${hidden} (test_imports.py:15), ${expects}
test_imports.py::test_one_statement ${warned} 20 ${hidden} (test_imports.py:9), ${expects}
test_imports.py::test_warns_holds_both passed
test_imports.py::test_import_in_an_import passed
test_imports.py::test_import_that_raises ${warned} 37 ${now} (test_imports.py:37), ${expects}
test_imports.py::test_two_threads passed
test_imports.py::test_import_that_a_library_hides passed
7 cases: 4 passed, 3 blocked; 3 project errors
rerun 3 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a filter that a library adds in a call blocks no test, and hides no later warning" {
  run -4 --separate-stderr purba test_calls.py

  prints <<LINES || false
test_calls.py::test_nothing_warns passed
test_calls.py::test_one_statement passed
test_calls.py::test_statement ${warned} 46 ${now} (test_calls.py:46), ${expects}
test_calls.py::test_entry_of_a_with ${warned} 52 ${now} (test_calls.py:52), ${expects}
test_calls.py::test_end_of_a_with ${warned} 59 ${now} (test_calls.py:59), ${expects}
test_calls.py::test_end_of_a_raises ${warned} 66 ${now} (test_calls.py:66), ${expects}
test_calls.py::test_reading ${warned} 71 ${now} (test_calls.py:71), ${expects}
test_calls.py::test_fixture ${warned} 75 ${now} (test_calls.py:75), ${expects}
test_calls.py::test_undo_after_a_reading ${warned} 22 of Loud.discard ${now} (test_calls.py:22)
test_calls.py::test_undo passed
test_calls.py::test_reset passed
test_calls.py::test_same_warning_twice ${warned} 105 ${now} (test_calls.py:91); \
line 106 ${now} (test_calls.py:91), ${expects}
test_calls.py::test_later_fixture passed
test_calls.py::test_later_undo passed
14 cases: 6 passed, 8 blocked; 8 project errors
rerun 8 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a library that looks after the filters by itself blocks no test" {
  run -0 --separate-stderr purba test_careful.py

  prints <<LINES || false
test_careful.py::test_takes_its_filter_back passed
test_careful.py::test_loads_warnings_anew passed
test_careful.py::test_raise_at_each_look passed
test_careful.py::test_filter_that_imports_as_it_goes passed
test_careful.py::test_import_on_another_thread_at_each_look passed
5 cases: 5 passed
LINES
}

@test "the filters that a warns set go back inside it, and an edit by hand there is refused" {
  run -4 --separate-stderr purba test_in_a_warns.py

  [[ -z "${stderr}" ]] || false
  [[ "${lines[0]}" == 'test_in_a_warns.py::test_library passed' ]] || false
  # On a free-threaded 3.14, the edit reaches no list that the warns set, so the end of
  # the warns sees it.
  [[ "${lines[1]}" == "test_in_a_warns.py::test_edit ${refused} "1[23]" ${replaced}" ]] || false
  diff -u - <(printf '%s\n' "${lines[@]:2}") <<'LINES'
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a filter that the test module adds is refused in each place, with the line that adds it" {
  run -4 --separate-stderr purba test_own.py

  local raises='line 110 of quietly_and_raises, which'
  prints <<LINES || false
test_own.py::test_act ${refused} 40 ${replaced}
test_own.py::test_reset ${refused} 46 ${replaced}
test_own.py::test_catch_with_a_filter ${refused} 52 ${replaced}
test_own.py::test_catch_with_no_filter passed
test_own.py::test_helper ${refused} 64 reaches line 11 of quietly, which ${replaced}
test_own.py::test_stack ${refused} 69 reaches line 17 of quietly_by_a_stack, which ${replaced}
test_own.py::test_in_a_warns ${refused} 75 reaches line 11 of quietly, which ${replaced}
test_own.py::test_reading ${refused} 79 reaches line 11 of quietly, which ${replaced}
test_own.py::test_fixture ${refused} 11 ${replaced}
test_own.py::test_undo ${refused} 33 ${replaced}
test_own.py::test_thread ${refused} 11 ${replaced}
test_own.py::test_wrapped ${refused} 100 reaches line 11 of quietly, which ${replaced}
    ⚠ suppressed [foreign-decorator] the decorator wrapped is not purba's, and purba cannot \
see what it does
      reason: the library wraps the test
test_own.py::test_first_of_two ${refused} 115 reaches line 11 of quietly, which ${replaced}
test_own.py::test_raises_too ${refused} 120 reaches ${raises} ${replaced}
test_own.py::test_reading_raises_too ${refused} 125 reaches ${raises} ${replaced}
test_own.py::test_always_in_a_catch ${refused} 130 ${replaced}
16 cases: 1 passed, 15 blocked; 15 project errors; 1 suppressed
rerun 15 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a module that changes the filters at its top is refused, also inside catch_warnings" {
  run -4 --separate-stderr purba test_own_top.py

  prints <<LINES || false
test_own_top.py ${blocked} the module replaced the warning filters \
as it loaded, and ${kept}
test_own_top.py::test_one blocked: test_own_top.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES

  run -4 --separate-stderr purba test_edits_top.py

  prints <<LINES || false
test_edits_top.py ${blocked} the module replaced the warning filters \
as it loaded, and ${kept}
test_edits_top.py::test_one blocked: test_edits_top.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "an edit by hand of the list of the filters is refused in each place" {
  # A fixture of another file has no line in the module, so its line is that of the test.
  run -4 --separate-stderr purba test_edits.py

  prints <<LINES || false
test_edits.py::test_act ${refused} 43 ${replaced}
test_edits.py::test_library ${refused} 49 ${replaced}
test_edits.py::test_after_a_library ${refused} 54 ${replaced}
test_edits.py::test_before_a_library ${refused} 59 ${replaced}
test_edits.py::test_reading ${refused} 64 ${replaced}
test_edits.py::test_fixture ${refused} 11 ${replaced}
test_edits.py::test_fixture_of_another_file ${refused} 72 ${replaced}
test_edits.py::test_undo ${refused} 35 ${replaced}
test_edits.py::test_raises ${refused} 83 ${replaced}
test_edits.py::test_raised raised: ValueError: no
    raised in edits_and_raises() at test_edits.py:28
test_edits.py::test_raised_in_a_with raised: ValueError: no
    raised in edits_and_raises() at test_edits.py:28
test_edits.py::test_first_of_two_fixtures ${refused} 11 ${replaced}
test_edits.py::test_entry_of_a_with ${refused} 104 ${replaced}
test_edits.py::test_beside_an_import ${warned} 112 ${now} (test_edits.py:112), ${expects}
test_edits.py::test_under_a_decorator ${refused} 119 ${replaced}
test_edits.py::test_fixture_under_a_decorator ${refused} 129 ${replaced}
test_edits.py::test_as_a_library_left_it ${refused} 140 ${replaced}
test_edits.py::test_as_an_import_left_it ${refused} 145 ${replaced}
18 cases: 2 raised, 16 blocked; 16 project errors
rerun 2 raised, 16 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "purba reads an expectation alone under the filters that the run began with" {
  run -0 --separate-stderr purba test_alone.py

  prints <<LINES || false
test_alone.py::test_a_fork_reads_alone passed
    ⚠ suppressed [unexpected-warning] line 16 ${now} (test_alone.py:16), ${expects}
      reason: the library warns
test_alone.py::test_a_replay_reads_alone passed
    ⚠ suppressed [unexpected-warning] line 24 ${now} (test_alone.py:24), ${expects}
      reason: the library warns
test_alone.py::test_a_replay_builds_and_undoes passed
    ⚠ suppressed [unexpected-warning] line 40 ${now} (test_alone.py:40), ${expects}; \
line 32 of Loud.discard ${now} (test_alone.py:32)
      reason: the library warns
3 cases: 3 passed; 3 suppressed
LINES
}

@test "the first of a filter and an assert gives the case its line" {
  run -4 --separate-stderr purba test_order.py

  prints <<LINES || false
test_order.py::test_fixture_then_assert ${refused} 7 ${replaced}
test_order.py::test_filter_then_assert ${refused} 18 ${replaced}
test_order.py::test_assert_then_filter project error: [assert-before-expectation] line 25: \
${asserts}
3 cases: 3 blocked; 3 project errors
rerun 3 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a thread that adds filters beside a test blocks no test" {
  run -0 --separate-stderr purba test_busy.py

  prints <<LINES || false
test_busy.py::test_busy passed
test_busy.py::test_busy_imports passed
2 cases: 2 passed
LINES
}

@test "a Python whose warnings module lacks _add_filter stops the run with an error that names it" {
  # `simplefilter` still works, so only purba's own use of the name can stop the run.
  cat >sitecustomize.py <<'PY'
import warnings

add = warnings._add_filter


def simplefilter(action, category=Warning, lineno=0, append=False):
    add(action, None, category, None, lineno, append=append)


warnings.simplefilter = simplefilter
del warnings._add_filter
PY

  PYTHONPATH=. run -125 --separate-stderr purba test_order.py

  [[ "${output}" == 'test_order.py internal error: execution: '*_add_filter* ]] || false
  [[ "${output}" == *$'\n3 cases: 3 blocked; 1 internal error\n'* ]]
}

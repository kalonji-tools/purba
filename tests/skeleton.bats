#   the decision:  docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0
load held_output.sh

# A test that builds its module in its own folder runs it from that folder, the root.
setup() {
  printf '[tool.purba]\n' >"${BATS_TEST_TMPDIR:?set by bats}/pyproject.toml"
}

@test "purba runs test_a.py through every part, and never imports test_b.py" {
  export PURBA_SENTINEL="${BATS_TEST_TMPDIR:?set by bats}/test_b.imported"
  cd "${BATS_TEST_DIRNAME}/skeleton"

  run -1 --separate-stderr purba test_a.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_a.py::test_one passed
test_a.py::test_two failed
    assert 1 == 2
      expected  2
      reading   1
test_a.py::test_three project error: [no-expectation] no expectation stated
3 cases: 1 passed, 1 failed, 1 blocked; 1 project error
rerun 1 failed, 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ ! -e "${PURBA_SENTINEL}" ]]
}

@test "purba with stdout closed exits 3, and says why on stderr" {
  cd "${BATS_TEST_DIRNAME}/skeleton"

  run -3 --separate-stderr bash -c 'purba test_a.py >&-'

  local refused='purba: invocation error: cannot write to stdout: Bad file descriptor (os error 9)'
  [[ "${stderr}" == "${refused}" ]]
}

@test "purba with stdout open for reading exits 3, and says why on stderr" {
  cd "${BATS_TEST_DIRNAME}/skeleton"

  run -3 --separate-stderr bash -c 'purba test_a.py 1</dev/null'

  local refused='purba: invocation error: cannot write to stdout: Bad file descriptor (os error 9)'
  [[ "${stderr}" == "${refused}" ]]
}

@test "purba decodes a module that declares latin-1, and runs its test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '# -*- coding: latin-1 -*-\ndef test_cookie():\n    assert len("\351") == 1\n' \
    >test_cookie.py

  run -0 --separate-stderr purba test_cookie.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_cookie.py::test_cookie passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "purba with a byte order mark before a latin-1 declaration gives a project error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '\357\273\277# -*- coding: latin-1 -*-\ndef test_cookie():\n    assert 1 == 1\n' \
    >test_bom_latin1.py

  run -4 --separate-stderr purba test_bom_latin1.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_bom_latin1.py project error: SyntaxError: encoding problem: latin-1 with BOM
0 cases; 1 project error
rerun 1 project error: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "purba with a module that declares an unknown encoding gives the codec's project error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '# coding: foobar\ndef test_cookie():\n    assert 1 == 1\n' >test_foobar.py

  run -4 --separate-stderr purba test_foobar.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_foobar.py project error: SyntaxError: unknown encoding: foobar
0 cases; 1 project error
rerun 1 project error: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "purba with a byte that is not UTF-8 in a comment gives CPython 3.14.1's project error" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '# ok \xe9\ndef test_one():\n    assert 1 == 1\n' >test_comment.py
  local error="test_comment.py project error: SyntaxError: "
  error+="Non-UTF-8 code starting with '\\xe9' on line 1, but no encoding declared; "
  error+="see https://peps.python.org/pep-0263/ for details"

  run -4 --separate-stderr purba test_comment.py

  local rerun='rerun 1 project error: purba @.purba/failed.q'
  diff -u <(printf '%s\n' "${error}" '0 cases; 1 project error' "${rerun}") \
    <(printf '%s\n' "${output}")
  [[ -z "${stderr}" ]]
}

@test "purba with no sys.abiflags runs its tests" {
  local site="${BATS_TEST_TMPDIR:?set by bats}/site"
  mkdir "${site}"
  printf '%s\n' 'import sys' '' 'del sys.abiflags' >"${site}/sitecustomize.py"
  cd "${BATS_TEST_DIRNAME}/skeleton"

  run -1 --separate-stderr env PYTHONPATH="${site}" purba test_a.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_a.py::test_one passed
test_a.py::test_two failed
    assert 1 == 2
      expected  2
      reading   1
test_a.py::test_three project error: [no-expectation] no expectation stated
3 cases: 1 passed, 1 failed, 1 blocked; 1 project error
rerun 1 failed, 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a test whose process dies by a signal prints raised, and each other test keeps its line" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'import os' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    os.abort()' \
    'def test_three():' '    assert 1 == 1' >test_abort.py

  run -4 --separate-stderr purba test_abort.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_abort.py::test_one passed
test_abort.py::test_two raised: its process died by SIGABRT
test_abort.py::test_three passed
3 cases: 2 passed, 1 raised
rerun 1 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a tuple assert at a test's end is refused as not one comparison" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'def test_tuple():' '    assert 1 == 1' '    assert (1 == 2, "msg")' >test_tup.py

  run -4 --separate-stderr purba test_tup.py

  local one='and an expectation compares a reading by one operator, or reads not x,'
  one+=' isinstance(x, T), x.startswith(y) or x.endswith(y)'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_tup.py::test_tuple project error: [not-one-comparison] line 3 is not one comparison, ${one}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "with a suppressed tuple assert at a test's end, the asserts above it are the expectations" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    '# purba: suppress[not-one-comparison] the tuple is a known slip' \
    'def test_tuple():' '    x = 1' '    assert x == 1' '    assert (x, 1)' >test_tup.py

  run -0 --separate-stderr purba test_tup.py

  local one='and an expectation compares a reading by one operator, or reads not x,'
  one+=' isinstance(x, T), x.startswith(y) or x.endswith(y)'
  local folder
  folder=$(pwd -P)
  diff -u - <(printf '%s\n' "${output}") <<LINES
${folder}/test_tup.py:5: SyntaxWarning: assertion is always true, perhaps remove parentheses?
  assert (x, 1)
test_tup.py::test_tuple passed
    ⚠ suppressed [not-one-comparison] line 5 is not one comparison, ${one}
      reason: the tuple is a known slip
1 case: 1 passed; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

@test "a tuple assert in a helper keeps CPython's warning" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'def helper():' '    assert (1 == 2, "msg")' \
    'def test_one():' '    helper()' '    assert 1 == 1' >test_tup.py

  run -0 --separate-stderr purba test_tup.py

  local folder
  folder=$(pwd -P)
  diff -u - <(printf '%s\n' "${output}") <<LINES
${folder}/test_tup.py:2: SyntaxWarning: assertion is always true, perhaps remove parentheses?
  assert (1 == 2, "msg")
test_tup.py::test_one passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a test that breaks a rule of its code prints each fault by its line, and is never called" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'import io' 'N = 3' \
    'def test_x():' '    w = io.StringIO()' '    w._checkClosed()' \
    '    assert w.closed' '    assert w.tell() == N' \
    'def test_y():' '    assert io.StringIO("ab").read() == "a" + "b"' >test_rules.py

  run -4 --separate-stderr purba test_rules.py

  local one='[not-one-comparison] line 6 is not one comparison'
  one+=', and an expectation compares a reading by one operator, or reads not x,'
  one+=' isinstance(x, T), x.startswith(y) or x.endswith(y)'
  local literal='[computed-expected] line 7 compares to the name N'
  literal+=', and an expected value is a literal'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_rules.py::test_x project error: ${one}; ${literal}
test_rules.py::test_y passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "an empty tuple asserted before the first expectation is refused, and CPython does not warn" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'def test_empty():' '    assert ()' '    x = 1' '    assert x == 1' >test_empty.py

  run -4 --separate-stderr purba test_empty.py

  local asserts='an assert ran in the act; one test checks one state; check this state in a test'
  asserts+=' of its own'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_empty.py::test_empty project error: [assert-before-expectation] line 2: ${asserts}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a test that selection refuses prints above the tests that run, and is never called" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'def test_d():' '    assert 1 == 1' \
    'def test_a():' '    yield' >test_refused.py

  run -4 --separate-stderr purba test_refused.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_refused.py::test_a project error: the test is a generator, and purba does not iterate it
test_refused.py::test_d passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a test under a statement at the module's level prints as refused" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'import sys' \
    'if sys.version_info >= (3, 0):' '    def test_inside_if():' '        assert 1 == 2' \
    'try:' '    def test_inside_try():' '        assert 1 == 2' \
    'except Exception:' '    pass' \
    'def test_top():' '    assert 1 == 1' >test_nested.py

  run -4 --separate-stderr purba test_nested.py

  local unseen='and purba cannot see whether import binds it'
  local under='[def-under-block] the def sits under'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_nested.py::test_inside_if project error: ${under} \`if\`, ${unseen}
test_nested.py::test_inside_try project error: ${under} \`try\`, ${unseen}
test_nested.py::test_top passed
3 cases: 1 passed, 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a test in a class prints as refused, named by its class and its method" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'def test_plain():' '    assert 1 == 1' \
    'class TestGroup:' \
    '    def test_in_class(self):' '        assert 1 == 2' \
    '    def test_fixture(self, tmp_path):' '        assert tmp_path.name == "x"' \
    'class FakeClient:' \
    '    def test_connection(self):' '        self.ok = True' >test_mixed.py

  run -4 --separate-stderr purba test_mixed.py

  local method='project error: purba cannot call a method of a class'
  local fixture='the parameter tmp_path has no default'
  local unseen='and purba cannot see which fixture builds it'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_mixed.py::TestGroup::test_in_class ${method}
test_mixed.py::TestGroup::test_fixture ${method}; ${fixture}, ${unseen}
test_mixed.py::FakeClient::test_connection ${method}
test_mixed.py::test_plain passed
4 cases: 1 passed, 3 blocked; 3 project errors
rerun 3 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a test name that the module binds with no def prints as refused" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'def keep(f):' '    return f' '' \
    'def helper():' '    assert 1 == 2' '' \
    'test_rebound = keep(lambda: "x")' \
    'test_alias = helper' \
    'from os.path import join as test_join' '' \
    'def test_real():' '    assert 1 == 1' >test_nodef.py

  run -4 --separate-stderr purba test_nodef.py

  local unseen='with no def, and purba cannot see what the name holds'
  diff -u - <(printf '%s\n' "${output}") <<LINES
test_nodef.py::test_rebound project error: [name-without-def] line 7 binds test_rebound ${unseen}
test_nodef.py::test_alias project error: [name-without-def] line 8 binds test_alias ${unseen}
test_nodef.py::test_join project error: [name-without-def] line 9 binds test_join ${unseen}
test_nodef.py::test_real passed
4 cases: 1 passed, 3 blocked; 3 project errors
rerun 3 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a test name that never holds a function prints no line" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'import os.path as test_module' \
    'test_cases = [(1, 2), (3, 4)]' \
    'test_pairs = {k: k for k in range(2)}' \
    'class test_thing:' '    pass' \
    'def test_real():' '    assert 1 == 1' >test_data.py

  run -0 --separate-stderr purba test_data.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_data.py::test_real passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a module that did not load prints its error once, and each of its tests as blocked" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'raise ValueError("x")' \
    'def test_one():' '    assert 1 == 1' \
    'def test_two():' '    assert 1 == 2' >test_load.py

  run -4 --separate-stderr purba test_load.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_load.py project error: ValueError: x
    at test_load.py:1
test_load.py::test_one blocked: test_load.py did not load
test_load.py::test_two blocked: test_load.py did not load
2 cases: 2 blocked; 1 project error
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a function that raises as its module loads gives each note, its call, and its own line" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'def reset():' '    error = ValueError("x")' '    error.add_note("a note")' '    raise error' \
    'reset()' \
    'def test_one():' '    assert 1 == 1' >test_reset.py

  run -4 --separate-stderr purba test_reset.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_reset.py project error: ValueError: x
    a note
    at test_reset.py:5
    raised in reset() at test_reset.py:4
test_reset.py::test_one blocked: test_reset.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

# A raise in a `lambda` of a test gets no such line, since the code of the test holds it.
@test "a lambda and a generator expression that raise as their module loads give their own line" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'halve = lambda: 1 / 0' 'halve()' 'def test_one():' '    assert 1 == 1' >test_lambda.py
  printf '%s\n' \
    'halves = (1 / n for n in [0])' 'list(halves)' \
    'def test_one():' '    assert 1 == 1' >test_halves.py

  run -4 --separate-stderr purba

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_halves.py project error: ZeroDivisionError: division by zero
    at test_halves.py:2
    raised inside the generator <genexpr>() at test_halves.py:1
test_halves.py::test_one blocked: test_halves.py did not load
test_lambda.py project error: ZeroDivisionError: division by zero
    at test_lambda.py:2
    raised in <lambda>() at test_lambda.py:1
test_lambda.py::test_one blocked: test_lambda.py did not load
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "the standard library that raises as a module loads gets no line of its own" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'import json' 'json.loads("")' 'def test_one():' '    assert 1 == 1' >test_json.py
  printf '%s\n' \
    'import json' 'def read():' '    return json.loads("")' 'read()' \
    'def test_one():' '    assert 1 == 1' >test_read.py

  run -4 --separate-stderr purba

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_json.py project error: JSONDecodeError: Expecting value: line 1 column 1 (char 0)
    at test_json.py:2
test_json.py::test_one blocked: test_json.py did not load
test_read.py project error: JSONDecodeError: Expecting value: line 1 column 1 (char 0)
    at test_read.py:4
    raised in read() at test_read.py:3
test_read.py::test_one blocked: test_read.py did not load
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a module named after a loaded module does not load, and names the module" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  mkdir site
  printf '%s\n' 'import sys, types' \
    'sys.modules["test_loaded"] = types.ModuleType("test_loaded")' >site/sitecustomize.py
  printf '%s\n' 'def test_x():' '    assert 1 == 1' >test_loaded.py

  run -4 --separate-stderr env PYTHONPATH="${PWD}/site" purba test_loaded.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_loaded.py project error: ImportError: sys.modules already holds the name test_loaded
test_loaded.py::test_x blocked: test_loaded.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a module named after an installed module that is not loaded yet does not load" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  mkdir site
  printf '%s\n' 'x = 1' >site/test_lib.py
  printf '%s\n' 'def test_x():' '    assert 1 == 1' >test_lib.py

  run -4 --separate-stderr env PYTHONPATH="${PWD}/site" purba test_lib.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_lib.py project error: [hides-a-module] test_lib.py hides the installed module test_lib
test_lib.py::test_x blocked: test_lib.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a thread's exception in a test prints a project error, and the test keeps its outcome" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'import threading' \
    'def test_thread():' \
    '    t = threading.Thread(target=lambda: 1/0, name="T"); t.start(); t.join()' \
    '    assert 1 == 1' >test_thread.py

  run -4 --separate-stderr purba test_thread.py

  screen_is <<'LINES'
test_thread.py::test_thread passed
test_thread.py::test_thread project error: thread T raised ZeroDivisionError: division by zero
    wrote:
      Exception in thread T:
      ZeroDivisionError: division by zero
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a thread that is not a daemon and raises after its test returns charges that test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'import threading, time' \
    'def late():' '    time.sleep(0.2)' '    raise ValueError("late")' \
    'def test_a():' \
    '    threading.Thread(target=late, name="T").start()' '    assert 1 == 1' \
    'def test_b():' '    assert 1 == 1' >test_late.py

  run -4 --separate-stderr purba test_late.py

  screen_is <<'LINES'
test_late.py::test_a passed
test_late.py::test_a project error: thread T raised ValueError: late
    wrote:
      Exception in thread T:
      ValueError: late
test_late.py::test_b passed
2 cases: 2 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a late thread charges its test when unread code replaced threading.main_thread" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'import threading, time' \
    'def late():' '    time.sleep(0.2)' '    raise ValueError("late")' \
    'def replace():' '    threading.main_thread = lambda: None' \
    'def test_a():' '    replace()' \
    '    threading.Thread(target=late, name="T").start()' '    assert 1 == 1' >test_late.py

  run -4 --separate-stderr purba test_late.py

  screen_is <<'LINES'
test_late.py::test_a passed
test_late.py::test_a project error: thread T raised ValueError: late
    wrote:
      Exception in thread T:
      ValueError: late
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "a daemon thread that a test leaves ends with the test's process, and charges nothing" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'import threading' \
    'def late():' '    threading.Event().wait()' '    raise ValueError("late")' \
    'def test_a():' \
    '    threading.Thread(target=late, name="T", daemon=True).start()' '    assert 1 == 1' \
    'def test_b():' \
    '    assert "T" not in [thread.name for thread in threading.enumerate()]' >test_late.py

  run -0 --separate-stderr purba test_late.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_late.py::test_a passed
test_late.py::test_b passed
2 cases: 2 passed
LINES
}

# A thread that `_thread` starts counts in `_thread._count()` before its
# function runs, and leaves the count after `sys.unraisablehook` returns:
# https://github.com/python/cpython/blob/v3.14.0/Modules/_threadmodule.c#L357-L375
# So a test that waits for the count to fall waits for the hook too. The wait
# sits in a module that the test imports, whose paths purba does not watch.
raw_thread() {
  printf '%s\n' 'import time' 'def until(ready):' '    while not ready():' \
    '        time.sleep(0.01)' >waits.py
  printf '%s\n' \
    'import _thread, os' \
    'import waits' \
    'started = []' \
    'def count():' '    return _thread._count()' \
    'def start(function):' '    _thread.start_new_thread(function, ())' \
    "def body():" '    started.append(1)' "    $1" \
    'def test_one():' \
    '    before = count()' \
    '    start(body)' \
    '    waits.until(lambda: started and count() <= before)' \
    '    assert 1 == 1' >test_raw.py
}

@test "an exception of a thread that _thread starts prints a project error, and CPython's text" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  raw_thread 'raise ValueError("from a raw thread")'

  run -4 --separate-stderr purba test_raw.py

  output=$(sed -E 's/thread [0-9]+ raised/thread <id> raised/' <<<"${output}")
  screen_is <<'LINES'
test_raw.py::test_one passed
test_raw.py::test_one project error: thread <id> raised ValueError: from a raw thread
    wrote:
      Exception ignored …
      ValueError: from a raw thread
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a call to os._exit from a thread that _thread starts prints the test as raised alone" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  raw_thread 'os._exit(3)'

  run -4 --separate-stderr purba test_raw.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_raw.py::test_one raised: its process exited 3 before its outcome
1 case: 1 raised
rerun 1 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
}

@test "an exception that a __del__ raises in a test refuses it, and CPython's text shows" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'import gc' \
    'class Leaky:' '    def __del__(self):' '        raise ValueError("from __del__")' \
    'def test_one():' '    Leaky()' '    gc.collect()' '    assert 1 == 1' >test_del.py

  run -4 --separate-stderr purba test_del.py

  local raised='Leaky.__del__ raised ValueError: from __del__ (test_del.py:4) at line 6 of the test'
  screen_is <<LINES
test_del.py::test_one project error: [ignored-exception] ${raised}, and Python ignored it
    wrote:
      Exception ignored …
      ValueError: from __del__
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a module that does not parse prints its error once, and no test of it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'def test_ok():' '    assert 1 == 1' \
    'def test_bad1(:' '    pass' \
    'def test_bad2():' '    assert 1 == 1' >test_paren.py

  run -4 --separate-stderr purba test_paren.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_paren.py project error: SyntaxError: Expected a parameter or the end of the parameter list
0 cases; 1 project error
rerun 1 project error: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a module that nests too deep prints CPython's words once, and no test of it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  local open close
  open=$(printf '(%.0s' {1..50000})
  close=$(printf ',)%.0s' {1..50000})
  printf '%s\n' 'def test_deep():' "    ${open}x${close} = 1" '    assert 1 == 1' >test_deep.py

  run -4 --separate-stderr purba test_deep.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_deep.py project error: SyntaxError: too many nested parentheses
0 cases; 1 project error
rerun 1 project error: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a target that chains too deep prints CPython's words once, and no test of it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  local chain
  chain=$(printf -- '-%.0s' {1..200000})
  printf '%s\n' 'def test_deep():' "    ${chain}x = 1" '    assert 1 == 1' >test_neg.py

  run -4 --separate-stderr purba test_neg.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_neg.py project error: MemoryError: Parser stack overflowed - Python source too complex to parse
0 cases; 1 project error
rerun 1 project error: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a target one operator short of the limit prints ruff's error, and no test of it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  local chain
  chain=$(printf -- '-%.0s' {1..5999})
  printf '%s\n' 'def test_deep():' "    ${chain}x = 1" '    assert 1 == 1' >test_neg.py

  run -4 --separate-stderr purba test_neg.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_neg.py project error: SyntaxError: Invalid assignment target
0 cases; 1 project error
rerun 1 project error: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a module in a newer Python's syntax prints CPython's error once, and its test as blocked" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'lazy import os' 'def test_one():' '    assert 1 == 1' >test_lazy.py

  run -4 --separate-stderr purba test_lazy.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_lazy.py project error: SyntaxError: invalid syntax (test_lazy.py, line 1)
test_lazy.py::test_one blocked: test_lazy.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a module in a syntax Python removed prints CPython's error once, and its test as blocked" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'f((a)=1)' 'def test_one():' '    assert 1 == 1' >test_kw.py

  run -4 --separate-stderr purba test_kw.py

  local error='test_kw.py project error: SyntaxError: '
  error+='expression cannot contain assignment, perhaps you meant "=="? (test_kw.py, line 1)'
  diff -u - <(printf '%s\n' "${output}") <<LINES
${error}
test_kw.py::test_one blocked: test_kw.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a module CPython's compiler refuses prints CPython's error once, and its test as blocked" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'return 1' 'def test_one():' '    assert 1 == 1' >test_return.py

  run -4 --separate-stderr purba test_return.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_return.py project error: SyntaxError: 'return' outside function (test_return.py, line 1)
test_return.py::test_one blocked: test_return.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a module CPython's compiler refuses, with no test, prints only its count" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'return 1' >test_return_alone.py

  run -2 --separate-stderr purba test_return_alone.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
0 cases
LINES
  [[ -z "${stderr}" ]]
}

@test "a module that names a variable match after a semicolon runs its test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' 'm = 1; match = 2' 'def test_one():' '    assert m == 1' >test_match.py

  run -0 --separate-stderr purba test_match.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_match.py::test_one passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a module with a bare raise before a semicolon runs its test" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'def reraise():' '    try:' '        raise ValueError' \
    '    except ValueError:' '        raise;' \
    'def test_one():' '    assert 1 == 1' >test_reraise.py

  run -0 --separate-stderr purba test_reraise.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_reraise.py::test_one passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a module whose tabs ruff counts to 2 columns prints ruff's error once, and no test of it" {
  cd "${BATS_TEST_TMPDIR:?set by bats}"
  printf '%s\n' \
    'x = 1' 'if x:' $' \t \tpass' $'  \t\tpass' \
    'def test_one():' '    assert x == 1' >test_tabs.py

  run -4 --separate-stderr purba test_tabs.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_tabs.py project error: SyntaxError: unindent does not match any outer indentation level
0 cases; 1 project error
rerun 1 project error: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

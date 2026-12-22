## Probe: a case of each strict check, and its twin

The wheel built from `main` at [`fb2dbee2`](https://github.com/kalonji-tools/purba/commit/fb2dbee222110c929521d98c0ef1409eb9c8e914), on CPython 3.12.14, installed with `uv pip install --no-build-isolation` into a fresh venv.

`mk.sh` writes one module for each case: `test_<check>.py` holds the refused test, and `test_<check>_s.py` holds its twin with a suppression. `run.sh` runs purba once on each module and prints its stdout, its exit code and the bytes of its stderr.

**Result:** 46 runs. Each of the 20 checks is refused, and each twin prints what [Which cases does a test of the installed purba send to show its strictness, and what does the tester see for each?](https://github.com/kalonji-tools/purba/issues/1017#issuecomment-6955983713) asks. 13 runs exit 0: the 12 twins of the practice tier and the private name. 33 runs exit 4. Every stderr is empty.

<details><summary><code>mk.sh</code></summary>

```bash
#!/usr/bin/env bash
# Writes one module per case into $1: <check>.py (refused) and <check>_s.py (suppressed twin).
set -euo pipefail
d=$1
mkdir -p "$d"
cd "$d"

body() { # name, lines of the test body (each already indented)
  local name=$1; shift
  printf 'def %s():\n' "$name"
  printf '%s\n' "$@"
}

case_pair() { # check, prelude, test lines...
  local check=$1 prelude=$2; shift 2
  local f=${check//-/_}
  { printf '%b' "$prelude"; body test_refused "$@"; } >"test_${f}.py"
  { printf '%b' "$prelude"; printf '# purba: suppress[%s] the reason\n' "$check"; body test_suppressed "$@"; } >"test_${f}_s.py"
}

# practice tier
case_pair foreign-decorator 'def keep(f):\n    return f\n\n\n@keep\n' '    assert 1 + 1 == 2'
# the decorator goes ABOVE the suppression in prelude; rewrite the twin so the comment sits above the decorator
printf '%s\n' 'def keep(f):' '    return f' '' '' '# purba: suppress[foreign-decorator] the reason' '@keep' 'def test_suppressed():' '    assert 1 + 1 == 2' >test_foreign_decorator_s.py
case_pair foreign-framework 'import pytest\n\n\n' '    assert 1 + 1 == 2'
printf '%s\n' 'def test_refused():' '    assert 1 + 1 == 2' '' '' 'def test_refused():' '    assert 1 + 1 == 2' >test_name_bound_again.py
printf '%s\n' 'def test_suppressed():' '    assert 1 + 1 == 2' '' '' '# purba: suppress[name-bound-again] the reason' 'def test_suppressed():' '    assert 1 + 1 == 2' >test_name_bound_again_s.py
case_pair not-one-comparison '' '    total = 1 + 1' '    assert total == 2 and total > 0'
case_pair computed-expected 'N = 2\n\n\n' '    total = 1 + 1' '    assert total == N'
case_pair second-path '' '    total = 1' '    if total:' '        total = 2' '    assert total == 2'
case_pair assert-before-expectation '' '    total = 1' '    assert total == 1' '    total = 2' '    assert total == 2'
case_pair swallowed-raise 'import contextlib\n\n\n' '    with contextlib.suppress(KeyError):' '        {}["k"]' '        print("never")' '    assert 1 == 1'
case_pair patched-name 'import os\n\n\n' '    os.environ["PURBA_PROBE"] = "1"' '    assert os.environ["PURBA_PROBE"] == "1"'
case_pair mock-without-spec 'from unittest import mock\n\n\n' '    stand_in = mock.Mock()' '    assert stand_in.call_count == 0'
case_pair iterator-read '' '    it = iter([1, 2])' '    assert list(it) == [1, 2]'
case_pair type-alone 'class Closed(Exception):\n    pass\n\n\ndef lend(shelf):\n    raise Closed("closed")\n\n\n' '    shelf = ["Dune"]' '    try:' '        lend(shelf)' '    except Closed:' '        pass' '    assert shelf == ["Dune"]'

# outcome tier
case_pair no-expectation '' '    total = 1 + 1'
case_pair readings-differ 'seen = []\n\n\n' '    assert seen.append(1) is None' '    assert seen == [1]'
case_pair assert-in-reading 'seen = []\n\n\ndef check():\n    if not seen:\n        assert seen == []\n    return True\n\n\n' '    assert seen.append(1) is None' '    assert check() is True'
case_pair hook-replaced 'import sys\n\n\ndef quiet():\n    sys.unraisablehook = print\n\n\n' '    quiet()' '    assert 1 == 1'
case_pair no-item '' '    xs = []' '    assert all(x > 0 for x in xs)'

# no-expectation tier
printf '%s\n' 'import sys' '' 'if sys:' '    def test_refused():' '        assert 1 == 1' >test_def_under_block.py
printf '%s\n' 'import sys' '' 'if sys:' '    # purba: suppress[def-under-block] the reason' '    def test_suppressed():' '        assert 1 == 1' >test_def_under_block_s.py
printf '%s\n' 'def check():' '    assert 1 == 1' '' '' 'test_refused = check' >test_name_without_def.py
printf '%s\n' '# purba: suppress-module[name-without-def] the reason' 'def check():' '    assert 1 == 1' '' '' 'test_suppressed = check' >test_name_without_def_s.py
# the environment of the wheel installs purba alone: a stand-in for pytest, as tests/framework does
printf '%s\n' '"""A stand-in for pytest."""' >pytest.py
case_pair returned-value '' '    total = 1 + 1' '    return total'

# no name
printf '%s\n' 'async def test_async():' '    assert 1 == 1' >test_async.py
printf '%s\n' 'def test_generator():' '    yield 1' >test_generator.py
printf '%s\n' 'def test_param(x):' '    assert x == 1' >test_param.py
printf '%s\n' 'class TestBox:' '    def test_method(self):' '        assert 1 == 1' >test_class.py
# private name
printf '%s\n' 'import json' '' '' 'def test_private():' '    got = json._default_encoder.indent' '    assert got is None' >test_private.py
# helpers
printf '%s\n' 'import unittest' '' '' 'def total():' '    return 3' '' '' 'def check(value):' '    assert value == 3' '' '' \
  'def test_unittest_helper():' '    unittest.TestCase().assertEqual(total(), 3)' '' '' \
  'def test_own_helper():' '    check(total())' >test_helper.py
```

</details>

<details><summary><code>run.sh</code></summary>

```bash
#!/usr/bin/env bash
# Runs purba on each module of $1, one run per module, and prints its stdout,
# its exit code and the bytes of its stderr.
set -uo pipefail
cd "$1"
for f in test_*.py; do
  path=
  [[ $f == test_foreign_framework* ]] && path=.
  env ${path:+PYTHONPATH=$path} purba "$f" >"$TMPDIR/o" 2>"$TMPDIR/e"
  rc=$?
  echo "\$ ${path:+PYTHONPATH=$path }purba $f"
  cat "$TMPDIR/o"
  echo "exit $rc, stderr $(wc -c <"$TMPDIR/e") bytes"
  echo
done
```

</details>

<details><summary>Output of <code>bash mk.sh cases && bash run.sh cases</code></summary>

```text
$ purba test_assert_before_expectation.py
test_assert_before_expectation.py::test_refused project error: [assert-before-expectation] line 3: an assert ran in the act; one test checks one state; check this state in a test of its own
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_assert_before_expectation_s.py
test_assert_before_expectation_s.py::test_suppressed passed
    ⚠ suppressed [assert-before-expectation] line 4: an assert ran in the act; one test checks one state; check this state in a test of its own
      reason: the reason
1 case: 1 passed; 1 suppressed
exit 0, stderr 0 bytes

$ purba test_assert_in_reading.py
test_assert_in_reading.py::test_refused project error: [assert-in-reading] assert check() is True reaches an assert when read alone, and only an expectation asserts
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_assert_in_reading_s.py
test_assert_in_reading_s.py::test_suppressed project error: line 10 suppresses assert-in-reading, and an outcome cannot stand without that check
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_async.py
test_async.py::test_async project error: purba cannot run an async test yet
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_class.py
test_class.py::TestBox::test_method project error: purba cannot call a method of a class
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_computed_expected.py
test_computed_expected.py::test_refused project error: [computed-expected] line 6 computes N, and an expected value is a literal
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_computed_expected_s.py
test_computed_expected_s.py::test_suppressed passed
    ⚠ suppressed [computed-expected] line 7 computes N, and an expected value is a literal
      reason: the reason
1 case: 1 passed; 1 suppressed
exit 0, stderr 0 bytes

$ purba test_def_under_block.py
test_def_under_block.py::test_refused project error: [def-under-block] the def sits under `if`, and purba cannot see whether import binds it
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_def_under_block_s.py
test_def_under_block_s.py::test_suppressed project error: line 4 suppresses def-under-block, and a suppression cannot help: purba reads no expectation of such a test; [def-under-block] the def sits under `if`, and purba cannot see whether import binds it
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_foreign_decorator.py
test_foreign_decorator.py::test_refused project error: [foreign-decorator] the decorator keep is not purba's, and purba cannot see what it does
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_foreign_decorator_s.py
test_foreign_decorator_s.py::test_suppressed passed
    ⚠ suppressed [foreign-decorator] the decorator keep is not purba's, and purba cannot see what it does
      reason: the reason
1 case: 1 passed; 1 suppressed
exit 0, stderr 0 bytes

$ PYTHONPATH=. purba test_foreign_framework.py
test_foreign_framework.py::test_refused project error: [foreign-framework] line 1 imports pytest, and a test module imports no other test framework
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ PYTHONPATH=. purba test_foreign_framework_s.py
test_foreign_framework_s.py::test_suppressed passed
    ⚠ suppressed [foreign-framework] line 1 imports pytest, and a test module imports no other test framework
      reason: the reason
1 case: 1 passed; 1 suppressed
exit 0, stderr 0 bytes

$ purba test_generator.py
test_generator.py::test_generator project error: the test is a generator, and purba does not iterate it
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_helper.py
test_helper.py::test_unittest_helper project error: [no-expectation] no expectation stated
test_helper.py::test_own_helper project error: [assert-before-expectation] line 17 reaches line 9 of check, which ran an assert in the act; one test checks one state; check this state in a test of its own
2 cases: 2 blocked; 2 project errors
exit 4, stderr 0 bytes

$ purba test_hook_replaced.py
test_hook_replaced.py::test_refused project error: [hook-replaced] line 9 replaced sys.unraisablehook, and a test keeps purba's hooks
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_hook_replaced_s.py
test_hook_replaced_s.py::test_suppressed project error: line 8 suppresses hook-replaced, and an outcome cannot stand without that check
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_iterator_read.py
test_iterator_read.py::test_refused project error: [iterator-read] line 3 reads it, an iterator that one reading empties; make it a list in the act
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_iterator_read_s.py
test_iterator_read_s.py::test_suppressed passed
    ⚠ suppressed [iterator-read] line 4 reads it, an iterator that one reading empties; make it a list in the act
      reason: the reason
1 case: 1 passed; 1 suppressed
exit 0, stderr 0 bytes

$ purba test_mock_without_spec.py
test_mock_without_spec.py::test_refused project error: [mock-without-spec] line 5 makes a mock with no spec, and a mock has the spec of what it stands for
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_mock_without_spec_s.py
test_mock_without_spec_s.py::test_suppressed passed
    ⚠ suppressed [mock-without-spec] line 6 makes a mock with no spec, and a mock has the spec of what it stands for
      reason: the reason
1 case: 1 passed; 1 suppressed
exit 0, stderr 0 bytes

$ purba test_name_bound_again.py
test_name_bound_again.py::test_refused project error: [name-bound-again] line 5 binds test_refused again, and purba cannot see what the name then holds
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_name_bound_again_s.py
test_name_bound_again_s.py::test_suppressed passed
    ⚠ suppressed [name-bound-again] line 6 binds test_suppressed again, and purba cannot see what the name then holds
      reason: the reason
1 case: 1 passed; 1 suppressed
exit 0, stderr 0 bytes

$ purba test_name_without_def.py
test_name_without_def.py::test_refused project error: [name-without-def] line 5 binds test_refused with no def, and purba cannot see what the name holds
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_name_without_def_s.py
test_name_without_def_s.py::test_suppressed project error: [name-without-def] line 6 binds test_suppressed with no def, and purba cannot see what the name holds
test_name_without_def_s.py project error: line 1 suppresses name-without-def, and a suppression cannot help: purba reads no expectation of such a test
1 case: 1 blocked; 2 project errors
exit 4, stderr 0 bytes

$ purba test_no_expectation.py
test_no_expectation.py::test_refused project error: [no-expectation] no expectation stated
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_no_expectation_s.py
test_no_expectation_s.py::test_suppressed project error: line 1 suppresses no-expectation, and an outcome cannot stand without that check
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_no_item.py
test_no_item.py::test_refused project error: [no-item] line 3 checks each item of xs, and xs holds no item
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_no_item_s.py
test_no_item_s.py::test_suppressed project error: line 1 suppresses no-item, and an outcome cannot stand without that check
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_not_one_comparison.py
test_not_one_comparison.py::test_refused project error: [not-one-comparison] line 3 is not one comparison, and an expectation compares a reading by one operator, or reads not x, isinstance(x, T), x.startswith(y) or x.endswith(y)
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_not_one_comparison_s.py
test_not_one_comparison_s.py::test_suppressed passed
    ⚠ suppressed [not-one-comparison] line 4 is not one comparison, and an expectation compares a reading by one operator, or reads not x, isinstance(x, T), x.startswith(y) or x.endswith(y)
      reason: the reason
1 case: 1 passed; 1 suppressed
exit 0, stderr 0 bytes

$ purba test_param.py
test_param.py::test_param project error: the parameter x has no default, and purba cannot see which fixture builds it
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_patched_name.py
test_patched_name.py::test_refused project error: [patched-name] line 5 patches os.environ["PURBA_PROBE"], and a stand-in enters a test as an argument
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_patched_name_s.py
test_patched_name_s.py::test_suppressed passed
    ⚠ suppressed [patched-name] line 6 patches os.environ["PURBA_PROBE"], and a stand-in enters a test as an argument
      reason: the reason
1 case: 1 passed; 1 suppressed
exit 0, stderr 0 bytes

$ purba test_private.py
test_private.py::test_private passed
    ⚠ line 5 reads the private name _default_encoder
1 case: 1 passed
exit 0, stderr 0 bytes

$ purba test_readings_differ.py
test_readings_differ.py::test_refused project error: [readings-differ] assert seen == [1] holds after the expectations before it, and not when read alone
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_readings_differ_s.py
test_readings_differ_s.py::test_suppressed project error: line 4 suppresses readings-differ, and an outcome cannot stand without that check
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_returned_value.py
test_returned_value.py::test_refused project error: [returned-value] the test returns a value, and purba does not read it
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_returned_value_s.py
test_returned_value_s.py::test_suppressed project error: line 1 suppresses returned-value, and a suppression cannot help: purba reads no expectation of such a test; [returned-value] the test returns a value, and purba does not read it
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_second_path.py
test_second_path.py::test_refused project error: [second-path] line 3 went one way only, and the lines before the first expectation take one path
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_second_path_s.py
test_second_path_s.py::test_suppressed passed
    ⚠ suppressed [second-path] line 4 went one way only, and the lines before the first expectation take one path
      reason: the reason
1 case: 1 passed; 1 suppressed
exit 0, stderr 0 bytes

$ purba test_swallowed_raise.py
test_swallowed_raise.py::test_refused project error: [swallowed-raise] the with at line 5 swallowed a raise, and line 7 did not run
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_swallowed_raise_s.py
test_swallowed_raise_s.py::test_suppressed passed
    ⚠ suppressed [swallowed-raise] the with at line 6 swallowed a raise, and line 8 did not run
      reason: the reason
1 case: 1 passed; 1 suppressed
exit 0, stderr 0 bytes

$ purba test_type_alone.py
test_type_alone.py::test_refused project error: [type-alone] line 13 expects Closed by its type alone; bind except Closed as e: and check str(e)
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

$ purba test_type_alone_s.py
test_type_alone_s.py::test_suppressed passed
    ⚠ suppressed [type-alone] line 14 expects Closed by its type alone; bind except Closed as e: and check str(e)
      reason: the reason
1 case: 1 passed; 1 suppressed
exit 0, stderr 0 bytes

```

</details>

### Two shapes that the cases avoid

A suppression of `name-without-def` above the binding is above no test. The twin uses `suppress-module` instead. A test that replaces a hook in its own body is refused as `patched-name` first, so the case of `hook-replaced` replaces it through a helper.

> [The corrections](https://github.com/kalonji-tools/purba/issues/1067#issuecomment-6962491831), item 2: the run below replaced `threading.excepthook`; for another hook in the body, the claim is unmeasured.

```text
$ cat -n test_site.py
     1	def check():
     2	    assert 1 == 1
     3	
     4	
     5	# purba: suppress[name-without-def] the reason
     6	test_suppressed = check
$ purba test_site.py
test_site.py::test_suppressed project error: [name-without-def] line 6 binds test_suppressed with no def, and purba cannot see what the name holds
test_site.py project error: line 5 suppresses above no test
1 case: 1 blocked; 2 project errors
exit 4, stderr 0 bytes

$ cat -n test_direct_hook.py
     1	import threading
     2	
     3	
     4	def test_refused():
     5	    threading.excepthook = print
     6	    assert 1 == 1
$ purba test_direct_hook.py
test_direct_hook.py::test_refused project error: [patched-name] line 5 patches threading.excepthook, and a stand-in enters a test as an argument
1 case: 1 blocked; 1 project error
exit 4, stderr 0 bytes

```

### The files of `tests/` that send each check

```text
$ for n in <the 20 names>; do git grep -l -F "[$n]" fb2dbee2 -- "tests/*.bats"; done
foreign-decorator          
foreign-framework          framework.bats 
name-bound-again           twice.bats 
not-one-comparison         iterable.bats skeleton.bats strict.bats suppress.bats 
computed-expected          skeleton.bats strict.bats suppress.bats 
second-path                rules.bats 
assert-before-expectation  kinds.bats optimize.bats rules.bats skeleton.bats strict.bats suppress.bats 
swallowed-raise            rules.bats 
patched-name               fault.bats interrupt.bats kinds.bats patch.bats rules.bats 
mock-without-spec          interrupt.bats patch.bats 
iterator-read              iterable.bats 
type-alone                 expect_raise.bats 
no-expectation             kinds.bats skeleton.bats 
readings-differ            kinds.bats rules.bats 
assert-in-reading          rules.bats 
hook-replaced              rules.bats strict.bats 
no-item                    iterable.bats 
def-under-block            skeleton.bats 
name-without-def           skeleton.bats 
returned-value             suppress.bats 
```

No file of `tests/` sends `[foreign-decorator]`.

> [The corrections](https://github.com/kalonji-tools/purba/issues/1067#issuecomment-6962491831), item 7: the command above holds a placeholder and does not print this table; that item gives the command that does, and says what its matcher counts.

Assisted-by: Claude:claude-opus-5-5



## Red probe

Head `0c0a85c6`. Its two commits add tests alone, so its code is `0cc2ba39`'s. The Rust tests ran by `cargo test` on that head. The bats tests ran on a wheel of `0cc2ba39`, built by `maturin build` in a clone at that commit.

| test | issue | on `0cc2ba39` | the reason in the plan |
|---|---|---|---|
| `parse.rs` `an_input_stands_alone_or_as_an_item_a_key_or_a_value_of_an_expected_value` | #1602 | does not build: `cannot find function inputs_of` | ✓ |
| `parse.rs` `a_dict_that_spreads_a_literal_dict_is_a_literal` | #1602 | does not build: same binary | ✓ the binary; `is_literal` refusing `**` shows in the wheel run of `test_spread` below |
| `select.rs` `an_input_inside_the_expected_list_tuple_set_or_dict_of_a_test_with_no_case_is_refused` | #1602 | fails: `test_spread` is refused | ✓; the wheel run of its module below shows each other line |
| `load.rs` `a_list_on_the_left_that_holds_an_input_of_the_test_is_the_expected_value` | #1602 | fails: `expected: "['ANN']"` | ✓ |
| `case.bats` "an input that each case gives sits inside the expected list, tuple, set or dict" | #1602 | exit 4: 8 `computes […]` | ✓ |
| `case_refused.bats` "computed-expected judges each case's value of an input inside the expected list" | #1602 | `computes [name]`, `computes {name: 1}`, no case's value judged | ✓ |
| `load.rs` `an_input_of_the_test_alone_on_the_left_is_the_expected_value` | #1628 | fails: `expected: "'ANN'"`, `a bool is not an int`, `[0]  name  'ann'     item  'ANN'` | ✓ |
| `case.bats` "an input on the left of a comparison shows as the expected value" | #1628 | `expected  'ANN'` | ✓ |

<details><summary>The script and its output</summary>

```bash
#!/usr/bin/env bash
# The red probe of PR #1629: each new test on the code of 0cc2ba39.
# The branch head holds the tests alone, so its code is 0cc2ba39's.
set -uo pipefail
W=<the worktree of the branch>
D=/tmp/claude-1602-894c2b
cd "$W"
echo "head $(git rev-parse --short=8 HEAD); code of $(git rev-parse --short=8 HEAD~2) (git diff HEAD~2 -- crates/*/src python: $(git diff --stat HEAD~2 -- 'crates/*/src' python | wc -l) lines)"
LD_LIBRARY_PATH=$(mise exec -- python -c 'import sysconfig; print(sysconfig.get_config_var("LIBDIR"))')
export LD_LIBRARY_PATH
run() { echo; echo "\$ $*"; "$@" 2>&1 | grep -v -E '^\s*(Compiling|Downloaded|Downloading|Blocking|Locking|Adding|Updating|Fetching)\b'; echo "exit ${PIPESTATUS[0]}"; }
run mise exec -- cargo test -q -p purba-parsing --test parse -- an_input_stands_alone a_dict_that_spreads
run mise exec -- cargo test -q -p purba-selection --test select -- an_input_inside_the_expected
run mise exec -- cargo test -q -p purba-assertion --test load -- a_list_on_the_left an_input_of_the_test_alone
echo
echo "# the wheel of 0cc2ba39: $D/venv, built by $D/build.sh"
PATH="$D/venv/bin:$PATH" run mise exec -- bats --print-output-on-failure tests/case.bats -f 'an input (that each case gives sits inside|on the left of a comparison)'
PATH="$D/venv/bin:$PATH" run mise exec -- bats --print-output-on-failure tests/case_refused.bats -f 'value of an input inside the expected list'
```

```text
head 0c0a85c6; code of 0cc2ba39 (git diff HEAD~2 -- crates/*/src python: 0 lines)

$ mise exec -- cargo test -q -p purba-parsing --test parse -- an_input_stands_alone a_dict_that_spreads
error[E0425]: cannot find function `inputs_of` in crate `purba_parsing`
    --> crates/parsing/tests/parse.rs:1570:37
     |
1570 |         .map(|right| purba_parsing::inputs_of(right, |name| name == "name" || name == "other"))
     |                                     ^^^^^^^^^ not found in `purba_parsing`

For more information about this error, try `rustc --explain E0425`.
error: could not compile `purba-parsing` (test "parse") due to 1 previous error
exit 101

$ mise exec -- cargo test -q -p purba-selection --test select -- an_input_inside_the_expected

running 1 test
an_input_inside_the_expected_list_tuple_set_or_dict_of_a_test_with_no_case_is_refused --- FAILED

failures:

---- an_input_inside_the_expected_list_tuple_set_or_dict_of_a_test_with_no_case_is_refused stdout ----

thread 'an_input_inside_the_expected_list_tuple_set_or_dict_of_a_test_with_no_case_is_refused' (2564875) panicked at crates/selection/tests/select.rs:1390:5:
assertion `left == right` failed: a dict that spreads a literal dict is a literal
  left: []
 right: ["test_m.py::test_spread"]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    an_input_inside_the_expected_list_tuple_set_or_dict_of_a_test_with_no_case_is_refused

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 89 filtered out; finished in 0.00s

error: test failed, to rerun pass `-p purba-selection --test select`
exit 101

$ mise exec -- cargo test -q -p purba-assertion --test load -- a_list_on_the_left an_input_of_the_test_alone

running 2 tests
a_list_on_the_left_that_holds_an_input_of_the_test_is_the_expected_value --- FAILED
an_input_of_the_test_alone_on_the_left_is_the_expected_value --- FAILED

failures:

---- a_list_on_the_left_that_holds_an_input_of_the_test_is_the_expected_value stdout ----

thread 'a_list_on_the_left_that_holds_an_input_of_the_test_is_the_expected_value' (2565780) panicked at crates/assertion/tests/load.rs:1229:5:
assertion `left == right` failed: the side that holds an input shows as the expected value, on the left too
  left: [("returned", [(0, false)], [Values { expected: "['ANN']", reading: "['ann']", why: None }])]
 right: [("returned", [(0, false)], [Values { expected: "['ann']", reading: "['ANN']", why: None }])]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- an_input_of_the_test_alone_on_the_left_is_the_expected_value stdout ----

thread 'an_input_of_the_test_alone_on_the_left_is_the_expected_value' (2565781) panicked at crates/assertion/tests/load.rs:1263:5:
assertion `left == right` failed: an input on the left is the expected value: the act's value shows as the reading, the why of a bool names the class of the reading first, and the line of an item of an all() shows the item alone
  left: [("returned", [(0, false)], [Values { expected: "'ANN'", reading: "'ann'", why: None }]), ("returned", [(1, false)], [Values { expected: "1", reading: "True", why: Some("a bool is not an int") }]), ("returned", [(2, false)], [Items { heading: "the first item that breaks  name == item", items: ["[0]  name  'ann'     item  'ANN'"] }])]
 right: [("returned", [(0, false)], [Values { expected: "'ann'", reading: "'ANN'", why: None }]), ("returned", [(1, false)], [Values { expected: "True", reading: "1", why: Some("an int is not a bool") }]), ("returned", [(2, false)], [Items { heading: "the first item that breaks  name == item", items: ["[0]  'ANN'"] }])]


failures:
    a_list_on_the_left_that_holds_an_input_of_the_test_is_the_expected_value
    an_input_of_the_test_alone_on_the_left_is_the_expected_value

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 35 filtered out; finished in 0.01s

error: test failed, to rerun pass `-p purba-assertion --test load`
exit 101

# the wheel of 0cc2ba39: /tmp/claude-1602-894c2b/venv, built by /tmp/claude-1602-894c2b/build.sh

$ mise exec -- bats --print-output-on-failure tests/case.bats -f an input (that each case gives sits inside|on the left of a comparison)
1..2
not ok 1 an input that each case gives sits inside the expected list, tuple, set or dict
# (in test file tests/case.bats, line 398)
#   `run -1 --separate-stderr purba test_inside.py' failed, expected exit code 1, got 4
# test_inside.py::test_list project error: [computed-expected] line 17 computes [name], and an expected value is a literal
# test_inside.py::test_tuple project error: [computed-expected] line 26 computes (name,), and an expected value is a literal
# test_inside.py::test_set project error: [computed-expected] line 35 computes {name}, and an expected value is a literal
# test_inside.py::test_rows project error: [computed-expected] line 44 computes {name: rank}, and an expected value is a literal
# test_inside.py::test_nested project error: [computed-expected] line 53 computes {"members": [name]}, and an expected value is a literal
# test_inside.py::test_spread project error: [computed-expected] line 62 computes {**base}, and an expected value is a literal
# test_inside.py::test_left project error: [computed-expected] line 71 computes library.members, and an expected value is a literal
# test_inside.py::test_twice project error: [computed-expected] line 81 computes {name: 1}, and an expected value is a literal
# 8 cases: 8 blocked; 8 project errors
# rerun 8 blocked: purba @.purba/failed.q
# Last output:
# test_inside.py::test_list project error: [computed-expected] line 17 computes [name], and an expected value is a literal
# test_inside.py::test_tuple project error: [computed-expected] line 26 computes (name,), and an expected value is a literal
# test_inside.py::test_set project error: [computed-expected] line 35 computes {name}, and an expected value is a literal
# test_inside.py::test_rows project error: [computed-expected] line 44 computes {name: rank}, and an expected value is a literal
# test_inside.py::test_nested project error: [computed-expected] line 53 computes {"members": [name]}, and an expected value is a literal
# test_inside.py::test_spread project error: [computed-expected] line 62 computes {**base}, and an expected value is a literal
# test_inside.py::test_left project error: [computed-expected] line 71 computes library.members, and an expected value is a literal
# test_inside.py::test_twice project error: [computed-expected] line 81 computes {name: 1}, and an expected value is a literal
# 8 cases: 8 blocked; 8 project errors
# rerun 8 blocked: purba @.purba/failed.q
not ok 2 an input on the left of a comparison shows as the expected value
# (in test file tests/case.bats, line 423)
#   `diff -u - <(printf '%s\n' "${output}") <<'LINES' || false' failed
# --- -	2026-12-18 19:00:20.264357660 +0100
# +++ /dev/fd/63	2026-12-18 19:00:20.261603471 +0100
# @@ -1,6 +1,6 @@
#  test_input_left.py::test_left::left failed
#      assert name == got
# -      expected  'ann'
# -      reading   'ANN'
# +      expected  'ANN'
# +      reading   'ann'
#  1 case: 1 failed
#  rerun 1 failed: purba @.purba/failed.q
# Last output:
# test_input_left.py::test_left::left failed
#     assert name == got
#       expected  'ANN'
#       reading   'ann'
# 1 case: 1 failed
# rerun 1 failed: purba @.purba/failed.q
exit 1

$ mise exec -- bats --print-output-on-failure tests/case_refused.bats -f value of an input inside the expected list
1..1
not ok 1 computed-expected judges each case's value of an input inside the expected list
# (in test file tests/case_refused.bats, line 381)
#   `diff -u - <(printf '%s\n' "${output}") <<LINES || false' failed
# --- -	2026-12-18 19:00:20.540974564 +0100
# +++ /dev/fd/63	2026-12-18 19:00:20.537611899 +0100
# @@ -1,5 +1,5 @@
# -test_inside.py::test_join::upper project error: [computed-expected] upper gives name the value "ann".upper() (line 9), and an expected value is a literal
# -test_inside.py::test_rows::left project error: [computed-expected] line 15 compares to the input name, and an expected value is a literal
# +test_inside.py::test_join project error: [computed-expected] line 6 computes [name], and an expected value is a literal
# +test_inside.py::test_rows project error: [computed-expected] line 15 computes {name: 1}, and an expected value is a literal
#      ⚠ suppressed [default-with-cases] test_rows has cases, so each case names each input: drop the default of name, `= "ann"`; give `name="ann"` in left (line 18)
#        reason: the default shows the usual name
#  2 cases: 2 blocked; 2 project errors; 1 suppressed
# Last output:
# test_inside.py::test_join project error: [computed-expected] line 6 computes [name], and an expected value is a literal
# test_inside.py::test_rows project error: [computed-expected] line 15 computes {name: 1}, and an expected value is a literal
#     ⚠ suppressed [default-with-cases] test_rows has cases, so each case names each input: drop the default of name, `= "ann"`; give `name="ann"` in left (line 18)
#       reason: the default shows the usual name
# 2 cases: 2 blocked; 2 project errors; 1 suppressed
# rerun 2 blocked: purba @.purba/failed.q
exit 1
```

The module of the selection test, on the same wheel:

```text
$ purba test_m.py   # wheel of 0cc2ba39; the module text of the selection test
test_m.py::test_list project error: [computed-expected] line 2 computes [n], and an expected value is a literal
test_m.py::test_two project error: [computed-expected] line 5 computes {"a": n, "b": m}, and an expected value is a literal
test_m.py::test_left project error: [computed-expected] line 8 compares to the name x, and an expected value is a literal
test_m.py::test_star project error: [computed-expected] line 11 computes [*n], and an expected value is a literal
test_m.py::test_operator project error: [computed-expected] line 14 computes [n + 1], and an expected value is a literal
test_m.py::test_spread project error: [computed-expected] line 17 computes {**{"a": 1}}, and an expected value is a literal
6 cases: 6 blocked; 6 project errors
rerun 6 blocked: purba @.purba/failed.q
exit 4
```

</details>

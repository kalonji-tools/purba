## Probe 1: the tests on `ccdc0701`

The test commit is `ccdc0701`, on `f1fcc80f`, so each run below runs the new tests on the code before the change. Each ran on Linux, in the worktree of `ccdc0701` with a clean tree: cargo 1.103.0-nightly (27b02cce6 2026-12-18), maturin 1.15.0, Python 3.12.14 and Bats 1.14.0. `cargo test` stops at a test file that does not build, so the two such files ran on their own.

### 1. Two test files do not build

```text
$ cargo test -p purba-errors --test near --no-fail-fast
error[E0432]: unresolved imports `purba_errors::edits`, `purba_errors::either`, `purba_errors::near`, `purba_errors::nearest`
 --> crates/errors/tests/near.rs:1:20
  |
1 | use purba_errors::{edits, either, near, nearest};
  |                    ^^^^^  ^^^^^^  ^^^^  ^^^^^^^ no `nearest` in the root
  |                    |      |       |
  |                    |      |       no `near` in the root
  |                    |      no `either` in the root
  |                    no `edits` in the root

For more information about this error, try `rustc --explain E0432`.
error: could not compile `purba-errors` (test "near") due to 1 previous error

$ cargo test -p purba-query --test alias --no-fail-fast
error[E0308]: mismatched types
   --> crates/query/tests/alias.rs:633:59
    = note: expected fn pointer `for<'a, 'b, 'c> fn(&'b _, &'c [&'a str]) -> Option<&'a str>`
                  found fn item `for<'a, 'b, 'c> fn(&'b _, &'c [&'a str]) -> Vec<&'a str> {initial}`
error[E0308]: mismatched types
  --> crates/query/tests/alias.rs:53:44
   = note: expected fn pointer `for<'a, 'b, 'c> fn(&'b _, &'c [&'a str]) -> Option<&'a str>`
                 found fn item `for<'a, 'b, 'c> fn(&'b _, &'c [&'a str]) -> Vec<&'a str> {initial}`
error[E0308]: mismatched types
  --> crates/query/tests/alias.rs:59:50
   = note: expected fn pointer `for<'a, 'b, 'c> fn(&'b _, &'c [&'a str]) -> Option<&'a str>`
                 found fn item `for<'a, 'b, 'c> fn(&'b _, &'c [&'a str]) -> Vec<&'a str> {initial}`
error[E0308]: mismatched types
   --> crates/query/tests/alias.rs:620:57
    = note: expected fn pointer `for<'a, 'b, 'c> fn(&'b _, &'c [&'a str]) -> Option<&'a str>`
                  found fn item `for<'a, 'b, 'c> fn(&'b _, &'c [&'a str]) -> Vec<&'a str> {initial}`
error[E0308]: mismatched types
   --> crates/query/tests/alias.rs:377:59
    = note: expected fn pointer `for<'a, 'b, 'c> fn(&'b _, &'c [&'a str]) -> Option<&'a str>`
                  found fn item `for<'a, 'b, 'c> fn(&'b _, &'c [&'a str]) -> Vec<&'a str> {initial}`
error[E0308]: mismatched types
   --> crates/query/tests/alias.rs:361:49
    = note: expected fn pointer `for<'a, 'b, 'c> fn(&'b _, &'c [&'a str]) -> Option<&'a str>`
                  found fn item `for<'a, 'b, 'c> fn(&'b _, &'c [&'a str]) -> Vec<&'a str> {initial}`
error[E0308]: mismatched types
   --> crates/query/tests/alias.rs:365:49
    = note: expected fn pointer `for<'a, 'b, 'c> fn(&'b _, &'c [&'a str]) -> Option<&'a str>`
                  found fn item `for<'a, 'b, 'c> fn(&'b _, &'c [&'a str]) -> Vec<&'a str> {initial}`
error[E0308]: mismatched types
   --> crates/query/tests/alias.rs:283:9
    = note: expected enum `Option<(&str, &str)>`
              found array `[(&str, &str); 1]`
error[E0308]: mismatched types
   --> crates/query/tests/alias.rs:306:9
    = note: expected enum `Option<(&str, &str)>`
              found array `[(&str, &str); 2]`
error[E0308]: mismatched types
   --> crates/query/tests/alias.rs:292:9
    = note: expected enum `Option<(&str, &str)>`
              found array `[(&str, &str); 0]`
error[E0308]: mismatched types
   --> crates/query/tests/alias.rs:297:9
    = note: expected enum `Option<(&str, &str)>`
              found array `[(&str, &str); 0]`
error: could not compile `purba-query` (test "alias") due to 11 previous errors
```

### 2. Sixteen tests fail in the other test files

```text
$ cargo test --workspace --exclude purba-errors --exclude purba-query --all-targets --no-fail-fast
test a_bare_word_that_names_nothing_names_the_nearer_of_an_id_and_an_alias ... FAILED
test a_glob_that_matches_no_test_file_names_the_nearest_file ... FAILED
test a_key_as_near_two_dials_names_each ... FAILED
test a_longer_first_word_is_near_test_within_a_third_of_its_letters ... FAILED
test an_id_as_near_two_files_names_each ... FAILED
test a_prefix_near_purba_names_the_known_failure ... FAILED
test a_prefix_near_purba_refuses_its_test ... FAILED
test a_purba_variable_within_a_third_of_its_letters_of_a_dial_names_the_dial_sorted_by_name ... FAILED
test a_tag_as_near_two_registered_tags_names_each ... FAILED
test a_term_of_either_system_that_names_nothing_is_refused ... FAILED
test a_test_with_a_tag_that_the_table_does_not_hold_is_refused_and_the_others_run ... FAILED
test a_variable_as_near_two_dials_names_each ... FAILED
test each_key_that_no_dial_owns_names_the_nearest_dial_sorted_by_key ... FAILED
test each_refused_value_reads_in_its_words ... FAILED
test name_counts_the_case_of_letters ... FAILED
test the_key_of_a_dial_that_is_not_taken_is_unknown ... FAILED
```

The run passes 646 tests and fails these 16. `cargo test -p purba-errors --lib --test outcome --test tally` passes 14, and `cargo test -p purba-query --lib --test parse` passes 25. Each failure is the reason in the plan's row:

| test | `f1fcc80f` gives | the test asks for |
|---|---|---|
| `environment.rs` L119 `a_variable_as_near_two_dials_names_each` | `the nearest is PURBA_AC` | `the nearest is PURBA_AC or PURBA_AD` |
| `environment.rs` L78 `a_purba_variable_within_a_third_of_its_letters_of_a_dial_names_the_dial_sorted_by_name` | no line for `PURBA_WORK` | `PURBA_WORK is no variable of purba; the nearest is PURBA_WORKERS` |
| `gather.rs` L67 `the_key_of_a_dial_that_is_not_taken_is_unknown` | `timeout under [tool.purba] is no setting of purba; the nearest is workers` | the line ends after `setting of purba` |
| `project.rs` L96 `a_key_as_near_two_dials_names_each` | `the nearest is test` | `the nearest is test or tea` |
| `project.rs` L65 `each_key_that_no_dial_owns_names_the_nearest_dial_sorted_by_key` | `queries under [tool.purba] is no setting of purba; the nearest is workers` | the line ends after `setting of purba` |
| `aliases.rs` L245 `a_bare_word_that_names_nothing_names_the_nearer_of_an_id_and_an_alias` | `the nearest alias is fast` | `the nearest alias is fast or last` |
| `known_failure.rs` L320 `a_prefix_near_purba_names_the_known_failure` | `test_two_edits` is picked | `test_two_edits refused: line 16 starts # porbo:; did you mean # purba: known_failure[parser #487]?` |
| `tag.rs` L549 `a_prefix_near_purba_refuses_its_test` | `test_two_edits` is picked | `test_two_edits refused: line 41 starts # porbo:; did you mean # purba: tag[slow]?` |
| `name_near.rs` L119 `a_longer_first_word_is_near_test_within_a_third_of_its_letters` | no line for `latest_value` | `[name-near] latest_value is not a test, and its name is near the prefix test` |
| `platform.rs` L167 `a_term_of_either_system_that_names_nothing_is_refused` | `the nearest is tests/other_system/test_o.py` | `the nearest is tests/other_system/test_o.py or tests/test_a.py` |
| `query.rs` L364 `a_glob_that_matches_no_test_file_names_the_nearest_file` | `the nearest is tests/test_a.py` | `the nearest is tests/test_a.py or tests/test_b.py` |
| `query.rs` L607 `name_counts_the_case_of_letters` | `the nearest name is test_add` | `the nearest name is test_add, test_sub or test_mul` |
| `query.rs` L656 `an_id_as_near_two_files_names_each` | `the nearest is tests/test_a.py` | `the nearest is tests/test_a.py or tests/test_b.py` |
| `tag.rs` L275 `a_test_with_a_tag_that_the_table_does_not_hold_is_refused_and_the_others_run` | `holds no tag "a.b"; did you mean "slow"?` | `holds no tag "a.b"` |
| `tag.rs` L296 `a_tag_as_near_two_registered_tags_names_each` | `did you mean "show"?` | `did you mean "show" or "slow"?` |
| `test_files_dial.rs` L106 `each_refused_value_reads_in_its_words` | `the nearest is test_*.py` | `the nearest is test_*.py, tests.py or test.py` |

Two tests stop at their first failing row, so this run does not reach the rows after it. In `each_refused_value_reads_in_its_words`, `test*.py` fails, and the row of `7`, `1.5` and `true` comes later; bats test 486 below shows the line of `7` on `f1fcc80f`. In `a_longer_first_word_is_near_test_within_a_third_of_its_letters`, `latest_value` fails, and `attest_x` comes later.

The rewritten tests whose lines the change keeps pass:

```text
test a_variable_beyond_a_third_of_its_letters_or_outside_purba_is_ignored ... ok
test a_name_beyond_a_third_of_its_letters_from_test_or_with_test_in_another_word_gives_no_line ... ok
```

### 3. Ten bats tests fail

In each diff, `-` is the line that the test asks for, and `+` is the line that `f1fcc80f` prints. The two tests of `tag.bats` print the stderr that `f1fcc80f` gives, and ask for the line without `; did you mean …`.

```text
$ mise run test:wheel
not ok 49 a key of a case as near two or more inputs names each, in the order of the test's inputs
# (in test file tests/case_refused.bats, line 431)
# -test_tied.py::test_tied::tied project error: tied (line 8) gives user4, which is no input of test_tied: did you mean user2, user3 or user1?
# +test_tied.py::test_tied::tied project error: tied (line 8) gives user4, which is no input of test_tied: did you mean user2?
not ok 242 a term of the other system's query that names nothing is a project error here
#  in test file tests/platform.bats, line 191)
# -pyproject.toml project error: macos under [tool.purba.platform]: path(tests/othr_system/**) names no test file; the nearest is tests/other_system/test_o.py or tests/test_a.py
# +pyproject.toml project error: macos under [tool.purba.platform]: path(tests/othr_system/**) names no test file; the nearest is tests/other_system/test_o.py
not ok 456 a key of a case that the test does not take is refused with no name
# (in test file tests/strictness.bats, line 1091)
# -test_unknown_key.py::test_unknown_key::typo project error: typo (line 8) gives m, which is no input of test_unknown_key: did you mean n?
# +test_unknown_key.py::test_unknown_key::typo project error: typo (line 8) gives m, which is no input of test_unknown_key: test_unknown_key takes n
not ok 476 a table in the user's file changes nothing
# (in test file tests/tag.bats, line 195)
# purba: invocation error: [tool.purba.tags] holds no tag "slow"; did you mean "network"?
not ok 477 a tag in an alias names its error only when the query calls the alias
# (in test file tests/tag.bats, line 218)
# purba: invocation error: [tool.purba.tags] holds no tag "flaky"; did you mean "slow"?
not ok 482 a pattern outside the closed list names the nearest, each on a tie, and no test runs
#  in test file tests/test_files.bats, line 174)
# -pyproject.toml project error: test-files under [tool.purba] holds test*.py, which is none of test_*.py, *_test.py, tests.py and test.py; the nearest is test_*.py, tests.py or test.py
# +pyproject.toml project error: test-files under [tool.purba] holds test*.py, which is none of test_*.py, *_test.py, tests.py and test.py; the nearest is test_*.py
not ok 486 each item outside the closed list gives a line, and a number reads as written
#  in test file tests/test_files.bats, line 220)
# -pyproject.toml project error: test-files under [tool.purba] holds 7, which is none of test_*.py, *_test.py, tests.py and test.py
# +pyproject.toml project error: test-files under [tool.purba] holds 7, which is none of test_*.py, *_test.py, tests.py and test.py; the nearest is test.py
not ok 493 purba names each error of the project's file before it stops
#  in test file tests/test_files.bats, line 296)
# -pyproject.toml project error: workers under [tool.purba] is no setting of purba
# +pyproject.toml project error: workers under [tool.purba] is no setting of purba; the nearest is queries
not ok 494 purba names each dial's error in the order it takes them, and a far key names no dial
#  in test file tests/test_files.bats, line 313)
# -pyproject.toml project error: plates under [tool.purba] is no setting of purba
# +pyproject.toml project error: plates under [tool.purba] is no setting of purba; the nearest is platform
not ok 529 a key that the fixture does not take is refused before any fixture runs
# (in test file tests/use_refused.bats, line 246)
# -test_key.py::test_below project error: use(entry, …) gives athr, which is no parameter of entry (line 68): entry takes title, author
# -test_key.py::test_tie project error: use(db, …) gives user4, which is no parameter of db (line 77): did you mean user2, user3 or user1?
# +test_key.py::test_below project error: use(entry, …) gives athr, which is no parameter of entry (line 68): did you mean author?
# +test_key.py::test_tie project error: use(db, …) gives user4, which is no parameter of db (line 77): did you mean user3?
ok 31 name() picks each case of a test by the name of the test, and not by the name of a case
544 ok, 10 not ok, of 1..554
```

Test 529 also holds `authr`, one edit from `author`, and its line is the same on `f1fcc80f`. Test 31 passes: `name(few)` names `test_lend` once, as on `f1fcc80f`. The probe of the code will carry a mutant that keeps each copy of a name.

### 4. The scan of click and loguru, on two wheels

[Spec v2](https://github.com/kalonji-tools/purba/issues/1685#issuecomment-7985382702) counted this scan by a script that imitates the check, and moved it under "Not checked". Here purba runs it. The test files of click at `328622d2` and of loguru at `03de3240` are copied, each under a `pyproject.toml` that holds only `[tool.purba]`. They are 34 test files and a conftest of click, and 50 and a conftest of loguru. Neither package is installed, so no module loads, and purba blocks each case: 528 of click, and 700 of loguru.

The control holds `latest_value` and `tset_x` in `tests/test_control.py`, and `tset_y` in `tests/test_unloaded.py`, which imports `click`. Its last line shows that the check reads a module that does not load. `main` is the wheel of `ccdc0701`, whose code is `f1fcc80f`. `after` is the wheel of [`689fd9fb`](https://github.com/kalonji-tools/purba/commit/689fd9fb), built with `PURBA_NEAR_METRIC=rustc` and `PURBA_NEAR_TIE=each`.

```text
$ cat scan-run.sh
#!/usr/bin/env bash
# The scan of spec v2, on purba wheels: the name-near lines in click's and loguru's tests.
# WT is the worktree of ccdc0701, PROTO that of 689fd9fb, and SCAN holds the copies.
# main: the wheel of ccdc0701, whose code is f1fcc80f. after: the wheel of 689fd9fb,
# built with PURBA_NEAR_METRIC=rustc and PURBA_NEAR_TIE=each.
main=$WT/target/wheel-venv/bin/purba
after=$PROTO/target/wheel-venv/bin/purba
for name in main after; do
  bin=${!name}
  for r in control click loguru; do
    cd "$SCAN/$r" || exit 1
    rm -rf .purba
    out=$("$bin" 2>&1)
    echo "== $name $r: exit $? · $(grep -c 'name-near' <<<"$out") name-near lines"
    grep -E 'name-near|did not load' <<<"$out" | grep -E 'name-near|test_unloaded'
  done
done

$ scan-run.sh
== main control: exit 4 · 2 name-near lines
tests/test_control.py::tset_x project error: [name-near] tset_x is not a test, and its name is near the prefix test
tests/test_unloaded.py::tset_y project error: [name-near] tset_y is not a test, and its name is near the prefix test
tests/test_unloaded.py::test_uses blocked: tests/test_unloaded.py did not load
== main click: exit 4 · 0 name-near lines
== main loguru: exit 4 · 0 name-near lines
== after control: exit 4 · 3 name-near lines
tests/test_control.py::latest_value project error: [name-near] latest_value is not a test, and its name is near the prefix test
tests/test_control.py::tset_x project error: [name-near] tset_x is not a test, and its name is near the prefix test
tests/test_unloaded.py::tset_y project error: [name-near] tset_y is not a test, and its name is near the prefix test
tests/test_unloaded.py::test_uses blocked: tests/test_unloaded.py did not load
== after click: exit 4 · 0 name-near lines
== after loguru: exit 4 · 0 name-near lines
```

Under both wheels, no function of click or loguru is near `test`. The control shows that `after` counts a third of the word, and that `main` does not.

Assisted-by: Claude:claude-opus-5-5


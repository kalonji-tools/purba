## Probes 2

This replaces [the first probes](https://github.com/kalonji-tools/purba/pull/1328#issuecomment-7278750602). They ran on `66100b35`, a commit that only the agent's clone held, so no reader could check it. These ran on `ffb0d0bb`, the head of this pull request.

### A wheel of each head

Two wheels, CPython 3.12.14 on Linux: one of `8c8f152c`, and one of `ffb0d0bb`. `git diff --stat 8c8f152c b110d3a5 -- crates/*/src python Cargo.toml Cargo.lock pyproject.toml` prints nothing, so the wheel of `8c8f152c` stands for `main` at `b110d3a5`.

Each project is the project of the setup of [`tests/failed_q.bats`](https://github.com/kalonji-tools/purba/blob/b110d3a5/tests/failed_q.bats#L21-L41), so `tests/test_a.py::test_sub` fails, beside one more file. The script runs `purba`, `cat .purba/failed.q` and `purba @.purba/failed.q` in each project, then three typed queries, then a project whose only test file is `tests/test_a·b.py`.

<details><summary>The script</summary>

```bash
#!/usr/bin/env bash
# probe-1323.sh PURBA OUTDIR: run the two done-when cases of #1323 with the purba at PURBA,
# in projects built like tests/failed_q.bats's setup, under OUTDIR.
set -uo pipefail
purba=$1
out=$2
rm -rf "${out}"
mkdir -p "${out}"
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null

project() {
  local root="${out}/$1"
  mkdir -p "${root}/tests"
  printf '%s\n' '[tool.purba]' >"${root}/pyproject.toml"
  printf '%s\n' \
    'def test_add():' '    assert 1 + 1 == 2' '' \
    'def test_sub():' '    assert 2 - 1 == 2' >"${root}/tests/test_a.py"
  printf '%s\n' "${@:2}" >"${root}/tests/$(basename "$1").py"
  git -C "${root}" init --quiet
  git -C "${root}" add --all
  echo "${root}"
}

run_case() {
  local root=$1
  echo "===== $(basename "${root}")"
  (
    cd "${root}" || exit
    echo '$ purba'
    "${purba}"; echo "exit $?"
    echo '$ cat .purba/failed.q'
    cat .purba/failed.q
    echo '$ purba @.purba/failed.q'
    "${purba}" @.purba/failed.q; echo "exit $?"
  ) 2>&1
}

run_case "$(project test_dot 'def test_a·b():' '    assert 1 == 2')"
run_case "$(project test_cls 'class TestA·B:' '    def test_x(self):' '        assert 1 == 2')"
# control: a class with a name that ids already held
run_case "$(project test_plain 'class TestAB:' '    def test_x(self):' '        assert 1 == 2')"
# a mark: Devanagari virama
run_case "$(project test_hi 'def test_नमस्ते():' '    assert 1 == 2')"
# typed query of the new id, and an operator after it
(
  cd "${out}/test_dot" || exit
  echo '===== typed'
  echo "\$ purba 'tests/test_dot.py::test_a·b'"
  "${purba}" 'tests/test_dot.py::test_a·b'; echo "exit $?"
  echo "\$ purba 'name(a·b) | tests/test_a.py::test_add'"
  "${purba}" 'name(a·b) | tests/test_a.py::test_add'; echo "exit $?"
  echo "\$ purba 'tests/test_dot.py::test_a·c'"
  "${purba}" 'tests/test_dot.py::test_a·c'; echo "exit $?"
) 2>&1
# a path with ·, which stage one refused on main
(
  root="${out}/path_dot"
  mkdir -p "${root}/tests"
  printf '%s\n' '[tool.purba]' >"${root}/pyproject.toml"
  printf '%s\n' 'def test_x():' '    assert 1 == 2' >"${root}/tests/test_a·b.py"
  git -C "${root}" init --quiet
  git -C "${root}" add --all
  cd "${root}" || exit
  echo '===== path_dot'
  echo '$ purba'
  "${purba}"; echo "exit $?"
  echo '$ purba @.purba/failed.q'
  "${purba}" @.purba/failed.q; echo "exit $?"
) 2>&1
```

</details>

<details><summary><code>diff</code> of what <code>8c8f152c</code> printed (<code>&lt;</code>) against what <code>ffb0d0bb</code> printed (<code>&gt;</code>)</summary>

```diff
18,19c18,28
< purba: invocation error: .purba/failed.q: column 54: expected &, | or the end of the query
< exit 3
---
> tests/test_a.py::test_sub failed
>     assert 2 - 1 == 2
>       expected  2
>       reading   1
> tests/test_dot.py::test_a·b failed
>     assert 1 == 2
>       expected  2
>       reading   1
> 2 cases: 2 failed
> rerun 2 failed: purba @.purba/failed.q
> exit 1
34,35c43,50
< purba: invocation error: .purba/failed.q: column 25: expected &, | or the end of the query
< exit 3
---
> tests/test_cls.py::TestA·B::test_x project error: purba cannot call a method of a class
> tests/test_a.py::test_sub failed
>     assert 2 - 1 == 2
>       expected  2
>       reading   1
> 2 cases: 1 failed, 1 blocked; 1 project error
> rerun 1 failed, 1 blocked: purba @.purba/failed.q
> exit 1
75,76c90,100
< purba: invocation error: .purba/failed.q: column 55: expected &, | or the end of the query
< exit 3
---
> tests/test_a.py::test_sub failed
>     assert 2 - 1 == 2
>       expected  2
>       reading   1
> tests/test_hi.py::test_नमस्ते failed
>     assert 1 == 2
>       expected  2
>       reading   1
> 2 cases: 2 failed
> rerun 2 failed: purba @.purba/failed.q
> exit 1
79,80c103,109
< purba: invocation error: column 26: expected &, | or the end of the query
< exit 3
---
> tests/test_dot.py::test_a·b failed
>     assert 1 == 2
>       expected  2
>       reading   1
> 1 case: 1 failed
> rerun 1 failed: purba @.purba/failed.q
> exit 1
82,83c111,118
< purba: invocation error: column 7: expected )
< exit 3
---
> tests/test_a.py::test_add passed
> tests/test_dot.py::test_a·b failed
>     assert 1 == 2
>       expected  2
>       reading   1
> 2 cases: 1 passed, 1 failed
> rerun 1 failed: purba @.purba/failed.q
> exit 1
85c120
< purba: invocation error: column 26: expected &, | or the end of the query
---
> purba: invocation error: tests/test_dot.py::test_a·c names no test; the nearest is tests/test_dot.py::test_a·b
89,91c124,130
< tests/test_a·b.py project error: [unnamed-path] the path holds "·", which an id cannot hold; rename the file
< 0 cases; 1 project error
< exit 4
---
> tests/test_a·b.py::test_x failed
>     assert 1 == 2
>       expected  2
>       reading   1
> 1 case: 1 failed
> rerun 1 failed: purba @.purba/failed.q
> exit 1
93,94c132,138
< purba: invocation error: cannot read .purba/failed.q: No such file or directory (os error 2)
< exit 3
---
> tests/test_a·b.py::test_x failed
>     assert 1 == 2
>       expected  2
>       reading   1
> 1 case: 1 failed
> rerun 1 failed: purba @.purba/failed.q
> exit 1
```

</details>

### Mutants of `is_word`

In a checkout of `ffb0d0bb`, the script replaces the line `|| unicode_ident::is_xid_continue(c)` with each mutant, and runs `cargo test -p purba-query -p purba-selection --test parse --test stage_one --no-fail-fast`.

| mutant | the tests that fail |
|---|---|
| `\|\| false`, the code of `main` | `an_id_holds_each_character_that_python_takes_in_a_name`, `a_test_file_whose_path_no_id_can_hold_comes_with_the_words_that_refuse_it`, `path_at_and_a_call_take_each_character_that_python_takes_in_a_name` |
| `\|\| !c.is_ascii()` | `a_test_file_whose_path_no_id_can_hold_comes_with_the_words_that_refuse_it` |
| `\|\| unicode_ident::is_xid_start(c)` | `an_id_holds_each_character_that_python_takes_in_a_name`, `a_test_file_whose_path_no_id_can_hold_comes_with_the_words_that_refuse_it`, `path_at_and_a_call_take_each_character_that_python_takes_in_a_name` |
| `\|\| !(c.is_whitespace() \|\| "!&\|()@*?".contains(c))` | `a_test_file_whose_path_no_id_can_hold_comes_with_the_words_that_refuse_it` |

Each mutant is killed. The second and the fourth take a character that Python does not take in a name, and only the stage-one test sees it: `test_a—b.py` or `test_a+b c+.py` stops being refused. No mutant reaches `no_operator_of_a_query_and_no_white_space_stands_in_a_word`, since none of the four takes an operator.

<details><summary>The script</summary>

```bash
#!/usr/bin/env bash
# mutants-1328.sh: in the worktree mut-1328 (at 66100b35), replace the body of is_word with
# each mutant, run the query and stage_one tests, and print which test fails.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
w=${here}/mut-1328
f=${w}/crates/query/src/lib.rs
cd "${w}" || exit 1
lib=$(mise exec -- python -c 'import sysconfig; print(sysconfig.get_config_var("LIBDIR"))')
orig='        || unicode_ident::is_xid_continue(c)'
declare -A mutants=(
  [A-no-xid]='        || false'
  [B-any-non-ascii]='        || !c.is_ascii()'
  [C-xid-start]='        || unicode_ident::is_xid_start(c)'
  [D-not-space-or-operator]='        || !(c.is_whitespace() || "!\&|()@*?".contains(c))'
)
for name in A-no-xid B-any-non-ascii C-xid-start D-not-space-or-operator; do
  git checkout -q -- "${f}"
  grep -qxF -- "${orig}" "${f}" || { echo "${name}: the original line is missing"; continue; }
  awk -v o="${orig}" -v m="${mutants[${name}]}" '$0 == o { print m; next } { print }' "${f}" >"${f}.new"
  mv "${f}.new" "${f}"
  out=$(LD_LIBRARY_PATH=${lib} mise exec -- cargo test -q -p purba-query -p purba-selection \
    --test parse --test stage_one --no-fail-fast 2>&1)
  failed=$(grep -E -- '--- FAILED|\.\.\. FAILED' <<<"${out}" | sed -E 's/^test //; s/ (\.\.\.|---) FAILED//' | sort -u | tr '\n' ' ')
  if grep -q '^error' <<<"${out}" && [[ -z "${failed}" ]]; then
    echo "${name}: does not build"
  else
    echo "${name}: ${failed:-SURVIVES}"
  fi
done
git checkout -q -- "${f}"
git status --short
```

</details>

```text
A-no-xid: an_id_holds_each_character_that_python_takes_in_a_name a_test_file_whose_path_no_id_can_hold_comes_with_the_words_that_refuse_it path_at_and_a_call_take_each_character_that_python_takes_in_a_name 
B-any-non-ascii: a_test_file_whose_path_no_id_can_hold_comes_with_the_words_that_refuse_it 
C-xid-start: an_id_holds_each_character_that_python_takes_in_a_name a_test_file_whose_path_no_id_can_hold_comes_with_the_words_that_refuse_it path_at_and_a_call_take_each_character_that_python_takes_in_a_name 
D-not-space-or-operator: a_test_file_whose_path_no_id_can_hold_comes_with_the_words_that_refuse_it 
```

Assisted-by: Claude:claude-opus-5-5

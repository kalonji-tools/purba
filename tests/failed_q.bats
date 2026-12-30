#   the decision:
# docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md
#
# A run with failures writes them to `.purba/failed.q`, and
# `purba @.purba/failed.q` runs only them. Each test builds its project in its
# own folder, and git tracks the project.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

# git hands a hook and `git rebase --exec` variables such as GIT_DIR, and a
# test that runs git under them writes into the repository around it. bash 3.2
# has no mapfile, so a loop unsets each name.
#
# `tests/test_a.py` holds `test_add`, which passes, and `test_sub`, which
# fails.
setup() {
  local names name
  names=$(git rev-parse --local-env-vars)
  while IFS= read -r name; do
    unset "${name}"
  done <<<"${names}"
  export HOME="${BATS_TEST_TMPDIR:?set by bats}/home"
  export XDG_CONFIG_HOME="${HOME}/.config"
  export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
  export GIT_CEILING_DIRECTORIES="${BATS_TEST_TMPDIR}"
  mkdir -p "${HOME}"
  root="${BATS_TEST_TMPDIR}/project"
  mkdir -p "${root}/tests"
  printf '%s\n' '[tool.purba]' >"${root}/pyproject.toml"
  printf '%s\n' \
    'def test_add():' '    assert 1 + 1 == 2' '' \
    'def test_sub():' '    assert 2 - 1 == 2' >"${root}/tests/test_a.py"
  git -C "${root}" init --quiet
  git -C "${root}" add --all
  cd "${root}" || return
}

@test "a failure is named below the count, and the rerun of .purba/failed.q runs only it" {
  run -1 --separate-stderr purba

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
tests/test_a.py::test_add passed
tests/test_a.py::test_sub failed
    assert 2 - 1 == 2
      expected  2
      reading   1
2 cases: 1 passed, 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -1 --separate-stderr purba @.purba/failed.q

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
tests/test_a.py::test_sub failed
    assert 2 - 1 == 2
      expected  2
      reading   1
1 case: 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a path that no id can hold is a project error, and the rerun runs the other failure" {
  printf '%s\n' 'def test_x():' '    assert 1 == 2' >'tests/test_a b.py'
  local refused='tests/test_a b.py project error: [unnamed-path] the path holds " ", '
  refused+='which an id cannot hold; rename the file'

  run -1 --separate-stderr purba

  diff -u - <(printf '%s\n' "${output}") <<LINES
${refused}
tests/test_a.py::test_add passed
tests/test_a.py::test_sub failed
    assert 2 - 1 == 2
      expected  2
      reading   1
2 cases: 1 passed, 1 failed; 1 project error
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -1 --separate-stderr purba @.purba/failed.q

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
tests/test_a.py::test_sub failed
    assert 2 - 1 == 2
      expected  2
      reading   1
1 case: 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a name that holds a character Python takes is an id, and the rerun runs the other failure" {
  printf '%s\n' 'def test_a·b():' '    assert 1 == 2' >tests/test_dot.py

  run -1 --separate-stderr purba

  diff -u - .purba/failed.q <<'LINES'
tests/test_a.py::test_sub | tests/test_dot.py::test_a·b
LINES
  [[ -z "${stderr}" ]] || false

  run -1 --separate-stderr purba @.purba/failed.q

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
tests/test_a.py::test_sub failed
    assert 2 - 1 == 2
      expected  2
      reading   1
tests/test_dot.py::test_a·b failed
    assert 1 == 2
      expected  2
      reading   1
2 cases: 2 failed
rerun 2 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a class named with a character Python takes blocks its test, and the rerun runs the rest" {
  printf '%s\n' 'class TestA·B:' '    def test_x(self):' '        assert 1 == 2' >tests/test_cls.py
  local refused='tests/test_cls.py::TestA·B::test_x project error: '
  refused+='purba cannot call a method of a class'

  run -1 --separate-stderr purba

  diff -u - .purba/failed.q <<'LINES'
tests/test_cls.py::TestA·B::test_x | tests/test_a.py::test_sub
LINES
  [[ -z "${stderr}" ]] || false

  run -1 --separate-stderr purba @.purba/failed.q

  diff -u - <(printf '%s\n' "${output}") <<LINES
${refused}
tests/test_a.py::test_sub failed
    assert 2 - 1 == 2
      expected  2
      reading   1
2 cases: 1 failed, 1 blocked; 1 project error
rerun 1 failed, 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a module that fails at import blocks its tests, and the rerun runs them again" {
  printf '%s\n' 'import no_such_module' '' 'def test_one():' '    pass' >tests/test_b.py
  local count='3 cases: 1 passed, 1 failed, 1 blocked; 1 project error'

  run -1 --separate-stderr purba

  local rerun='rerun 1 failed, 1 blocked: purba @.purba/failed.q --random-seed 81'
  [[ "${lines[${#lines[@]} - 3]}" == "${count}" ]] || false
  [[ "${lines[${#lines[@]} - 2]}" == "${rerun}" ]] || false

  run -1 --separate-stderr purba @.purba/failed.q

  [[ "${output}" != *test_add* ]] || false
  [[ "${output}" == *'tests/test_b.py::test_one blocked: tests/test_b.py did not load'* ]] || false
  [[ "${lines[${#lines[@]} - 3]}" == '2 cases: 1 failed, 1 blocked; 1 project error' ]] || false
  [[ "${lines[${#lines[@]} - 2]}" == "${rerun}" ]]
}

@test "from tests/, the line names the file from the root, and the rerun reads it there" {
  cd tests

  run -1 --separate-stderr purba

  local rerun='rerun 1 failed: purba @.purba/failed.q --random-seed 81'
  [[ "${lines[${#lines[@]} - 2]}" == "${rerun}" ]] || false

  run -1 --separate-stderr purba @.purba/failed.q

  [[ "${lines[0]}" == 'tests/test_a.py::test_sub failed' ]] || false
  [[ "${lines[${#lines[@]} - 3]}" == '1 case: 1 failed' ]]
}

@test "a run with no failure removes .purba/failed.q, and the rerun then cannot read it" {
  run -1 --separate-stderr purba
  [[ -e .purba/failed.q ]] || false
  printf '%s\n' 'def test_add():' '    assert 1 + 1 == 2' >tests/test_a.py

  run -0 --separate-stderr purba

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
tests/test_a.py::test_add passed
1 case: 1 passed
LINES
  [[ ! -e .purba/failed.q ]] || false

  run -3 --separate-stderr purba @.purba/failed.q

  local cause='No such file or directory (os error 2)'
  [[ -z "${output}" ]] || false
  [[ "${stderr}" == "purba: invocation error: cannot read .purba/failed.q: ${cause}" ]]
}

@test ".purba/ holds a .gitignore of *, so git ignores each of its files" {
  run -1 --separate-stderr purba

  run -0 cat .purba/.gitignore
  [[ "${output}" == '*' ]] || false
  run -0 git check-ignore .purba/failed.q
  run -0 git check-ignore .purba/.gitignore
}

@test "a failure that purba cannot write to .purba/ exits 3, in place of the count" {
  printf 'a file\n' >.purba

  run -3 --separate-stderr purba

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
tests/test_a.py::test_add passed
tests/test_a.py::test_sub failed
    assert 2 - 1 == 2
      expected  2
      reading   1
rerun: purba --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ "${stderr}" == 'purba: invocation error: cannot write .purba/failed.q: '* ]]
}

@test "a file of @ whose text holds @ is an invocation error" {
  mkdir .purba
  printf '%s\n' '@.purba/failed.q' >.purba/failed.q

  run -3 --separate-stderr purba @.purba/failed.q

  local words='.purba/failed.q: column 1: @ is no term inside a file of @'
  [[ -z "${output}" ]] || false
  [[ "${stderr}" == "purba: invocation error: ${words}" ]]
}

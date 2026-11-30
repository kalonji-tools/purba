#   the decision:
# docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md
#
# A test carries a tag through `purba.tag`, the project's file registers each
# tag with its meaning, and `tag(…)` picks each test that carries it. Each test
# builds its project in its own folder, and git tracks the project.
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
# The project's file registers `slow` and `network`. `tests/test_a.py` holds
# `test_slow`, which carries `slow`, and `test_plain`, which carries no tag.
# Each passes.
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
  tags 'slow = "takes over a second"' 'network = "reaches the network"'
  printf '%s\n' 'import purba' '' '' \
    '@purba.tag("slow")' 'def test_slow():' '    assert 1 + 1 == 2' '' '' \
    'def test_plain():' '    assert 1 - 1 == 0' >"${root}/tests/test_a.py"
  git -C "${root}" init --quiet
}

# Writes the project's file with `[tool.purba.tags]` and each line of `$@`
# under it.
tags() {
  printf '%s\n' '[tool.purba]' '' '[tool.purba.tags]' "$@" >"${root}/pyproject.toml"
}

# Tracks each file of the project, and enters it.
track() {
  git -C "${root}" add --all
  cd "${root}" || return
}

@test "tag(slow) runs only the test that carries the tag" {
  track

  run -0 --separate-stderr purba 'tag(slow)'

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
tests/test_a.py::test_slow passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a term of a tag that the table does not hold names the nearest, and exits 3" {
  track

  run -3 --separate-stderr purba 'tag(slwo)'

  local refused='purba: invocation error: [tool.purba.tags] holds no tag "slwo"; '
  refused+='did you mean "slow"?'
  [[ "${stderr}" == "${refused}" ]] || false
  [[ -z "${output}" ]]
}

@test "a test's tag that the table does not hold names the nearest, and the others run" {
  printf '%s\n' 'import purba' '' '' \
    '@purba.tag("ntework")' 'def test_net():' '    pass' >"${root}/tests/test_b.py"
  track

  run -4 --separate-stderr purba

  local refused='tests/test_b.py::test_net project error: [tool.purba.tags] holds no tag '
  refused+='"ntework"; did you mean "network"?'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${refused}
tests/test_a.py::test_slow passed
tests/test_a.py::test_plain passed
3 cases: 2 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a tag with no meaning is a project error of the project's file" {
  tags 'slow = ""'
  track

  run -4 --separate-stderr purba

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
pyproject.toml project error: the tag "slow" in [tool.purba.tags] has no meaning
0 cases; 1 project error
LINES
  [[ -z "${stderr}" ]]
}

@test "a table in the user's file changes nothing" {
  tags 'network = "reaches the network"'
  mkdir -p "${XDG_CONFIG_HOME}/purba"
  printf '%s\n' '[tags]' 'slow = "takes over a second"' >"${XDG_CONFIG_HOME}/purba/purba.toml"
  track

  run -3 --separate-stderr purba 'tag(slow)'

  local refused='purba: invocation error: [tool.purba.tags] holds no tag "slow"; '
  refused+='did you mean "network"?'
  [[ "${stderr}" == "${refused}" ]] || false
  [[ -z "${output}" ]]
}

@test "a tag in an alias names its error only when the query calls the alias" {
  printf '%s\n' '[tool.purba]' '' '[tool.purba.queries]' 'flaky = "tag(flaky)"' '' \
    '[tool.purba.tags]' 'slow = "takes over a second"' >"${root}/pyproject.toml"
  track

  run -0 --separate-stderr purba

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
tests/test_a.py::test_slow passed
tests/test_a.py::test_plain passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]] || false

  run -3 --separate-stderr purba flaky

  local refused='purba: invocation error: [tool.purba.tags] holds no tag "flaky"; '
  refused+='did you mean "slow"?'
  [[ "${stderr}" == "${refused}" ]] || false
  [[ -z "${output}" ]]
}

@test "a type checker reads the stub of purba.tag from the installed wheel" {
  local purba python
  purba=$(command -v purba)
  python="$(dirname "${purba}")/python"
  printf '%s\n' 'import purba' '' '' \
    '@purba.tag("slow")' 'def test_slow() -> None:' '    pass' '' '' \
    'test_slow()' >"${root}/good.py"
  printf '%s\n' 'import purba' '' 'purba.tag(1)' >"${root}/bad.py"
  cd "${root}" || return

  run -0 ty check --python "${python}" good.py
  run -1 ty check --python "${python}" bad.py

  [[ "${output}" == *'error[invalid-argument-type]'* ]]
}

@test "outside a run, purba.tag returns the test, and a word that is no str raises TypeError" {
  local same
  same=$'import purba\n\n\ndef test_slow():\n    pass\n\n\n'
  same+=$'assert purba.tag("unregistered")(test_slow) is test_slow, "it returns the test"'
  # A folder with no project's file, so no table holds the word.
  cd "${BATS_TEST_TMPDIR}" || return

  run -0 --separate-stderr python -c "${same}"
  run -1 --separate-stderr python -c 'import purba; purba.tag(1)'

  [[ "${stderr}" == *'TypeError'* ]]
}

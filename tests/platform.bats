#   the decision:
# docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md
#
# `[tool.purba.platform]` picks the files of a run by the system that runs the
# tests. Each test builds its project in its own folder, and git tracks the
# project.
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
# `tests/test_a.py` holds `test_add`, and `tests/other_system/test_o.py` holds
# `test_o`. Each passes. `this` is the key of the system that runs the test,
# and `other` the other key.
setup() {
  local names name system
  names=$(git rev-parse --local-env-vars)
  while IFS= read -r name; do
    unset "${name}"
  done <<<"${names}"
  export HOME="${BATS_TEST_TMPDIR:?set by bats}/home"
  export XDG_CONFIG_HOME="${HOME}/.config"
  export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
  export GIT_CEILING_DIRECTORIES="${BATS_TEST_TMPDIR}"
  mkdir -p "${HOME}"
  this=linux other=macos
  system=$(uname -s)
  if [[ "${system}" == Darwin ]]; then
    this=macos other=linux
  fi
  root="${BATS_TEST_TMPDIR}/project"
  mkdir -p "${root}/tests/other_system"
  printf '%s\n' 'def test_add():' '    assert 1 + 1 == 2' >"${root}/tests/test_a.py"
  printf '%s\n' 'def test_o():' '    assert 1 - 1 == 0' >"${root}/tests/other_system/test_o.py"
  git -C "${root}" init --quiet
}

# Writes the project's file with `[tool.purba.platform]` and each line of `$@`
# under it, tracks each file of the project, and enters it.
platform() {
  printf '%s\n' '[tool.purba]' '' '[tool.purba.platform]' "$@" >"${root}/pyproject.toml"
  git -C "${root}" add --all
  cd "${root}" || return
}

# Whether the run printed each line that the test expects, and then each line
# of `$@`, on stdout, and nothing on stderr.
printed() {
  want+=("$@")
  diff -u <(printf '%s\n' "${want[@]}") <(printf '%s\n' "${output}") || return 1
  [[ -z "${stderr}" ]]
}

# Expects the project error of the key `$1` under the table, in the words `$2`
# that follow it.
error() {
  want+=("pyproject.toml project error: $1 under [tool.purba.platform]$2")
}

takes="; a platform's query takes ids of files and path("

@test "the query of this system leaves out each file it does not name, and a line counts them" {
  platform "${this} = \"!path(tests/other_system/**)\""

  run -0 --separate-stderr purba

  diff -u - <(printf '%s\n' "${output}") <<LINES
[tool.purba.platform] leaves out 1 file on ${this}
tests/test_a.py::test_add passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "the line counts each file that the platform leaves out" {
  printf '%s\n' 'def test_p():' '    assert 2 - 2 == 0' >"${root}/tests/other_system/test_p.py"
  platform "${this} = \"!path(tests/other_system/**)\""

  run -0 --separate-stderr purba

  diff -u - <(printf '%s\n' "${output}") <<LINES
[tool.purba.platform] leaves out 2 files on ${this}
tests/test_a.py::test_add passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "the query of the other system leaves out no file here" {
  platform "${other} = \"!path(tests/other_system/**)\""

  run -0 --separate-stderr purba

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
tests/other_system/test_o.py::test_o passed
tests/test_a.py::test_add passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a platform with no key leaves out no file" {
  platform

  run -0 --separate-stderr purba

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
tests/other_system/test_o.py::test_o passed
tests/test_a.py::test_add passed
2 cases: 2 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a run whose files the platform all leaves out prints the line, then 0 cases" {
  platform "${this} = \"!path(tests/other_system/**)\""

  run -2 --separate-stderr purba tests/other_system

  diff -u - <(printf '%s\n' "${output}") <<LINES
[tool.purba.platform] leaves out 1 file on ${this}
0 cases
LINES
  [[ -z "${stderr}" ]]
}

@test "a name of a test that only a left-out file holds names nothing" {
  platform "${this} = \"!path(tests/other_system/**)\""

  run -3 --separate-stderr purba 'name(test_o)'

  local line='purba: invocation error: name(test_o) names no test; '
  line+='the nearest name is test_add; the query reaches 1 of 2 test files'
  [[ -z "${output}" ]] || false
  [[ "${stderr}" == "${line}" ]]
}

@test "an id of a test in a left-out file names nothing" {
  platform "${this} = \"!path(tests/other_system/**)\""

  run -3 --separate-stderr purba tests/other_system/test_o.py::test_o

  local line='purba: invocation error: tests/other_system/test_o.py::test_o names no test; '
  line+='the query reaches 0 of 2 test files'
  [[ -z "${output}" ]] || false
  [[ "${stderr}" == "${line}" ]]
}

@test "name(…) and tag(…) in the query of either system are project errors" {
  platform 'linux = "name(add)"' 'macos = "tag(x)"'

  run -4 --separate-stderr purba

  error linux " holds name(add)${takes}"
  error macos ' is no query: column 1: tag( is no term; a query takes name( and path('
  printed '0 cases; 2 project errors'
}

@test "a query of the other system that does not parse is a project error here" {
  platform "${other} = \"!path(tests/other_system/**\""

  run -4 --separate-stderr purba

  error "${other}" ' is no query: column 28: expected )'
  printed '0 cases; 1 project error'
}

@test "a key that names no system names the nearest" {
  platform 'linx = "!path(tests/other_system/**)"'

  run -4 --separate-stderr purba

  error linx ' is no system; the nearest is linux'
  printed '0 cases; 1 project error'
}

@test "a term of the other system's query that names nothing is a project error here" {
  platform "${other} = \"!path(tests/othr_system/**)\""

  run -4 --separate-stderr purba

  local near='; the nearest is tests/other_system/test_o.py'
  error "${other}" ": path(tests/othr_system/**) names no test file${near}"
  printed '0 cases; 1 project error'
}

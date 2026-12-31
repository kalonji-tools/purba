#   the decision:
# docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md
#
# A test carries a tag in a `# purba: tag[<word>]` comment, the project's file
# registers each tag with its meaning, and `tag(…)` picks each test that carries
# it. Each test builds its project in its own folder, and git tracks the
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
# The project's file registers `slow` and `network`. `tests/test_a.py` holds
# `test_slow`, which carries `slow`, `test_net`, which carries `network`, and
# `test_plain`, which carries no tag. Each passes.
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
  printf '%s\n' \
    '# purba: tag[slow]' 'def test_slow():' '    assert 1 + 1 == 2' '' '' \
    '# purba: tag[network]' 'def test_net():' '    assert 2 + 2 == 4' '' '' \
    'def test_plain():' '    assert 1 - 1 == 0' >"${root}/tests/test_a.py"
  git -C "${root}" init --quiet
}

# Writes the project's file with `[tool.purba.tags]` and each line of `$@`
# under it.
tags() {
  printf '%s\n' '[tool.purba]' '' '[tool.purba.tags]' "$@" >"${root}/pyproject.toml"
}

# Writes `tests/test_b.py`, whose one test passes and carries the comment `$1`.
second() {
  printf '%s\n' "$1" 'def test_b():' '    assert 2 - 2 == 0' >"${root}/tests/test_b.py"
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
  second '# purba: tag[ntework]'
  track

  run -4 --separate-stderr purba

  local refused='tests/test_b.py::test_b project error: [tool.purba.tags] holds no tag '
  refused+='"ntework"; did you mean "network"?'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${refused}
tests/test_a.py::test_slow passed
tests/test_a.py::test_net passed
tests/test_a.py::test_plain passed
4 cases: 3 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a tag above each def of a test defined twice counts once" {
  printf '%s\n' \
    '# purba: tag[slow]' 'def test_b():' '    assert 2 - 2 == 0' '' '' \
    '# purba: tag[slow]' 'def test_b():' '    assert 2 - 2 == 0' >"${root}/tests/test_b.py"
  track

  run -4 --separate-stderr purba

  local refused='tests/test_b.py::test_b project error: [name-bound-again] line 7 binds test_b '
  refused+='again, and purba cannot see what the name then holds'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${refused}
tests/test_a.py::test_slow passed
tests/test_a.py::test_net passed
tests/test_a.py::test_plain passed
4 cases: 3 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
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

@test "a prefix one edit from purba: refuses its test, and the others run" {
  second '# pruba: tag[slow]'
  track

  run -4 --separate-stderr purba

  local refused='tests/test_b.py::test_b project error: '
  refused+='line 1 starts # pruba:; did you mean # purba: tag[slow]?'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${refused}
tests/test_a.py::test_slow passed
tests/test_a.py::test_net passed
tests/test_a.py::test_plain passed
4 cases: 3 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a registered tag that no test carries fails a run of each file, and not a run of one" {
  tags 'slow = "takes over a second"' 'network = "reaches the network"' \
    'flaky = "fails at times"'
  second '# purba: suppress[computed-expected] the line of an unused suppression comes first'
  track

  run -4 --separate-stderr purba

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
tests/test_a.py::test_slow passed
tests/test_a.py::test_net passed
tests/test_a.py::test_plain passed
tests/test_b.py::test_b passed
tests/test_b.py project error: line 1 suppresses computed-expected, which test_b does not break
pyproject.toml project error: no test carries the tag "flaky" of [tool.purba.tags]
4 cases: 4 passed; 2 project errors
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -0 --separate-stderr purba tests/test_a.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
tests/test_a.py::test_slow passed
tests/test_a.py::test_net passed
tests/test_a.py::test_plain passed
3 cases: 3 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a tag in the user's file is a project error, which names pyproject.toml" {
  tags 'network = "reaches the network"'
  mkdir -p "${XDG_CONFIG_HOME}/purba"
  printf '%s\n' '[tags]' 'slow = "takes over a second"' >"${XDG_CONFIG_HOME}/purba/purba.toml"
  track

  run -4 --separate-stderr purba 'tag(slow)'

  local refused='tags can change an outcome, so this file may not set it'
  diff -u - <(printf '%s\n' "${output}") <<LINES
~/.config/purba/purba.toml project error: ${refused}: move it to [tool.purba] of pyproject.toml
0 cases; 1 project error
LINES
  [[ -z "${stderr}" ]]
}

@test "a tag in an alias names its error only when the query calls the alias" {
  printf '%s\n' '[tool.purba]' '' '[tool.purba.queries]' 'flaky = "tag(flaky)"' '' \
    '[tool.purba.tags]' 'slow = "takes over a second"' 'network = "reaches the network"' \
    >"${root}/pyproject.toml"
  track

  run -0 --separate-stderr purba

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
tests/test_a.py::test_slow passed
tests/test_a.py::test_net passed
tests/test_a.py::test_plain passed
3 cases: 3 passed
LINES
  [[ -z "${stderr}" ]] || false

  run -3 --separate-stderr purba flaky

  local refused='purba: invocation error: [tool.purba.tags] holds no tag "flaky"'
  [[ "${stderr}" == "${refused}" ]] || false
  [[ -z "${output}" ]]
}

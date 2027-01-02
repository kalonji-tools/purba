#   the decision, in docs/decisions: purba hides what a case wrote, unless the case counts
#   against the run. Its name is too long for a line.
#   the decision:  docs/decisions/purba-reads-configuration-from-six-levels.md
#
# The dial `passed-output` at each level but the system's, whose file no test can write. Each
# test builds a project with one test, which passes and prints.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

setup() {
  export HOME="${BATS_TEST_TMPDIR:?set by bats}/home"
  unset XDG_CONFIG_HOME
  mkdir -p "${HOME}/.config/purba" "${BATS_TEST_TMPDIR}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return
  project
  printf '%s\n' 'print("of the load")' '' '' 'def test_one() -> None:' \
    '    print("of the pass")' '    got = 1' '    assert got == 1' >test_a.py
  sets='set 1 to show what each hidden case wrote'
}

# Writes the project's file, with each line of `$@` under `[tool.purba]`.
project() {
  printf '%s\n' '[tool.purba]' "$@" >pyproject.toml
}

# Writes the user's file, with each line of `$@`.
user() {
  printf '%s\n' "$@" >"${HOME}/.config/purba/purba.toml"
}

# Whether `purba <argument>...` shows the text of the pass, and nothing of its load.
shows() {
  run -0 --separate-stderr purba "$@"
  diff -u - <(printf '%s\n' "${output}") <<'LINES' || return 1
test_a.py::test_one passed
    wrote:
      of the pass
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

# Whether `purba` hides that text.
hides() {
  run -0 --separate-stderr purba
  diff -u - <(printf '%s\n' "${output}") <<'LINES' || return 1
test_a.py::test_one passed
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "the flag, the variable, the project's file and the user's file each show a hidden text" {
  hides
  shows --passed-output
  shows --passed-output test_a.py
  shows test_a.py --passed-output
  PURBA_PASSED_OUTPUT=1 shows
  project 'passed-output = true'
  shows
  project
  user 'passed-output = true'
  shows
}

@test "a level counts only where each higher one says nothing" {
  user 'passed-output = true'
  project 'passed-output = false'
  hides
  PURBA_PASSED_OUTPUT=1 shows
  project 'passed-output = true'
  user 'passed-output = false'
  shows
  PURBA_PASSED_OUTPUT=0 hides
  PURBA_PASSED_OUTPUT='' shows
  PURBA_PASSED_OUTPUT=0 shows --passed-output
}

@test "the user's file is the one in XDG_CONFIG_HOME, where that is set" {
  user 'passed-output = true'
  mkdir -p "${BATS_TEST_TMPDIR}/xdg/purba"
  XDG_CONFIG_HOME="${BATS_TEST_TMPDIR}/xdg" hides
  printf 'passed-output = true\n' >"${BATS_TEST_TMPDIR}/xdg/purba/purba.toml"
  user
  XDG_CONFIG_HOME="${BATS_TEST_TMPDIR}/xdg" shows
}

@test "each wrong key and value of the two files is a project error, in one run" {
  project 'passed-output = "yes"'
  user 'passed-output = 1' 'test-files = ["*_test.py"]' 'random-seed = 4' 'passed-outputs = true' \
    'pythonpath = ["src"]' 'timeout = "5 s"' '[platform]' 'linux = "test_a.py"'

  run -4 --separate-stderr purba

  local users='.config/purba/purba.toml project error:'
  local outcome='can change an outcome, so this file may not set it:'
  local move='move it to [tool.purba] of pyproject.toml'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
pyproject.toml project error: passed-output under [tool.purba] must be true or false, not "yes": \
write passed-output = true
~/${users} passed-outputs is no setting of purba; the nearest is passed-output
~/${users} platform ${outcome} ${move}
~/${users} pythonpath ${outcome} ${move}
~/${users} random-seed ${outcome} remove it, and pass --random-seed 1 to repeat one run
~/${users} test-files ${outcome} ${move}
~/${users} timeout ${outcome} ${move}
~/${users} passed-output must be true or false, not 1: write passed-output = true
0 cases; 8 project errors
LINES
  [[ -z "${stderr}" ]]
}

@test "an error of a user's file outside the home folder names the whole path" {
  local xdg="${BATS_TEST_TMPDIR}/xdg"
  mkdir -p "${xdg}/purba"
  printf 'passed-outputs = true\n' >"${xdg}/purba/purba.toml"

  XDG_CONFIG_HOME="${xdg}" run -4 --separate-stderr purba

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${xdg}/purba/purba.toml project error: passed-outputs is no setting of purba; the nearest is \
passed-output
0 cases; 1 project error
LINES
  [[ -z "${stderr}" ]]
}

@test "the user's file counts under PURBA_IMPLICIT_ROOT too, where no project has a file" {
  rm pyproject.toml
  user 'passed-output = true'

  PURBA_IMPLICIT_ROOT=1 run -0 --separate-stderr purba

  # A notice of the root comes first.
  output=$(sed 1d <<<"${output}")
  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_a.py::test_one passed
    wrote:
      of the pass
1 case: 1 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a user's file that is no TOML is a project error" {
  user 'passed-output = '

  run -4 --separate-stderr purba

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
~/.config/purba/purba.toml project error: TOML parse error at line 1, column 17: string values \
must be quoted, expected literal string
0 cases; 1 project error
LINES
  [[ -z "${stderr}" ]]
}

@test "a wrong flag or variable is an invocation error, which says what to write" {
  run -3 --separate-stderr purba --passed-output=1

  local flag='--passed-output takes no value, not 1'
  flag+=': pass --passed-output to show what each hidden case wrote'
  [[ "${stderr}" == "purba: invocation error: ${flag}" ]] || false
  [[ -z "${output}" ]] || false

  run -3 --separate-stderr purba --passed-output=

  [[ "${stderr}" == "purba: invocation error: ${flag/, not 1/}" ]] || false
  [[ -z "${output}" ]] || false

  PURBA_PASSED_OUTPUT=yes run -3 --separate-stderr purba

  local error='purba: invocation error: PURBA_PASSED_OUTPUT must be 1 or 0, not yes'
  [[ "${stderr}" == "${error}: ${sets}" ]] || false
  [[ -z "${output}" ]] || false

  PURBA_PASSED_OUTPUTS=1 run -3 --separate-stderr purba

  error='purba: invocation error: PURBA_PASSED_OUTPUTS is no variable of purba'
  [[ "${stderr}" == "${error}; the nearest is PURBA_PASSED_OUTPUT" ]] || false
  [[ -z "${output}" ]]
}

@test "the command after an interrupt repeats the flag, and not a variable" {
  printf '%s\n' 'import os' 'import signal' '' '' 'def test_stops() -> None:' \
    '    os.kill(os.getpid(), signal.SIGTERM)' >test_b.py
  local interrupted='test_b.py::test_stops interrupted'$'\n''1 case: 1 interrupted'
  local seed='--random-seed 81'
  local repeats="${seed} repeats any random values of this run"

  run -143 --separate-stderr purba --passed-output test_b.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${interrupted}
rerun: purba test_b.py --passed-output ${seed}
${repeats}
LINES

  PURBA_PASSED_OUTPUT=1 run -143 --separate-stderr purba test_b.py

  diff -u - <(printf '%s\n' "${output}") <<LINES
${interrupted}
rerun: purba test_b.py ${seed}
${repeats}
LINES
}

@test "the flag typed twice gives the usage, which names it" {
  run -3 --separate-stderr purba --passed-output --passed-output

  local usage='usage: purba [--random-seed <number>] [--timeout <number>s] '
  usage+='[--cases-at-once <number>] [--passed-output] [<query>]'
  [[ "${stderr}" == "purba: invocation error: ${usage}" ]] || false
  [[ -z "${output}" ]]
}

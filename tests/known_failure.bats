#   the decision:
# docs/decisions/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds.md
#
# A test carries a known failure in a `# purba: known_failure[<reason>]`
# comment. Each test builds its module in its own folder, and runs it from
# that folder, the root.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

setup() {
  cd "${BATS_TEST_TMPDIR:?set by bats}" || return
  printf '[tool.purba]\n' >pyproject.toml
}

# Writes `test_k.py`, whose `test_ambiguous` carries the known failure `$1` and
# runs the line `$2`, and whose `test_plain` passes.
module() {
  printf '%s\n' "$1" 'def test_ambiguous():' "    $2" '' '' \
    'def test_plain():' '    assert 1 + 1 == 2' >test_k.py
}

# As `module`, with `@purba.skip_if($1, …)` under the known failure, and the line `$2`.
beside_skip_if() {
  local head=$'import purba\n\n\n# purba: known_failure[parser #487]\n'
  module "${head}@purba.skip_if($1, \"the parser is off\")" "$2"
}

@test "a known failure whose expectation fails prints its reason, and the run exits 0" {
  module '# purba: known_failure[parser #487]' 'assert 1 + 1 == 3'

  run -0 --separate-stderr purba test_k.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_k.py::test_ambiguous known failure: parser #487
test_k.py::test_plain passed
2 cases: 1 passed, 1 known failure
LINES
  [[ -z "${stderr}" ]]
}

@test "a known failure whose expectation holds fails, and the run exits 1" {
  module '# purba: known_failure[parser #487]' 'assert 1 + 1 == 2'

  run -1 --separate-stderr purba test_k.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_k.py::test_ambiguous failed: a known failure passed, so remove its mark
test_k.py::test_plain passed
2 cases: 1 passed, 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a known failure whose test raises stays raised, and the run exits 4" {
  module '# purba: known_failure[parser #487]' 'raise KeyError("k")'

  run -4 --separate-stderr purba test_k.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_k.py::test_ambiguous raised: KeyError: 'k'
test_k.py::test_plain passed
2 cases: 1 passed, 1 raised
rerun 1 raised: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a known failure with no reason is a project error, and the other tests run" {
  module '# purba: known_failure[]' 'assert 1 + 1 == 3'

  run -4 --separate-stderr purba test_k.py

  local refused='test_k.py::test_ambiguous project error: line 1 marks a known failure '
  refused+='with no reason, and a known failure gives one'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
${refused}
test_k.py::test_plain passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a run whose every case is a known failure exits 0" {
  printf '%s\n' '# purba: known_failure[parser #487]' 'def test_ambiguous():' \
    '    assert 1 + 1 == 3' >test_k.py

  run -0 --separate-stderr purba test_k.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_k.py::test_ambiguous known failure: parser #487
1 case: 1 known failure
LINES
  [[ -z "${stderr}" ]]
}

@test "a known failure beside a skip_if that holds stays skipped under the mark" {
  beside_skip_if '1 + 1 == 2' 'assert 1 + 1 == 2'

  run -0 --separate-stderr purba test_k.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_k.py::test_ambiguous skipped: the parser is off
test_k.py::test_plain passed
2 cases: 1 passed, 1 skipped
LINES
  [[ -z "${stderr}" ]]
}

@test "a known failure beside a skip_if that does not hold reads its case that fails" {
  beside_skip_if '1 + 1 == 3' 'assert 1 + 1 == 3'

  run -0 --separate-stderr purba test_k.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_k.py::test_ambiguous known failure: parser #487
test_k.py::test_plain passed
2 cases: 1 passed, 1 known failure
LINES
  [[ -z "${stderr}" ]]
}

@test "a known failure beside a skip_if that does not hold fails its case that passes" {
  beside_skip_if '1 + 1 == 3' 'assert 1 + 1 == 2'

  run -1 --separate-stderr purba test_k.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_k.py::test_ambiguous failed: a known failure passed, so remove its mark
test_k.py::test_plain passed
2 cases: 1 passed, 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a suppressed verdict prints under the line of a known failure" {
  printf '%s\n' 'import json' '' '' \
    '# purba: suppress[computed-expected] the payload is its own expected value' \
    '# purba: known_failure[the encoder drops a key]' 'def test_round_trip():' \
    '    obj = {"a": 1}' '    assert json.loads(json.dumps(obj)) == {**obj, "b": 2}' >test_k.py

  run -0 --separate-stderr purba test_k.py

  local computed='⚠ suppressed [computed-expected] line 8 computes {**obj, "b": 2}, '
  computed+='and an expected value is a literal'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_k.py::test_round_trip known failure: the encoder drops a key
    ${computed}
      reason: the payload is its own expected value
1 case: 1 known failure; 1 suppressed
LINES
  [[ -z "${stderr}" ]]
}

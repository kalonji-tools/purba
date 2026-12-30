#   the decision:
# docs/decisions/an-expectation-that-reads-only-inputs-that-no-act-can-change-is-a-project-error.md
#
# The figure of the record, in tests/immutable_input: an expectation that reads only
# inputs that each case gives a str. The case matches the exit code, stdout and stderr.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

@test "an expectation that reads only inputs that no act can change is a project error" {
  cd "${BATS_TEST_DIRNAME}/immutable_input"

  run -4 --separate-stderr env PYTHONPATH=. purba test_account.py

  local refused='[immutable-input] line 8 reads name, a str that no act can change; read what'
  refused+=' the act made'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_account.py::test_account::ann project error: ${refused}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

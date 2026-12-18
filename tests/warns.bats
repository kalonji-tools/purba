#   the decision:
# docs/decisions/a-test-expects-a-raise-by-raises-and-a-warning-by-warns.md
#
# `with warns(SomeWarning, match=r"…") as caught:`, in the module of tests/warns,
# and the stubs of `raises` and `warns`. Each case matches the exit code and the
# whole stdout.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

@test "a warns shows every category, fails with its line, and may hold a raises" {
  cd "${BATS_TEST_DIRNAME}/warns"

  run -1 --separate-stderr env -u PYTHONWARNINGS purba test_warns.py

  diff -u - <(printf '%s\n' "${output}") <<LINES
test_warns.py::test_reverse project error: [warns-in-raises] the raises at line 49 \
holds the warns at line 50; put the warns outside, around the raises
test_warns.py::test_reverse_in_a_loop project error: [warns-in-raises] the raises at line 55 \
holds the warns at line 57; put the warns outside, around the raises
test_warns.py::test_deprecation passed
test_warns.py::test_alone passed
test_warns.py::test_none failed
    the warns at line 33 expects DeprecationWarning matching '^old\$', \
and the statement did not warn it
test_warns.py::test_other_message project error: [unexpected-warning] line 38 gave \
UserWarning: loud (test_warns.py:12), and a test expects a warning by warns
test_warns.py::test_warns_then_raises passed
7 cases: 3 passed, 1 failed, 3 blocked; 3 project errors
rerun 1 failed, 3 blocked: purba @.purba/failed.q
LINES
  # The warning that the warns at line 38 does not match goes to the check, not to stderr.
  [[ -z "${stderr}" ]]
}

@test "a warning that a warns sends on is a project error of its case, under any filters" {
  cd "${BATS_TEST_DIRNAME}/warns"

  local loud='[unexpected-warning] line 17 gave UserWarning: loud (test_sent_on.py:7), and a'
  loud+=' test expects a warning by warns'
  local figure
  figure=$(
    cat <<LINES
test_sent_on.py::test_sent_on project error: ${loud}
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  )

  run -4 --separate-stderr env -u PYTHONWARNINGS purba test_sent_on.py

  diff -u - <(printf '%s\n' "${output}") <<<"${figure}" || false
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr env PYTHONWARNINGS=ignore::UserWarning:test_sent_on \
    purba test_sent_on.py

  # A filter that names the module hides nothing from the check.
  diff -u - <(printf '%s\n' "${output}") <<<"${figure}" || false
  [[ -z "${stderr}" ]]
}

@test "a type checker reads the stubs of raises and warns from the installed wheel" {
  local purelib
  # ty 0.0.113 finds no site-packages in a free-threaded Python that is no
  # venv. ty reads an empty venv instead, and finds purba on the search path.
  purelib=$(python -c 'import sysconfig; print(sysconfig.get_path("purelib"))')
  cd "${BATS_TEST_TMPDIR:?set by bats}" || return
  python -m venv empty
  printf '%s\n' 'import warnings' '' 'from purba import raises, warns' '' '' \
    'def test_pieces() -> None:' \
    '    with raises(ValueError, match="x") as caught:' '        int("x")' \
    '    error: ValueError = caught.value' \
    '    with warns(UserWarning, match="loud") as seen:' '        warnings.warn("loud")' \
    '    warning: UserWarning = seen.value' >good.py
  printf '%s\n' 'from purba import raises, warns' '' 'raises(KeyError, "k")' \
    'warns(1, match="x")' 'with raises(KeyError, match="k") as caught:' '    pass' \
    'text: str = caught.value' >bad.py

  run -0 ty check --python empty --extra-search-path "${purelib}" good.py
  run -1 ty check --python empty --extra-search-path "${purelib}" bad.py

  [[ "${output}" == *'error[too-many-positional-arguments]'* ]] || false
  [[ "${output}" == *'error[invalid-argument-type]'* ]] || false
  [[ "${output}" == *'error[invalid-assignment]'* ]]
}

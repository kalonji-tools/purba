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
test_warns.py::test_other_message failed
    the warns at line 38 expects UserWarning matching '^quiet\$', and it warned 'loud'
test_warns.py::test_warns_then_raises passed
7 cases: 3 passed, 2 failed, 2 blocked; 2 project errors
rerun 2 failed, 2 blocked: purba @.purba/failed.q
LINES
  # A UserWarning inside a warns that does not match goes on, and the default filters print it.
  [[ "${stderr}" == *'test_warns.py:12: UserWarning: loud'* ]]
}

@test "a warning that a warns sends on keeps its module and its registry" {
  cd "${BATS_TEST_DIRNAME}/warns"

  run -0 --separate-stderr env -u PYTHONWARNINGS purba test_sent_on.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES'
test_sent_on.py::test_sent_on passed
1 case: 1 passed
LINES
  # The default filters print a warning that one line gives twice once.
  local loud='test_sent_on.py:7: UserWarning: loud'
  [[ "${stderr}" == *"${loud}"* ]] || false
  [[ "${stderr#*"${loud}"}" != *"${loud}"* ]] || false

  run -0 --separate-stderr env PYTHONWARNINGS=ignore::UserWarning:test_sent_on \
    purba test_sent_on.py

  # A filter that names the module hides the warning.
  [[ "${stderr}" != *'UserWarning'* ]]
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

#   the decision:
# docs/decisions/a-test-compares-a-computed-float-by-an-approx.md
#
# `approx(number, abs=…)` and `approx(number, rel=…)`, in the modules of
# tests/approx, and the stub of `approx`. Each case matches the exit code and the
# whole stdout.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

@test "a float that is too far shows its place and its gap" {
  cd "${BATS_TEST_DIRNAME}/approx"

  run -1 --separate-stderr purba test_report.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_report.py::test_report failed
    assert rows == [("work", approx(0.3, abs=1e-9)), ("idle", approx(0.7, rel=1e-6))]
      expected  [('work', 0.3 ± 1.0e-09), ('idle', 0.7 ± 7.0e-07)]
      reading   [('work', 0.4), ('idle', 0.7)]
      why       [0][1]: 0.1 apart
1 case: 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "each misuse of an approx is refused with its own line" {
  cd "${BATS_TEST_DIRNAME}/approx"

  run -4 --separate-stderr purba test_misuse.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_misuse.py::test_no_tolerance project error: [piece-arguments] the approx at line 8 takes no \
tolerance, and an approx takes one, abs= or rel=
test_misuse.py::test_two_tolerances project error: [piece-arguments] the approx at line 13 takes \
two tolerances, and an approx takes one, abs= or rel=
test_misuse.py::test_share_of_zero project error: [piece-arguments] the approx at line 18 takes \
rel= for a 0, and only 0 is within a share of 0: give it abs=
test_misuse.py::test_list project error: [piece-arguments] the approx at line 23 takes a list, \
and an approx takes one number
test_misuse.py::test_text_as_tolerance project error: [piece-arguments] the approx at line 28 \
takes a str as abs=, and a tolerance is an int or a float
test_misuse.py::test_below_zero project error: [piece-arguments] the approx at line 33 takes \
abs=-1.0, and a tolerance is 0 or more
test_misuse.py::test_not_equal project error: [piece-arguments] line 38 compares to an approx by \
!=, and only == takes an approx
test_misuse.py::test_set project error: [piece-arguments] the approx at line 43 sits in a set, \
and a set finds an item by its exact value
test_misuse.py::test_key project error: [piece-arguments] the approx at line 48 is a key of a \
dict, and a dict finds a key by its exact value
test_misuse.py::test_given::bare project error: [piece-arguments] the approx at line 56 takes no \
tolerance, and an approx takes one, abs= or rel=
10 cases: 10 blocked; 10 project errors
rerun 10 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "a misused approx in a case blocks each other test of its module" {
  cd "${BATS_TEST_DIRNAME}/approx"

  run -4 --separate-stderr purba test_blocks.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_blocks.py::test_given::bare project error: [piece-arguments] the approx at line 9 takes no \
tolerance, and an approx takes one, abs= or rel=
test_blocks.py project error: TypeError: an approx takes one tolerance, abs= or rel=
    at test_blocks.py:9
test_blocks.py::test_healthy blocked: test_blocks.py did not load
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a rounding by hand is refused, and its line writes the approx" {
  cd "${BATS_TEST_DIRNAME}/approx"

  run -4 --separate-stderr purba test_by_hand.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_by_hand.py::test_round project error: [tolerance-by-hand] line 3 rounds its reading: write \
got == approx(0.3, abs=5e-10)
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
LINES
  [[ -z "${stderr}" ]]
}

@test "an approx holds at any depth, and beside each reading that subtracts its number" {
  cd "${BATS_TEST_DIRNAME}/approx"

  run -0 --separate-stderr purba test_holds.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_holds.py::test_share passed
test_holds.py::test_left passed
test_holds.py::test_through_purba passed
test_holds.py::test_deep passed
test_holds.py::test_each_item passed
test_holds.py::test_int passed
test_holds.py::test_fraction passed
test_holds.py::test_complex passed
test_holds.py::test_decimal_beside_an_int passed
test_holds.py::test_infinity passed
test_holds.py::test_drift passed
test_holds.py::test_two_readings passed
test_holds.py::test_sum::tenths passed
test_holds.py::test_sum::ones passed
14 cases: 14 passed
LINES
  [[ -z "${stderr}" ]]
}

@test "a reading that an approx does not hold beside says why" {
  cd "${BATS_TEST_DIRNAME}/approx"

  run -1 --separate-stderr purba test_far.py

  # An int beside an approx stays exact, and it gets no why.
  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_far.py::test_left failed
    assert approx(0.3, abs=1e-9) == got
      expected  0.3 ± 1.0e-09
      reading   0.4
      why       0.1 apart
test_far.py::test_int_beside_a_float failed
    assert got == [1000000, approx(0.3, rel=1e-6)]
      expected  [1000000, 0.3 ± 3.0e-07]
      reading   [1000001, 0.30000000000000004]
test_far.py::test_small_gap failed
    assert got == approx(0.3, abs=1e-9)
      expected  0.3 ± 1.0e-09
      reading   0.3000001
      why       1e-07 apart
test_far.py::test_first_far failed
    assert got == [approx(1, abs=1), approx(1, abs=1), approx(1, abs=1)]
      expected  [1 ± 1.0e+00, 1 ± 1.0e+00, 1 ± 1.0e+00]
      reading   [1, 5, 9]
      why       [1]: 4 apart
test_far.py::test_name_and_float failed
    assert got == {"a": ("y", approx(0.3, abs=1e-9))}
      expected  {'a': ('y', 0.3 ± 1.0e-09)}
      reading   {'a': ('x', 0.4)}
      why       ['a'][1]: 0.1 apart
test_far.py::test_decimal failed
    assert got == approx(0.3, abs=1e-9)
      expected  0.3 ± 1.0e-09
      reading   Decimal('0.3')
      why       a Decimal and a float do not subtract
test_far.py::test_bool failed
    assert got == approx(1.0, abs=1e-9)
      expected  1.0 ± 1.0e-09
      reading   True
      why       a bool is not a float
test_far.py::test_nan failed
    assert got == approx(0.3, abs=1e-9)
      expected  0.3 ± 1.0e-09
      reading   nan
      why       nan apart
test_far.py::test_beside_infinity failed
    assert got == approx(1e400, rel=1e-9)
      expected  inf ± inf
      reading   1.0
      why       inf apart
test_far.py::test_each_item failed
    assert all(item == approx(0.3, abs=1e-9) for item in got)
      the first item that breaks  item == approx(0.3, abs=1e-9)
      [1]  0.4
test_far.py::test_sum::tenths failed
    assert got == expect
      expected  0.3 ± 1.0e-09
      reading   0.4
      why       0.1 apart
11 cases: 11 failed
rerun 11 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "an expectation that reads only inputs is refused beside an approx too" {
  cd "${BATS_TEST_DIRNAME}/approx"

  run -4 --separate-stderr purba test_inputs.py

  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_inputs.py::test_plain::given project error: [immutable-input] line 5 reads value, a float \
that no act can change; read what the act made
test_inputs.py::test_act::act passed
2 cases: 1 passed, 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a function of the tester that is called approx is no approx of purba" {
  cd "${BATS_TEST_DIRNAME}/approx"

  run -1 --separate-stderr purba test_own_approx.py

  diff -u - <(printf '%s\n' "${output}") <<'LINES' || false
test_own_approx.py::test_own passed
test_own_approx.py::test_flipped failed
    assert 0.3 == approx(0.4)
      expected  0.3
      reading   0.4
2 cases: 1 passed, 1 failed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a type checker reads the stub of approx from the installed wheel" {
  local purelib
  # ty 0.0.113 finds no site-packages in a free-threaded Python that is no
  # venv. ty reads an empty venv instead, and finds purba on the search path.
  purelib=$(python -c 'import sysconfig; print(sysconfig.get_path("purelib"))')
  cd "${BATS_TEST_TMPDIR:?set by bats}" || return
  python -m venv empty
  printf '%s\n' 'from purba import approx' '' \
    'rows: list[tuple[str, float]] = [("work", approx(0.3, abs=1e-9))]' \
    'count: int = approx(3, abs=1)' 'z: complex = approx(0.3 + 1j, rel=1e-9)' >good.py
  printf '%s\n' 'from purba import approx' '' 'approx(0.3)' \
    'approx(0.3, abs=1e-9, rel=1e-9)' 'approx([0.3], abs=1e-9)' \
    'approx("a", abs=1e-9)' 'approx(0.3, abs="x")' 'approx([0.3], rel=1e-9)' \
    'text: str = approx(3, abs=1)' >bad.py

  run -0 ty check --python empty --extra-search-path "${purelib}" good.py
  run -1 ty check --output-format concise --python empty \
    --extra-search-path "${purelib}" bad.py

  # Each fault on its own line of bad.py, so that no fault stands in for another.
  local faults
  faults=$(sed -nE 's/^bad\.py:([0-9]+):.*error\[([a-z-]+)\].*/\1 \2/p' <<<"${output}")
  diff -u - <(printf '%s\n' "${faults}") <<'LINES'
3 no-matching-overload
4 no-matching-overload
5 invalid-argument-type
6 invalid-argument-type
7 invalid-argument-type
8 invalid-argument-type
9 invalid-assignment
LINES
}

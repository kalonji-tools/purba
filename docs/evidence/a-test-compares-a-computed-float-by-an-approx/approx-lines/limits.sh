#!/usr/bin/env bash
# Print each test and what purba says of it: the limits of `approx` on each float.
# Usage: limits.sh <path of a purba on a wheel of 49f98f5e>
set -euo pipefail
purba=$1
dir=$(mktemp -d)
cd "${dir}"
printf '[tool.purba]\n' >pyproject.toml
head='from decimal import Decimal\n\nfrom purba import approx, case\n\n\n'
alone() { printf "${head}def test_it():\n    got = %s\n    assert %s\n" "$2" "$3" >"test_$1.py"; }
given() { printf "${head}def test_it(value, want):\n    got = value + 0.0\n    assert %s\n\n\none = case(test_it, value=0.3, want=%s)\n" "$3" "$2" >"test_$1.py"; }
near='approx(0.3, abs=1e-9)'
alone a1_decimal_int "Decimal('3.0')" 'got == approx(3, abs=1e-9)'
alone a2_decimal_float "Decimal('3.0')" 'got == approx(3.0, abs=1e-9)'
alone a3_all '[0.3, 0.4]' "all(item == ${near} for item in got)"
alone a4_any '[0.4]' "any(item == ${near} for item in got)"
alone b1_huge_int_abs '10**400' 'got == approx(10**400, abs=1)'
alone b2_huge_int_rel '10**400' 'got == approx(10**400, rel=1e-9)'
alone b3_huge_int_float '10**400' 'got == approx(1.0, abs=1)'
alone c1_round_minus '1234.5' 'round(got, -2) == 1200'
alone c2_round_word '0.1 + 0.2' 'round(got, ndigits=1) == 0.3'
alone c3_round_zero '1.2' 'round(got, 0) == 1.0'
given c4_gap_input 0.3 'abs(got - want) < 1e-9'
given c5_round_input 0.3 'round(got, 9) == want'
given d1_set "${near}" '{got} == {want}'
given d2_key "${near}" '{got: 1} == {want: 1}'
given d3_not_equal "${near}" 'got != want'
given d4_less "${near}" 'got < want'
given d5_in "${near}" 'got in [want]'
given d6_not_equal_list "${near}" '[got + 0.1] != [want]'
given e1_inputs_approx "${near}" 'value == want'
given e2_inputs_float 0.3 'value == want'
for file in test_*.py; do
  printf '%s: %s\n' "${file}" "$(grep -E '^    (got =|assert)|^one =' "${file}" | sed 's/^ *//' | paste -sd ';')"
done
printf '\n$ purba\n'
NO_COLOR=1 "${purba}" || printf 'exit %s\n' "$?"

#!/usr/bin/env bash
# Check the fault of a suppression above no test against the cases of main's
# `a_fault_of_a_suppression_that_sits_above_no_test_is_the_modules` (crates/selection/tests/select.rs
# at 78a647e0), and the sites a rater may try that main reads as a test's. The fault's code is the
# same in each form, so one form runs. $1 = a python with loguru 0.8.0.
set -uo pipefail
PY="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1543/
W="$(mktemp -d)"
trap 'rm -rf "${W}"' EXIT
cp "${H}/forms/line-n/run.py" "${H}/forms/line-n/cases.py" "${W}/"
mkdir "${W}/tests"

one() { # $1 = the label, $2 = the text of the test file: the lines of a refusal or a suppression
  echo "--- $1"
  rm -f "${W}"/tests/*.py
  printf '%b' "$2" >"${W}/tests/test_m.py"
  (cd "${W}" && TMPDIR="${W}" "${PY}" run.py tests 2>&1 | grep -E 'refused|suppress|══' | sed -E 's/ · seed [0-9]+.*//'
  echo "(exit ${PIPESTATUS[0]})")
}
S='# purba: suppress[file-left-in-tree] a reason'

one "above a helper (main: line 5 suppresses above check_digest, which is no test)" \
  "\"\"\"A suppression above a helper.\"\"\"\nimport hashlib\n\n\n${S}\ndef check_digest(data):\n    return hashlib.sha256(data).hexdigest()\n\n\ndef test_digest():\n    assert check_digest(b\"abc\") == check_digest(b\"abc\")\n"
one "a blank line between (main: line 1 suppresses above no test)" \
  "${S}\n\ndef test_digest():\n    assert 1 == 1\n"
one "in the body (main: line 2 suppresses above no test)" \
  "def test_digest():\n    ${S}\n    assert 1 == 1\n"
one "at the end of a line (main: line 1 suppresses above no test)" \
  "x = 1  ${S}\ndef test_digest():\n    assert x == 1\n"
one "in a string: no comment, so no fault" \
  "def test_digest():\n    got = \"${S}\"\n    assert got == \"x\"\n"
one "stacked with another comment above the first decorator: the test's, so no fault of the file" \
  "from cases import before\n\n\ndef reset():\n    pass\n\n\n${S}\n# another comment\n@before(reset)\ndef test_digest():\n    got = len(\"ab\")\n    assert got == 2\n"

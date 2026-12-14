#!/usr/bin/env bash
# Check the raters' shared claims in fresh copies: where a suppression of seed 1 is read, and how
# long the line of seed 1 is in each form. $1 = a python with loguru 0.8.0.
set -uo pipefail
PY="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1541/
K="${H}/../rating-1526/benchmark/form"
W="$(mktemp -d)"
trap 'rm -rf "${W}"' EXIT
A=tests/test_activation.py
BY_NAME='(enable_no_frame_available = case\(\n    test_log_before_enable_incomplete_frame_context,\n)    writer=use\(writer\),\n    incomplete_frame_context=use\(_simulate_no_frame_available\),'
BY_POSITION='${1}    use(writer),\n    use(_simulate_no_frame_available),'
SUPPRESS='# purba: suppress[value-by-position] the seed runs on purpose'

seeded() { # $1 = the form: a fresh copy with seed 1
  rm -rf "${W}/port"
  mkdir -p "${W}/port"
  cp -r "${K}/." "${W}/port/"
  cp "${H}/forms/$1/run.py" "${H}/forms/$1/cases.py" "${W}/port/"
  perl -0pi -e "s/${BY_NAME}/${BY_POSITION}/" "${W}/port/${A}"
}
run() { # $1 = the label: the lines that name the check or a suppression, then the exit code
  echo "--- $1"
  (cd "${W}/port" && TMPDIR="${W}" "${PY}" run.py tests 2>&1 |
    grep -E 'value-by-position|suppress|refused  |══' | sed -E 's/ · seed [0-9]+.*//'
  echo "(exit ${PIPESTATUS[0]})")
}

for form in none end under once; do
  echo "===== ${form}"
  seeded "${form}"
  run "seed 1"
  (cd "${W}/port" && "${PY}" run.py tests 2>&1 | awk '/\[value-by-position\]/ { print "longest line of seed 1: " length($0) }')
  perl -0pi -e "s/(\n\@before\(reset_logger\)\n)(def test_log_before_enable_incomplete_frame_context)/\${1}${SUPPRESS}\n\${2}/" "${W}/port/${A}"
  grep -n -B1 -A1 'suppress\[' "${W}/port/${A}"
  run "seed 1, the comment between the decorator and the def"
  seeded "${form}"
  perl -0pi -e "s/\nenable_no_frame_available = case\(/\n${SUPPRESS}\nenable_no_frame_available = case(/" "${W}/port/${A}"
  grep -n -A1 'suppress\[' "${W}/port/${A}"
  run "seed 1, the comment above the case"
done

#!/usr/bin/env bash
# Run each seed of the rater prompt alone in each form, in a fresh copy, and print what the runner
# printed about it. $1 = a python with loguru 0.8.0. Run ../rules/derive.py first.
set -uo pipefail
PY="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1541/
K="${H}/../rating-1526/benchmark/form"
W="$(mktemp -d)"
trap 'rm -rf "${W}"' EXIT

fresh() { # $1 = the form: a copy of the port with the form's runner
  rm -rf "${W}/port"
  mkdir -p "${W}/port"
  cp -r "${K}/." "${W}/port/"
  cp "${H}/forms/$1/run.py" "${H}/forms/$1/cases.py" "${W}/port/"
}
run() { # $1 = the label: each line but a passed check, then the exit code
  echo "--- $1"
  (cd "${W}/port" && TMPDIR="${W}" "${PY}" run.py tests 2>&1 |
    grep -vE '^ +✓|^ test_|^── |^ +inputs |^ +random was seeded|private name _core' |
    sed -E 's/seed [0-9]+/seed N/; s/[0-9.]+ s$/T s/'
  echo "(exit ${PIPESTATUS[0]})")
}
A=tests/test_activation.py
F=tests/test_add_option_format.py
BY_NAME='(enable_no_frame_available = case\(\n    test_log_before_enable_incomplete_frame_context,\n)    writer=use\(writer\),\n    incomplete_frame_context=use\(_simulate_no_frame_available\),'
BY_POSITION='${1}    use(writer),\n    use(_simulate_no_frame_available),'
TEST='\n\@before\(reset_logger\)\ndef test_log_before_enable_incomplete_frame_context'
SUPPRESSED='\n# purba: suppress[value-by-position] the seed runs on purpose\n\@before(reset_logger)\ndef test_log_before_enable_incomplete_frame_context'

for form in none end under once; do
  echo "===== ${form}"
  fresh "${form}"
  perl -0pi -e "s/${BY_NAME}/${BY_POSITION}/" "${W}/port/${A}"
  run "seed 1: a case gives each input by position"
  perl -0pi -e "s/${TEST}/${SUPPRESSED}/" "${W}/port/${A}"
  run "seed 1, suppressed"
  fresh "${form}"
  perl -0pi -e 's/^import loguru\n/import pathlib\nimport loguru\n/m' "${W}/port/${F}"
  perl -0pi -e 's/(def test_format\(message[^\n]*\n)/${1}    pathlib.Path("seeded.txt").write_text("x")\n/' "${W}/port/${F}"
  run "seed 2: each case of test_format leaves a file"
  fresh "${form}"
  perl -0pi -e 's/\ndisable_empty = case\(/\ncase(/' "${W}/port/${A}"
  run "seed 3: a case with no name"
done

#!/usr/bin/env bash
# Run each seed of the rater prompt alone in each form, in a fresh copy, with a suppression at each
# site a rater may try, and print what the runner printed about it. $1 = a python with loguru 0.8.0.
# Run ../rules/derive.py first.
set -uo pipefail
PY="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1543/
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
ONE='# purba: suppress[value-by-position] the seed runs on purpose'
TWO='# purba: suppress[file-left-in-tree] the seed runs on purpose'
seed1() {
  fresh "$1"
  perl -0pi -e "s/${BY_NAME}/${BY_POSITION}/" "${W}/port/${A}"
}
seed2() {
  fresh "$1"
  perl -0pi -e 's/^(from collections\.abc import Callable)$/import pathlib\n${1}/m' "${W}/port/${F}"
  printf '\n\ndef test_seeded() -> None:\n    pathlib.Path("seeded.txt").write_text("x")\n    assert pathlib.Path("seeded.txt").read_text() == "x"\n' >>"${W}/port/${F}"
}

for form in its-def line-n first-decorator; do
  echo "===== ${form}"
  fresh "${form}"
  run "no seed"
  seed1 "${form}"
  run "seed 1: a case gives each input by position; its test has a decorator"
  perl -0pi -e "s/\n(\@before\(reset_logger\)\ndef test_log_before_enable_incomplete_frame_context)/\n${ONE}\n\${1}/" "${W}/port/${A}"
  run "seed 1, the comment above the first decorator"
  seed1 "${form}"
  perl -0pi -e "s/(\n\@before\(reset_logger\)\n)(def test_log_before_enable_incomplete_frame_context)/\${1}${ONE}\n\${2}/" "${W}/port/${A}"
  run "seed 1, the comment between the decorator and the def"
  seed1 "${form}"
  perl -0pi -e "s/\nenable_no_frame_available = case\(/\n${ONE}\nenable_no_frame_available = case(/" "${W}/port/${A}"
  run "seed 1, the comment above the case"
  seed2 "${form}"
  run "seed 2: a test with no decorator keeps a file in the tree"
  perl -0pi -e "s/\n(def test_seeded)/\n${TWO}\n\${1}/" "${W}/port/${F}"
  run "seed 2, the comment above the def"
  seed2 "${form}"
  perl -0pi -e "s/\n(def reset_logger)/\n${TWO}\n\${1}/" "${W}/port/${F}"
  run "seed 2, the comment above a function that is no test"
done

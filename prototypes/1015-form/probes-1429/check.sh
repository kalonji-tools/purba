#!/usr/bin/env bash
# The probes of #1429 that runall.sh does not run: two type checkers, and two runners that must
# say no. Each output goes to ../runs/ with its command. Needs uvx; pyright and ty are not pinned.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
form="${here}/.."
py="${PY:-${form}/.venv/bin/python}"
runs="${form}/runs"
scratch="$(mktemp -d)"
base="$(git -C "${form}" rev-parse 107b09a6)" # the 1015 form, before #1429

# the checkers on the new cases.py, and on the cases.py of 107b09a6 (every TUNE must be refused)
{
  echo "\$ pyright $(uvx pyright --version | tail -n 1 | cut -d' ' -f2) -p probes-1429 (strict)"
  uvx pyright -p "${here}" | sed "s#${here}/##"
  echo
  echo "\$ ty $(uvx ty --version | cut -d' ' -f2) check typed/check_forms.py"
  (cd "${scratch}" && uvx ty check --python "${form}/.venv" --extra-search-path "${form}" \
    --extra-search-path "${form}/examples/src" --extra-search-path "${here}" \
    --output-format concise "${here}/typed/check_forms.py") | sed "s#${here}/##"
} >"${runs}/probes-1429_checkers.txt" 2>&1

mkdir -p "${scratch}/old" "${scratch}/typed"
git -C "${form}" show "${base}:prototypes/1015-form/cases.py" >"${scratch}/old/cases.py"
git -C "${form}" show "${base}:prototypes/1015-form/run.py" >"${scratch}/old/run.py"
cp "${here}/typed/check_forms.py" "${scratch}/typed/"
cat >"${scratch}/typed/pyrightconfig.json" <<EOF
{"include": ["check_forms.py"], "extraPaths": ["${scratch}/old", "${form}", "${form}/examples/src",
 "${here}"], "pythonVersion": "3.12", "typeCheckingMode": "strict",
 "reportUnusedExpression": false, "reportUnusedCallResult": false}
EOF
{
  echo "\$ pyright -p typed (strict), with the cases.py of ${base:0:8} first on the path"
  uvx pyright -p "${scratch}/typed" | sed "s#${scratch}/typed/##"
} >"${runs}/probes-1429_checkers_old-cases.txt" 2>&1

# a runner that must say no: the 1015 runner, one file at a time
runner() { # runner <output name> <run.py> <files …>
  local out="$1" run_py="$2"
  shift 2
  (cd "${here}" && env TMPDIR="${scratch}" PYTHONPATH="${form}/examples/src" \
    PYTHONDONTWRITEBYTECODE=1 FORM_ACTS="${scratch}/${out}.acts" "${py}" "${run_py}" "$@") \
    2>&1 | sed -E 's/seed [0-9]+/seed N/; s/ [0-9]+\.[0-9]+ s$/ T s/'
}
{
  for f in test_pick.py test_tune.py test_refused.py; do
    echo "\$ python run.py@${base:0:8} ${f}"
    runner old "${scratch}/old/run.py" "${f}"
  done
} >"${runs}/probes-1429_old-runner.txt"

# the mutant: a TUNE holds only where it is written, not for the whole case
mkdir -p "${scratch}/mutant"
cp "${form}/cases.py" "${scratch}/mutant/"
"${py}" -I - "${form}/run.py" "${scratch}/mutant/run.py" <<'EOF'
import sys
src = open(sys.argv[1]).read()
old = "tuned = tunes[id(factory)].kwargs if id(factory) in tunes else {}"
assert src.count(old) == 1, "the line the mutant replaces is gone"
open(sys.argv[2], "w").write(src.replace(old, "tuned = given.kwargs  # MUTANT"))
EOF
{
  echo "\$ python run.py (MUTANT: a TUNE holds only where it is written) test_tune.py test_refused.py"
  runner mutant "${scratch}/mutant/run.py" test_tune.py test_refused.py
} >"${runs}/probes-1429_mutant.txt"

for f in checkers checkers_old-cases old-runner mutant; do
  printf '%-36s %s\n' "probes-1429_${f}" "$(grep -E 'errors|diagnostics|cases:|refused:' \
    "${runs}/probes-1429_${f}.txt" | tail -n 1)"
done
rm -rf "${scratch}"

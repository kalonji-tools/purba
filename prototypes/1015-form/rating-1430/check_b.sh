#!/usr/bin/env bash
# Form B against its probes: the runner, then pyright and ty with B's cases.py, then pyright with
# A's cases.py, which must refuse `tune=`. Writes ../runs/rating-1430_form-b*.txt. Needs uvx.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
form="${here}/.."
py="${PY:-${form}/.venv/bin/python}"
runs="${form}/runs"
scratch="$(mktemp -d)"
mkdir -p "${scratch}/b" "${scratch}/a"
cp "${form}/run.py" "${form}/verify.py" "${scratch}/b/"
"${py}" -I "${here}/form_b.py" "${form}/cases.py" "${scratch}/b/cases.py"
cp "${form}/cases.py" "${scratch}/a/"
path="${form}/probes-1429:${form}/examples/src"

(cd "${here}/probes-b" && env TMPDIR="${scratch}" PYTHONPATH="${path}" PYTHONDONTWRITEBYTECODE=1 \
  FORM_ACTS="${scratch}/acts" FORM_SUMMARY="${scratch}/b.json" "${py}" "${scratch}/b/run.py" .) \
  2>&1 | sed -E 's/seed [0-9]+/seed N/; s/ [0-9]+\.[0-9]+ s$/ T s/' >"${runs}/rating-1430_form-b.txt"
(cd "${here}/probes-b" && "${py}" -I "${scratch}/b/verify.py" "${scratch}/b.json" test_*.py) \
  >"${runs}/rating-1430_form-b_verify.txt" 2>&1

checkers() { # checkers <cases.py folder>
  printf '{"include": ["test_tune_b.py"], "extraPaths": ["%s", "%s/probes-1429", "%s/examples/src"],
  "pythonVersion": "3.12", "typeCheckingMode": "strict"}\n' "$1" "${form}" "${form}" \
    >"${scratch}/pyrightconfig.json"
  cp "${here}/probes-b/test_tune_b.py" "${scratch}/"
  echo "\$ pyright $(uvx pyright --version | tail -n 1 | cut -d' ' -f2) (strict), cases.py of form $2"
  uvx pyright -p "${scratch}" | sed "s#${scratch}/##"
  echo
  echo "\$ ty $(uvx ty --version | cut -d' ' -f2) check, cases.py of form $2"
  (cd "${scratch}" && uvx ty check --python "${form}/.venv" --extra-search-path "$1" \
    --extra-search-path "${form}/probes-1429" --extra-search-path "${form}/examples/src" \
    --output-format concise test_tune_b.py) | sed "s#${scratch}/##"
  echo
}
{
  checkers "${scratch}/b" B
  checkers "${scratch}/a" A
  # the signature tune does not use: a keyword after `*args: P.args`
  mkdir -p "${scratch}/kw"
  cp "${here}/probes-b/kwonly_after_args.py" "${scratch}/kw/"
  echo "\$ pyright kwonly_after_args.py"
  (cd "${scratch}/kw" && uvx pyright kwonly_after_args.py) | sed "s#${scratch}/kw/##"
  echo
  echo "\$ ty check kwonly_after_args.py"
  (cd "${scratch}/kw" && uvx ty check --output-format concise kwonly_after_args.py)
} >"${runs}/rating-1430_form-b_checkers.txt" 2>&1

tail -n 1 "${runs}/rating-1430_form-b.txt"
tail -n 1 "${runs}/rating-1430_form-b_verify.txt"
grep -E 'errors|diagnostics|All checks' "${runs}/rating-1430_form-b_checkers.txt"
rm -rf "${scratch}"

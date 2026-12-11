#!/usr/bin/env bash
# The probes of a test with cases that keeps no default, each output to ../runs/ with its command:
# the runner in each form, the two type checkers, the two ports and their costs.
# Needs uvx for pyright and ty, and ruff (RUFF) for to_none.py and count.py.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
form="$(cd "${here}/.." && pwd)"
py="${PY:-${form}/.venv/bin/python}"
runs="${form}/runs"
bench="${form}/benchmark"
flaskr_src="${bench}/flaskr-blog/flaskr-src"
seed=1456
scratch="$(mktemp -d)"

runner() { # runner <dir> <FORM_DEFAULTS> <summary> <PYTHONPATH> <args …>
  local dir="$1" mode="$2" summary="$3" path="$4"
  shift 4
  mkdir -p "${scratch}/tmp"
  (cd "${dir}" && env TMPDIR="${scratch}/tmp" FORM_DEFAULTS="${mode}" PYTHONPATH="${path}" \
    PYTHONDONTWRITEBYTECODE=1 FORM_SUMMARY="${summary}" "${py}" "${form}/run.py" "$@") 2>&1 |
    sed -E "s#${scratch}#\$SCRATCH#g; s/seed [0-9]+/seed N/; s/ [0-9]+\.[0-9]+ s$/ T s/"
}

# items 1 and 5: the runner on the probes, in each form
{
  for mode in stay none; do
    echo "\$ FORM_DEFAULTS=${mode} python run.py test_defaults.py test_value_default.py"
    runner "${here}" "${mode}" "${scratch}/probes-${mode}.json" "" test_defaults.py test_value_default.py
    echo
  done
} >"${runs}/probes-1456.txt"

# item 2: pyright and ty, strict, on the probes and on each port in which each case names each input
{
  echo "\$ pyright $(uvx pyright --version | tail -n 1 | cut -d' ' -f2) -p probes-1456 (strict)"
  uvx pyright -p "${here}" | sed "s#${here}/##"
  echo
  echo "\$ ty $(uvx ty --version | cut -d' ' -f2) check test_defaults.py test_value_default.py"
  (cd "${here}" && uvx ty check --python "${form}/.venv" --extra-search-path "${form}" \
    --output-format concise test_defaults.py test_value_default.py)
  # each port's config names ../../.venv, which is benchmark/.venv; it links the form's venv here
  [[ -e "${bench}/.venv" ]] || { ln -s ../.venv "${bench}/.venv" && linked=1; }
  for port in loguru-format flaskr-blog; do
    for dir in form form-none; do
      echo
      echo "\$ pyright -p benchmark/${port}/${dir}"
      uvx pyright -p "${bench}/${port}/${dir}" | sed "s#${bench}/${port}/${dir}/##"
      echo
      echo "\$ ty check (benchmark/${port}/${dir})"
      (cd "${bench}/${port}/${dir}" && uvx ty check --output-format concise)
    done
  done
  [[ -n "${linked:-}" ]] && rm "${bench}/.venv"
} >"${runs}/probes-1456_checkers.txt" 2>&1

# items 1 and 3: each port in each form, on one seed, and the outcome of each case compared
{
  for port in loguru-format flaskr-blog; do
    for pair in form:stay form-none:none form:none; do
      dir="${pair%%:*}" mode="${pair##*:}"
      echo "\$ FORM_DEFAULTS=${mode} python run.py --seed ${seed} .   (benchmark/${port}/${dir})"
      runner "${bench}/${port}/${dir}" "${mode}" "${scratch}/${port}-${dir}-${mode}.json" \
        "${flaskr_src}" --seed "${seed}" .
      rm -rf "${flaskr_src}/instance"
      echo
    done
    echo "\$ compare each case's outcome: ${port}/form (stay) against ${port}/form-none (none)"
    "${py}" -I - "${scratch}/${port}-form-stay.json" "${scratch}/${port}-form-none-none.json" <<'EOF'
import json, sys
rows = ([json.loads(line) for line in open(p) if line.strip()] for p in sys.argv[1:])
old, new = ({(r["test"], r["case"]): r["status"] for r in rs} for rs in rows)
diff = sorted(k for k in old.keys() | new.keys() if old.get(k) != new.get(k))
for k in diff:
    print(f"BAD {k[0]} {k[1]}: {old.get(k)} → {new.get(k)}")
print(f"{'ok ' if not diff else 'BAD'} {len(old) - len(diff)} of {len(old)} cases keep their outcome")
EOF
    echo
  done
} >"${runs}/probes-1456_ports.txt"

# items 4 and 5: the diff of each port, the first case of a test, and the costs
{
  for p in loguru-format/test_add_option_format.py flaskr-blog/test_blog.py; do
    echo "\$ diff -u benchmark/${p%%/*}/form/${p##*/} benchmark/${p%%/*}/form-none/${p##*/}"
    (cd "${bench}" && diff -u --label "form/${p##*/}" --label "form-none/${p##*/}" \
      "${p%%/*}/form/${p##*/}" "${p%%/*}/form-none/${p##*/}")
    echo
  done
  cd "${here}/first-case" || exit 1
  "${py}" -I "${here}/to_none.py" stay.py "${scratch}/none.py"
  echo "\$ diff -u first-case/before.py first-case/stay.py   (the first case, defaults stay)"
  diff -u --label before.py --label stay.py before.py stay.py
  echo
  echo "\$ diff -u first-case/before.py <to_none.py of stay.py>   (the first case, each case names each input)"
  diff -u --label before.py --label none.py before.py "${scratch}/none.py"
} >"${runs}/probes-1456_diffs.txt"
{
  for p in loguru-format/test_add_option_format.py flaskr-blog/test_blog.py; do
    echo "\$ python count.py benchmark/${p%%/*}/form/${p##*/} benchmark/${p%%/*}/form-none/${p##*/}"
    "${py}" -I "${here}/count.py" "${bench}/${p%%/*}/form/${p##*/}" "${bench}/${p%%/*}/form-none/${p##*/}"
    echo
  done
} >"${runs}/probes-1456_counts.txt"

for f in "" _checkers _ports _diffs _counts; do
  printf '%-26s %s\n' "probes-1456${f}" "$(grep -E 'errors|diagnostics|cases:|keep their|lines changed|^\+\+\+' \
    "${runs}/probes-1456${f}.txt" | tail -n 1)"
done
rm -rf "${scratch}"

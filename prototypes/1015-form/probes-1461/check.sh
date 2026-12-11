#!/usr/bin/env bash
# The runner on the six seeded checks, in each form of their names, to ../runs/probes-1461.txt.
# The weighed form is run.py and FORM.md rewritten by ../rating-1461/names.sed. Exits 1 when a
# name is missing, or when the weighed form still holds a picked name.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
form="$(cd "${here}/.." && pwd)"
py="${PY:-${form}/.venv/bin/python}"
scratch="$(mktemp -d)"
picked=(stock-without-fingerprints stock-changed-in-reading stock-left-changed
  stock-parameter-set temporary-directory-left file-left-in-tree)
# shellcheck disable=SC2034 # read through declare -n
weighed=(no-fingerprints reading-changed-stock stock-not-restored
  stock-set-by-case directory-not-removed tree-changed)
bad=0

run_form() { # run_form <picked|weighed>
  local dir="${scratch}/$1"
  mkdir -p "${dir}/tmp"
  cp "${form}/cases.py" "${here}/test_breaches.py" "${dir}/"
  if [[ $1 == weighed ]]; then
    sed -f "${form}/rating-1461/names.sed" "${form}/run.py" >"${dir}/run.py"
    sed -f "${form}/rating-1461/names.sed" "${here}/test_breaches.py" >"${dir}/test_breaches.py"
  else
    cp "${form}/run.py" "${dir}/"
  fi
  (cd "${dir}" && env TMPDIR="${dir}/tmp" PYTHONDONTWRITEBYTECODE=1 "${py}" run.py --seed 1461 \
    test_breaches.py) 2>&1 |
    sed -E "s#${scratch}#\$SCRATCH#g; s/case-[a-z0-9_]+/case-X/g; s/tmp[a-z0-9_]{8}/tmpX/g"
}

for f in picked weighed; do
  out="$(run_form "${f}")"
  printf '$ python run.py --seed 1461 test_breaches.py   (names: %s)\n%s\n\n' "${f}" "${out}"
  declare -n want="${f}"
  for name in "${want[@]}"; do # the line of the breach itself, not a warning or a suppression
    grep -qE "^ +(what +)?\[${name}\] " <<<"${out}" || {
      echo "MISSING [${name}] in the ${f} form" >&2
      bad=1
    }
  done
  if [[ ${f} == weighed ]]; then
    sed -f "${form}/rating-1461/names.sed" "${form}/FORM.md" >"${scratch}/FORM.md"
    for name in "${picked[@]}"; do
      for where in "${scratch}/weighed/run.py" "${scratch}/FORM.md"; do
        if grep -qF "${name}" "${where}"; then
          echo "${where##*/} of the weighed form still holds ${name}" >&2
          bad=1
        fi
      done
      if grep -qF "${name}" <<<"${out}"; then
        echo "the weighed run still prints ${name}" >&2
        bad=1
      fi
    done
  fi
done >"${form}/runs/probes-1461.txt"
chmod -R u+w "${scratch}" && rm -rf "${scratch}"
exit "${bad}"

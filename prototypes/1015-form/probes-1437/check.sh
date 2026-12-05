#!/usr/bin/env bash
# The probes of #1437, each output to ../runs/ with its command: the patched runner, the runner of
# a112c624 on the same files, and the cost of a walk and of a fingerprint.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
form="${here}/.."
py="${PY:-${form}/.venv/bin/python}"
runs="${form}/runs"
base="$(git -C "${form}" rev-parse a112c624)" # the runner before #1437

runner() { # runner <run.py> <scratch> <files …>
  local run_py="$1" s="$2"
  shift 2
  mkdir -p "${s}/tmp" "${s}/db"
  echo first >"${here}/touched.txt"
  (cd "${here}" && env TMPDIR="${s}/tmp" PROBE_1437_DIR="${s}/db" PYTHONPATH="${form}/examples/src" \
    PYTHONDONTWRITEBYTECODE=1 FORM_SUMMARY="${s}/summary.json" "${py}" "${run_py}" "$@") 2>&1 |
    sed -E "s#${s}#\$SCRATCH#g; s/seed [0-9]+/seed N/; s/ [0-9]+\.[0-9]+ s$/ T s/"
}

new="$(mktemp -d)"
{
  echo "\$ python run.py test_undo.py test_tmpdir.py test_tree.py"
  runner "${form}/run.py" "${new}" test_undo.py test_tmpdir.py test_tree.py
} >"${runs}/probes-1437.txt"

{
  (cd "${here}" && "${py}" -I "${form}/verify.py" "${new}/summary.json" test_*.py)
  # item 5: each case had a folder of its own, and none is left but the one item 6 locks
  mapfile -t dirs < <(xargs -n1 dirname <"${new}/db/tmpdirs.log" | sort -u)
  [[ ${#dirs[@]} == 3 ]] && echo "ok  three cases logged three folders" ||
    echo "BAD the cases logged ${#dirs[@]} folders, not 3"
  left="$(find "${new}/tmp" -mindepth 1 -maxdepth 1 | sed "s#${new}#\$SCRATCH#")"
  locked="$(sed -n 3p "${new}/db/tmpdirs.log" | xargs dirname | sed "s#${new}#\$SCRATCH#")"
  [[ "${left}" == "${locked}" ]] && echo "ok  only the locked folder is left: ${left}" ||
    echo "BAD left after the run: ${left:-nothing}, locked: ${locked}"
  # item 7: the runner keeps each file a case left
  for f in leftover.txt touched.txt; do
    [[ -f "${here}/${f}" ]] && echo "ok  ${f} is kept" || echo "BAD ${f} is gone"
  done
} >"${runs}/probes-1437_verify.txt"
chmod -R u+w "${new}"
rm -rf "${new}" "${here}/leftover.txt" "${here}/touched.txt"

old="$(mktemp -d)"
git -C "${form}" show "${base}:prototypes/1015-form/run.py" >"${old}/run.py"
cp "${form}/cases.py" "${old}/"
{
  echo "\$ python run.py@${base:0:8} test_undo.py test_tmpdir.py test_tree.py"
  runner "${old}/run.py" "${old}/s" test_undo.py test_tmpdir.py test_tree.py
  echo "\$ ls \$SCRATCH/tmp  # what the old runner leaves where the cases made their files"
  ls "${old}/s/tmp"
} >"${runs}/probes-1437_old-runner.txt"
chmod -R u+w "${old}"
rm -rf "${old}" "${here}/leftover.txt" "${here}/touched.txt"

cost="$(mktemp -d)"
{
  echo "\$ python cost.py \$SCRATCH <purba's tree, no build> <a purba checkout, with its build>"
  (cd "${here}" && "${py}" cost.py "${cost}" "$(git -C "${form}" rev-parse --show-toplevel)" \
    "$(realpath "${PURBA_BUILT:-${form}/../../../purba}")") | sed "s#${HOME}#~#g"
} >"${runs}/probes-1437_cost.txt"
rm -rf "${cost}"

for f in "" _verify _old-runner _cost; do
  printf '%-28s %s\n' "probes-1437${f}" "$(tail -n 1 "${runs}/probes-1437${f}.txt")"
done

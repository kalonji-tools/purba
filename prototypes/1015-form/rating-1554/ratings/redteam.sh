#!/usr/bin/env bash
# Probe the claims that the raters share, before the README states them.
# $1 = a python with flask and loguru. Run from this folder, after ../rules/derive.py.
set -euo pipefail
P="$1"
H="$(cd "$(dirname "$0")/.." && pwd)"
K="${H}/../rating-1457/benchmark"

echo '== 1. the rules sheet: a hint, the line that repeats a seed, and the count of bracket checks'
grep -n 'with a hint' "${H}/forms/sketch/FORM.md" || true
grep -n 'A failed or refused case says how to repeat' "${H}/forms/sketch/FORM.md" || true
grep -n 'Seven checks put a name in brackets' "${H}/forms/sketch/FORM.md" || true

echo '== 2. the forms differ only in run.py'
for f in where way-out both; do
  for n in FORM.md cases.py; do cmp -s "${H}/forms/sketch/${n}" "${H}/forms/${f}/${n}" && echo "${f}/${n} same"; done
done

echo '== 3. the line of seed 3 is the first line of the case, and the key sits on the next'
grep -n 'exists_required_update = case(' "${K}/none/tests/flaskr/test_blog.py"
grep -n 'path="/2/update"' "${K}/none/tests/flaskr/test_blog.py"

echo '== 4. a refused case of seeds 1 to 4 prints no line that repeats its seed'
w="$(mktemp -d)"
cp -r "${K}/none/tests" "${w}/tests"
cp -r "${K}/pytest/app" "${w}/app"
cp "${H}/forms/sketch/run.py" "${H}/forms/sketch/cases.py" "${w}/"
sed -i 's|auth=use(auth), path="/2/update"|auth=use(auth), pth="/2/update"|' "${w}/tests/flaskr/test_blog.py"
out="$(cd "${w}" && env -i PYTHONPATH=app PATH=/usr/bin:/bin TMPDIR="${w}" "${P}" run.py tests 2>&1 || true)"
grep -A2 'refused$' <<<"${out}" | sed "s#${w}#.#g"
echo "lines that name --seed: $(grep -c -- '--seed' <<<"${out}" || true)"
rm -rf "${w}"

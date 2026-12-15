#!/usr/bin/env bash
# Probe the claims that the raters share, before the README states them.
# $1 = a python with flask and loguru. Run from this folder, after ../rules/derive.py.
set -euo pipefail
P="$1"
H="$(cd "$(dirname "$0")/.." && pwd)"
K="${H}/../rating-1457/benchmark"

echo '== 1. the rules sheet: a stock of both bases, the tag table, and every fault at once'
grep -n 'or both' "${H}/forms/sketch/FORM.md" || true
grep -n 'stock-without-fingerprints' "${H}/forms/sketch/FORM.md" || true
grep -n 'every fault at once' "${H}/forms/sketch/FORM.md" || true

echo '== 2. the runner gives one fault of a stock: a lacked method before a method that yields'
w="$(mktemp -d)"
cp -r "${K}/none/tests" "${w}/tests"
cp -r "${K}/pytest/app" "${w}/app"
cp "${H}/forms/both/run.py" "${H}/forms/both/cases.py" "${w}/"
"${P}" - "${w}/tests/flaskr/test_blog.py" <<'PY'
import sys, pathlib, re
f = pathlib.Path(sys.argv[1])
t = f.read_text()
t = t.replace("        return app\n", "        yield app\n\n        os.close(self.db_fd)\n", 1)
t = re.sub(r"    def discard\(self.*?\n\n", "", t, count=1, flags=re.S)
f.write_text(t)
PY
(cd "${w}" && env -i PYTHONPATH=app PATH=/usr/bin:/bin TMPDIR="${w}" "${P}" run.py tests 2>&1 |
  grep -A1 -m1 'refused' | sed "s#${w}#.#g") || true
echo "lines that name a yield: $(cd "${w}" && env -i PYTHONPATH=app PATH=/usr/bin:/bin TMPDIR="${w}" "${P}" run.py tests 2>&1 | grep -c 'yields' || true)"
rm -rf "${w}"

echo '== 3. the way out of a stock with no Fingerprints names fingerprint, also when the class has one'
grep -n 'add Fingerprints and def fingerprint' "${H}/rules/derive.py"

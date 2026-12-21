#!/usr/bin/env bash
# Probe the claims that the raters share, with a fresh run of each seed in each version.
# $1 = a python with flask, loguru and pytest. Writes what it found to stdout.
set -euo pipefail
H="$(cd "$(dirname "$0")" && pwd)"
K="$(cd "${H}/../../rating-1457/benchmark" && pwd)"
F="$(cd "${H}/../forms" && pwd)"
out="$(mktemp)"
"$1" "${H}/seed.py" "$1" >"${out}"
echo "== in each run: the lines that carry Python's suggestion, a note or a way out, and the count line"
awk '/^== seed/ { if (h) print h " | did you mean: " d " | note: " n " | write/import: " w " | blocked lines: " b " | " c
    h = $0; d = 0; n = 0; w = 0; b = 0; c = "" }
  /Did you mean/ { d++ }
  /create_app sets DATABASE/ { n++ }
  /^ +(write|import) / { w++ }
  /⊘/ { b++ }
  /^══/ { c = $0 }
  END { print h " | did you mean: " d " | note: " n " | write/import: " w " | blocked lines: " b " | " c }' "${out}" |
  sed -E 's/ · seed [0-9]+.*//'
echo "== seed 4: the lines of the refused file"
grep -A2 'file is refused' "${out}" | sed -E 's#\(/[^)]*/flaskr/#(…/flaskr/#' | sort -u
rm -f "${out}"
w="$(mktemp -d)"
echo "== seed 6 in \"own\", with its way out followed: fetch → patch"
cp -r "${K}/none/tests" "${w}/tests"
cp -r "${K}/pytest/app" "${w}/app"
cp "${F}/own/run.py" "${F}/own/cases.py" "${w}/"
sed -i 's#    index = client.get("/")#    index = client.patch("/")#' "${w}/tests/flaskr/test_blog.py"
grep -c 'client.patch("/")' "${w}/tests/flaskr/test_blog.py"
(cd "${w}" && PYTHONPATH=app TMPDIR="${w}" "$1" run.py tests >"${w}/out.txt" 2>&1) && echo "exit 0" || echo "exit $?"
grep -E '^══' "${w}/out.txt" | sed -E 's/ · seed [0-9]+.*//'
grep -c '405 Method Not Allowed' "${w}/out.txt"
rm -rf "${w}"
w="$(mktemp -d)"
echo "== seed 3 in pytest: does its line keep Python's suggestion?"
cp -r "${K}/pytest/." "${w}/"
sed -i '0,/client.get("\/")/s##clinet.get("/")#' "${w}/tests/flaskr/test_blog.py"
grep -c 'clinet.get' "${w}/tests/flaskr/test_blog.py"
(cd "${w}" && PYTHONPATH=app TMPDIR="${w}" "$1" -m pytest -p no:cacheprovider tests/flaskr >"${w}/out.txt" 2>&1) || true
grep -E "^E +NameError" "${w}/out.txt" | sort -u
rm -rf "${w}"
echo "== Python's suggestion of a name, by how far the wrong name is"
"$1" - <<'PY'
import traceback

def test_index(client, auth):
    for stmt in ("auht.login()", "clinet.get('/')"):
        try:
            exec(stmt, {}, {"client": client, "auth": auth})
        except NameError as e:
            print(f"{stmt:16}", "".join(traceback.TracebackException.from_exception(e).format_exception_only()).strip())

test_index(object(), object())
PY

#!/usr/bin/env bash
# Probe the claims that the raters share, before the README states them.
# $1 = a python with flask and loguru. Run from this folder, after ../rules/derive.py.
set -euo pipefail
P="$1"
H="$(cd "$(dirname "$0")/.." && pwd)"
K="${H}/../rating-1457/benchmark"

echo '== 1. the forms differ only in run.py'
for f in where way-out both; do
  for n in FORM.md cases.py; do cmp -s "${H}/forms/sketch/${n}" "${H}/forms/${f}/${n}" && echo "${f}/${n} same"; done
done

echo '== 2. the rules name a project error only for an undo and for a suppression that suppresses nothing, list no async fixture, and promise a hint'
grep -n -o 'that raises is a project error of the case' "${H}/forms/sketch/FORM.md" || true
grep -n -o 'A suppression that suppresses nothing is a project error' "${H}/forms/sketch/FORM.md" || true
echo "lines that name async: $(grep -c -i 'async' "${H}/forms/sketch/FORM.md" || true)"
grep -n -o 'a misspelled or missing input (with a hint)' "${H}/forms/sketch/FORM.md" || true

run() { # $1 = the form, $2 = a python file that changes tests/flaskr/test_blog.py in place
  local w out
  w="$(mktemp -d)"
  cp -r "${K}/none/tests" "${w}/tests"
  cp -r "${K}/pytest/app" "${w}/app"
  cp "${H}/forms/$1/run.py" "${H}/forms/$1/cases.py" "${w}/"
  (cd "${w}" && "${P}" -c "$2")
  out="$(cd "${w}" && env -i PYTHONPATH=app PATH=/usr/bin:/bin TMPDIR="${w}" "${P}" run.py tests/flaskr 2>&1 || true)"
  sed "s#${w}#.#g" <<<"${out}"
  rm -rf "${w}"
}

SEED2='
import pathlib
p = pathlib.Path("tests/flaskr/test_blog.py")
t = p.read_text()
old = "    return app.test_client()\n"
assert t.count(old) == 1
t = t.replace(old, "    return open_client(app)\n")
t = t.replace("def client(", "async def open_client(app: Flask) -> FlaskClient:\n    return app.test_client()\n\n\ndef client(", 1)
p.write_text(t)
'
echo '== 3. a fixture that gives a coroutine: the case is marked "!", says "project error", counts as both, and prints a line of random'
out="$(run sketch "${SEED2}")"
grep -m1 -A3 '! test_index › inputs' <<<"${out}" | cut -c1-160
tail -1 <<<"${out}" | cut -c1-90

SUBCLASS='
import pathlib
p = pathlib.Path("tests/flaskr/test_blog.py")
t = p.read_text()
def once(old, new):
    global t
    assert t.count(old) == 1, old
    t = t.replace(old, new)
once("        return app\n", "        return app\n\n    config: dict[str, object] = {}\n")
once("\"DATABASE\": db_path}", "\"DATABASE\": db_path, **self.config}")
once("def client(", "class OtherApp(App):\n    config = {\"SECRET_KEY\": \"other\"}\n\n\ndef client(")
once("app: Flask = use(App)\n) -> None:\n    auth.login()\n    page = client.get(\"/create\")", "app: Flask = use(OtherApp)\n) -> None:\n    auth.login()\n    page = client.get(\"/create\")")
p.write_text(t)
'
echo '== 4. the way out of seed 6, followed alone: a stock of its own for test_create, and client still takes App'
out="$(run both "${SUBCLASS}")"
grep -A3 'test_create' <<<"${out}" | grep -v '^ *✓' | cut -c1-200 | head -6
tail -1 <<<"${out}" | cut -c1-90
echo '== 5. and with client=use(client, app=use(OtherApp)) beside it'
out="$(run both "${SUBCLASS}
t = p.read_text()
old = \"client: FlaskClient = use(client), auth: AuthActions = use(auth), app: Flask = use(OtherApp)\"
assert t.count(old) == 1
p.write_text(t.replace(old, old.replace(\"use(client)\", \"use(client, app=use(OtherApp))\")))
")"
grep -A3 'test_create' <<<"${out}" | grep -v '^ *✓' | cut -c1-200 | head -6
tail -1 <<<"${out}" | cut -c1-90

echo '== 6. the first line of a fault of each seed, in each version'
"${P}" "${H}/ratings/seed.py" "${P}" | awk '
  /^== seed/ { head = substr($0, 4); n = 0; next }
  n == 0 && (/! .* refused$/ || /! refused:$/) { getline; sub(/^ +/, ""); print head " :: " $0; n = 1; next }
  n == 0 && /project error: / { sub(/^ +(what +|⚠ )?/, ""); print head " :: " $0; n = 1 }
'

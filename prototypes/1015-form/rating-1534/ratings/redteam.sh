#!/usr/bin/env bash
# Check, in fresh copies, two claims that the raters share: seed 1 prints one refusal line for each
# route to the fixture that yields, and "return the value" passes with no cleanup.
# $1 = a python with flask and loguru.
set -uo pipefail
PY="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1534/
K="$(cd "${H}/../rating-1457/benchmark" && pwd)"
echo "== the refusal lines of seed 1, each form"
"${PY}" "${H}/ratings/seed.py" "${PY}" | awk '/^== seed 1/{f=$0; next} /^== /{f=""} f && /yields/ {n[f]++} END {for (k in n) print k ": " n[k] " lines"}' | sort
echo "== seed 1 fixed by returning the value: app returns, with no cleanup"
w="$(mktemp -d)"
cp -r "${K}/none/tests" "${w}/tests"
cp -r "${K}/pytest/app" "${w}/app"
cp "${H}/forms/sketch/run.py" "${H}/forms/sketch/cases.py" "${w}/"
"${PY}" - "${w}/tests/flaskr/test_blog.py" <<'EOF'
import pathlib, re, sys
p = pathlib.Path(sys.argv[1])
fn = '''def app() -> Flask:
    _, db_path = tempfile.mkstemp()
    app = create_app({"TESTING": True, "DATABASE": db_path})
    with app.app_context():
        init_db()
        get_db().executescript(_data_sql)
    return app
'''
t = re.sub(r"class App\(.*?        return users, posts\n", fn, p.read_text(), flags=re.S)
p.write_text(t.replace("use(App)", "use(app)"))
EOF
(cd "${w}" && PYTHONPATH=app "${PY}" run.py tests 2>&1 | tail -1 | sed -E 's/seed [0-9]+/seed N/; s/ [0-9.]+ s$/ T s/')
echo "(exit ${PIPESTATUS[0]})"
rm -rf "${w}"

#!/usr/bin/env bash
# Print each line of the round on the wheel of this branch.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -uo pipefail
E="$1"
P="$E/probe-forms"
rm -rf "$P"
mkdir -p "$P/tests"
cd "$P" || exit 1
printf '[project]\nname = "probe"\nversion = "0"\n\n[tool.purba]\n\n[tool.purba.tags]\nsmoke = "a quick check of the parser"\n' >pyproject.toml
cat >tests/test_import_name.py <<'EOF'
from purba import tag


@tag("smoke")
def test_name():
    assert 1 + 1 == 2
EOF
cat >tests/test_import_module.py <<'EOF'
import purba


@purba.tag("smoke")
def test_module():
    assert 1 + 1 == 2
EOF
run() {
  echo "\$ $*"
  "$@" 2>&1
  echo "exit $?"
  echo
}
echo "== both forms import the tag"
run "$E/.venv/bin/purba" 'tag(smoke)'

echo "== a file that does not import the tag, in each form"
sed -i '/^from purba import tag$/d' tests/test_import_name.py
sed -i '/^import purba$/d' tests/test_import_module.py
run "$E/.venv/bin/purba" tests
rm -f tests/test_import_*.py

echo "== a tag from a name"
cat >tests/test_from_name.py <<'EOF'
import purba

SMOKE = "smoke"


@purba.tag(SMOKE)
def test_name():
    assert 1 + 1 == 2
EOF
run "$E/.venv/bin/purba" tests
rm -f tests/test_from_name.py

echo "== the same tag twice"
cat >tests/test_twice.py <<'EOF'
import purba


@purba.tag("smoke")
@purba.tag("smoke")
def test_twice():
    assert 1 + 1 == 2
EOF
run "$E/.venv/bin/purba" tests

echo "== a query of a tag that the table does not hold, in each wording"
sed -i '0,/^@purba.tag("smoke")$/{/^@purba.tag("smoke")$/d}' tests/test_twice.py
run env PURBA_WORDS=1 "$E/.venv/bin/purba" 'tag(smkoe)'
run env PURBA_WORDS=2 "$E/.venv/bin/purba" 'tag(smkoe)'

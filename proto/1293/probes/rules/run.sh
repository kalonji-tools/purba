#!/usr/bin/env bash
# Probe the behaviours that the rules of #1293 describe, on one build.
# Usage: probe-rules.sh <venv> <empty dir>
set -u
V=$1
P=$2
mkdir -p "$P/tests/unix" "$P/tests/mac"
cd "$P" || exit 2
git init -q .
cat >pyproject.toml <<'EOF'
[project]
name = "probe"
version = "0"

[tool.purba]

[tool.purba.platform]
linux = "!path(tests/mac/**)"
EOF
cat >tests/test_a.py <<'EOF'
def test_add():
    assert 1 + 1 == 2


def test_fails():
    assert 1 + 1 == 3


def test_raises():
    {}["key"]
    assert 1 == 1
EOF
cat >tests/unix/test_u.py <<'EOF'
def test_unix():
    assert 3 == 3
EOF
cat >tests/mac/test_m.py <<'EOF'
def test_mac():
    assert 4 == 4
EOF
row() {
  echo "### (${PWD#"$P"}) purba $*"
  "$V/bin/purba" "$@" >out.txt 2>err.txt
  code=$?
  sed 's/^/  stdout: /' out.txt
  sed 's/^/  stderr: /' err.txt
  echo "  exit: $code"
  rm -f out.txt err.txt
  if [ -f "$P/.purba/failed.q" ]; then sed 's/^/  failed.q: /' "$P/.purba/failed.q"; else echo "  failed.q: (none)"; fi
}
echo "purba: $V/bin/purba"
row
cat .purba/.gitignore | sed 's/^/  .gitignore: /'
row @.purba/failed.q
row 'tests/test_a.py::test_fails | tests/test_a.py::test_add'
(cd tests && row)
(cd tests && row @../.purba/failed.q)
row tests/mac/test_m.py
row tests/unix
row @.purba/missing.q
row '@.purba/failed.q | tests/unix'
row tests/test_a.py::test_add
chmod a-w .purba
row tests/test_a.py::test_fails
chmod u+w .purba
row --help
row tests nope
sed -i 's|^linux = .*|linux = "tag(slow)"|' pyproject.toml
row
sed -i 's|^linux = .*|linux = "!path(tests/mac/**"|' pyproject.toml
row

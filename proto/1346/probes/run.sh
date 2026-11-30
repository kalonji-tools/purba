#!/usr/bin/env bash
# Probe builds A, B, C on the two small tests of the port: a hook of the test,
# and a hook of the module, each of which takes the fork that reads the second
# expectation alone.
# $1 = the eval folder, which holds venv-a, venv-b, venv-c.
set -uo pipefail
E="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # proto/1346/
P="$E/probe"
rm -rf "$P"
mkdir -p "$P/tests"
printf '[project]\nname = "p"\nversion = "0"\n\n[tool.purba]\n' >"$P/pyproject.toml"
cp "$H/benchmark/purba/tests/test_fork_hook.py" "$H/benchmark/purba/tests/test_fork_hook_module.py" "$P/tests/"
for v in a b c; do
  echo "===== build $v: purba"
  (
    cd "$P" && "$E/venv-$v/bin/purba" 2>&1
    echo "exit $?"
  )
  rm -rf "$P/.purba"
done
echo "===== pytest (venv-a)"
(cd "$P" && "$E/venv-a/bin/pytest" -q -p no:cacheprovider tests 2>&1 | tail -2)

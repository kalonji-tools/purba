#!/usr/bin/env bash
# Fresh probes of the claims that decided the scores, tagged C1 to C5.
# $1 = the eval folder, which holds venv-a, venv-b, venv-c.
set -uo pipefail
E="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # proto/1346/
R="$E/redteam"
rm -rf "$R"
suite() { # $1 = the folder: the purba port as built for the raters
  mkdir -p "$1"
  (cd "$H/benchmark/purba" && tar --exclude=CHECKERS.txt.gz --exclude=NOTES.md -cf - .) | (cd "$1" && tar -xf -)
}
run() { # $1 = the build, $2 = the folder, then the query if any
  local v="$1" d="$2"
  shift 2
  (
    cd "$d" && "$E/venv-$v/bin/purba" "$@" 2>&1 | grep -v '| DEBUG\|| INFO'
    echo "exit ${PIPESTATUS[0]}"
  )
}

echo "## C1: each build's line for a hook of the test and a hook of the module"
for v in a b c; do
  suite "$R/c1-$v"
  echo "== build $v"
  run "$v" "$R/c1-$v" | grep reaped
done

echo "## C2: the hook of test_fork_hook_module.py is at module level"
grep -n register_at_fork "$H/benchmark/purba/tests/test_fork_hook_module.py"

echo "## C3: hooks that keep registering and wait for nothing run every case (build b)"
suite "$R/c3"
sed -i 's/lambda: os.waitpid(-1, 0)/lambda: None/' "$R/c3/tests/test_fork_hook.py" "$R/c3/tests/test_fork_hook_module.py"
run b "$R/c3"

echo "## C4: two seeded failures fail, and the printed rerun runs only them (build b)"
sed -i 's/sum(counted) == 6/sum(counted) == 7/' "$R/c3/tests/test_fork_hook.py"
sed -i '0,/"DEBUG c DEBUG\\n"/s//"DEBUG c INFO\\n"/' "$R/c3/tests/test_add_option_format.py"
run b "$R/c3"
run b "$R/c3" @.purba/failed.q

echo "## C5: a hook that a library registers as the test's module imports it"
# PYTHONPATH stands in for an installed library: a test's module cannot import
# a file beside it yet.
for v in a b c; do
  D="$R/c5-$v"
  mkdir -p "$D/tests" "$D/lib"
  printf '[project]\nname = "p"\nversion = "0"\n\n[tool.purba]\n' >"$D/pyproject.toml"
  printf '%s\n' 'import os' '' 'os.register_at_fork(after_in_parent=lambda: os.waitpid(-1, 0))' >"$D/lib/helper.py"
  printf '%s\n' 'import helper' '' '' 'def test_join():' '    joined = "-".join(["a", "b"])' \
    '    assert len(joined) == 3' '    assert joined == "a-b"' >"$D/tests/test_helper_hook.py"
  echo "== build $v: PYTHONPATH=lib purba"
  PYTHONPATH="$D/lib" run "$v" "$D"
done

echo "## C6: the three purba ports carry one NOTES.md, which quotes build A's words"
grep -c 'a wait in the test took' "$H/benchmark/purba/NOTES.md"

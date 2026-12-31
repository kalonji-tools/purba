#!/usr/bin/env bash
# dial.sh <purba>: `passed-output` at each level that a user can write, and each wrong value
purba=$1; d=$(mktemp -d); mkdir -p "$d/run" "$d/home/.config/purba"; cd "$d/run" || exit
export HOME=$d/home PYTHONDONTWRITEBYTECODE=1; unset XDG_CONFIG_HOME
printf 'def test_one() -> None:\n    print("of the pass")\n    got = 1\n    assert got == 1\n' > test_a.py
project() { printf '[tool.purba]\n%s\n' "$1" > pyproject.toml; }
user() { printf '%s\n' "$1" > "$HOME/.config/purba/purba.toml"; }
say() { echo "== $1"; shift; "$@" 2>&1 | sed "s#$d#…#g"; echo "[exit ${PIPESTATUS[0]}]"; }
project ''; user ''
say "no level" $purba
say "the flag, before a query" $purba --passed-output test_a.py
say "the variable" env PURBA_PASSED_OUTPUT=1 $purba
say "the flag beats the variable" env PURBA_PASSED_OUTPUT=0 $purba --passed-output
project 'passed-output = true'
say "the project" $purba
say "the variable 0 beats the project" env PURBA_PASSED_OUTPUT=0 $purba
say "an empty variable leaves the project" env PURBA_PASSED_OUTPUT= $purba
project ''; user 'passed-output = true'
say "the user" $purba
project 'passed-output = false'
say "the project beats the user" $purba
project 'passed-output = "yes"'; user $'passed-output = 1\ntest-files = ["*_test.py"]\npased-output = true'
say "wrong values in both files" $purba
user 'passed-output = '
say "a file of the user that is not TOML" $purba
project ''; user ''
say "a flag with a value" $purba --passed-output=1
say "a wrong variable, and a near one" env PURBA_PASSED_OUTPUT=yes PURBA_PASED_OUTPUT=1 $purba
mkdir -p "$d/xdg/purba"; echo 'passed-output = true' > "$d/xdg/purba/purba.toml"
say "XDG_CONFIG_HOME" env XDG_CONFIG_HOME="$d/xdg" $purba
cd /; rm -rf "$d"

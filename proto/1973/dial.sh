#!/usr/bin/env bash
# dial.sh <name of a wheel.sh venv>: each way to set cases-at-once, and each line that refuses it. Writes raw/dial.txt
here=$(cd "$(dirname "$0")" && pwd)
W=$(mktemp -d /tmp/claude-1973/dial-XXXX) && mkdir -p "$W/home/.config/purba" && cd "$W" || exit 1
export HOME=$W/home PATH=/tmp/claude-1973/venv-$1-3.14/bin:$PATH
printf 'def test_one():\n    got = 1\n    assert got == 1\n' >test_one.py
p() { printf '$ %s\n' "$*"; "$@" 2>&1; echo "-- exit $?"; }
project() { printf '[tool.purba]\n%s\n' "$1" >pyproject.toml; echo "== pyproject.toml: $1"; p purba; }
{
  printf '[tool.purba]\n' >pyproject.toml
  for v in 0 auto 2.5 -3 4; do p purba --cases-at-once "$v"; done
  p purba --cases-at-once
  p purba --cases-at-once 2 --cases-at-once 3
  for v in 0 auto 4; do p env PURBA_CASES_AT_ONCE="$v" purba; done
  for v in 0 '"auto"' 2.5 true '"4"' 4; do project "cases-at-once = $v"; done
  printf '[tool.purba]\n' >pyproject.toml
  echo 'cases-at-once = 4' >home/.config/purba/purba.toml
  echo "== ~/.config/purba/purba.toml: cases-at-once = 4"
  p purba
} >"$here/raw/dial.txt"

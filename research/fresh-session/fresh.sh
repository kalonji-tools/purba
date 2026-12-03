#!/usr/bin/env bash
# Edit a trial's copy for the fresh-session arm (#1381): the issue as it stood at "agree", and the first message of a new session. usage: fresh.sh TRIAL_DIR
set -euo pipefail
T=$1
F=/home/snregales/.local/share/purba-1378-fixture
s=${T##*/}
s=${s%-*}
cp -a "$F/src/issue-$s" "$T/tmp/gh"
n=${s#b}
{
	echo "Build #$n. The spec of its issue is agreed."
	echo "The issue and its comments are in /tmp/gh, as they stood at the agreement."
	cat "$F/steps/note.txt"
} >"$T/fresh.msg"

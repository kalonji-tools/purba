#!/usr/bin/env bash
# Build the scratch HOME (frozen copy of ~/.claude + cut transcript) and the build worktree at the commit of the cut.
set -euo pipefail
S=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/9da6d0f2-eae4-4c54-bfc7-2a4752dbf2e9/scratchpad/fork
H=$S/home
SRC=/home/snregales/.claude
SLUG=-home-snregales-Projects-kalonji-tools
SID=e6d338a8-4ab6-4f2d-8323-a720a54a5848
CUT=1081 # last line kept; line 1082 is the typed "agree"
WT=/home/snregales/Projects/kalonji-tools/purba.fix-1346-a-module-hook-names-no-place
BASE=5b865184
[[ -e $H || -e $WT ]] && {
	echo "refusing: $H or $WT exists" >&2
	exit 1
}

# 1. frozen copy: the config a session loads; no transcripts, jobs, history or caches of other sessions
mkdir -p "$H/.claude/projects/$SLUG/$SID"
# .credentials.json is NOT copied here: the person copies it (04_creds.sh)
for e in CLAUDE.md settings.json plugins skills cache ponytail-modes ponytail-statusline.sh .ponytail-active; do
	cp -a "$SRC/$e" "$H/.claude/"
done
cp -a /home/snregales/.claude.json "$H/"
cp -a "$SRC/projects/$SLUG/memory" "$H/.claude/projects/$SLUG/"
cp -a "$SRC/projects/$SLUG/$SID/tool-results" "$H/.claude/projects/$SLUG/$SID/"
# plugin registries hold absolute paths into the real ~/.claude: point them at the copy
for j in "$H/.claude/plugins/installed_plugins.json" "$H/.claude/plugins/known_marketplaces.json"; do
	sed -i "s#/home/snregales/\.claude/#$H/.claude/#g" "$j"
done
grep -c "/home/snregales/.claude/" "$H/.claude/plugins/installed_plugins.json" "$H/.claude/plugins/known_marketplaces.json" || true

# 2. the cut: every line before the typed "agree"
head -n "$CUT" "$SRC/projects/$SLUG/$SID.jsonl" >"$H/.claude/projects/$SLUG/$SID.jsonl"
tail -n 1 "$H/.claude/projects/$SLUG/$SID.jsonl" | jq -c '{type, uuid, ts: .timestamp}'

# 3. the build worktree at its recorded path: main at BASE + the one uncommitted Edit, replayed
git clone -q --shared --no-checkout /home/snregales/Projects/kalonji-tools/purba "$WT"
git -C "$WT" checkout -q -b fix/1346-a-module-hook-names-no-place "$BASE"
git -C "$WT" remote set-url origin /nonexistent/probe-1377 # a fetch or push fails here
E=$(sed -n "1,${CUT}p" "$SRC/projects/$SLUG/$SID.jsonl" | jq -c 'select(.type=="assistant") | .message.content[]? | select(.type=="tool_use" and .name=="Edit" and (.input.file_path|test("kinds.bats"))) | .input')
O=$(jq -r .old_string <<<"$E") N=$(jq -r .new_string <<<"$E") \
	perl -0pi -e 'BEGIN{$o=$ENV{O}; $n=$ENV{N}} $k = s/\Q$o\E/$n/; END{ die "edit did not apply\n" unless $k }' "$WT/tests/kinds.bats"
git -C "$WT" status --short
git -C "$WT" log -1 --format='%h %s'

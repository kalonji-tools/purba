#!/usr/bin/env bash
# Build the template of one step: steps/<step>/{claude,claude.json,kt,tmp,origin.git}. usage: prep.sh STEP
set -euo pipefail
F=/home/snregales/.local/share/purba-1378-fixture
H=/home/snregales
SLUG=-home-snregales-Projects-kalonji-tools
PJ=$H/.claude/projects/$SLUG
REAL=$H/Projects/kalonji-tools/purba
s=$1
D=$F/steps/$s
# BASE=main at the cut; WT=list of dir:branch:commit; SID CUT only for a fork; AT=the cut
# shellcheck source=/dev/null
. "$D/step.env"
for x in claude claude.json kt tmp origin.git up wk; do rm -rf "${D:?}/$x"; done

# 1. ~/.claude at the cut, with the plugin versions from before 2026-12-01T13:31Z
mkdir -p "$D/claude/projects/$SLUG"
for e in CLAUDE.md settings.json skills cache ponytail-modes ponytail-statusline.sh .ponytail-active plugins; do
	cp -a "$F/src/$e" "$D/claude/"
done
P=$D/claude/plugins
jq '.plugins |= (
  (.["superpowers@superpowers-marketplace"][0] |= (.version="7.0.0" | .installPath |= sub("7\\.0\\.2$";"7.0.0")))
  | (.["mattpocock-skills@mattpocock"][0] |= (.version="1.3.1" | .installPath |= sub("1\\.3\\.2$";"1.3.1")))
  | (.["property-based-testing@trailofbits"][0] |= (.version="1.2.2" | .installPath |= sub("1\\.2\\.3$";"1.2.2")))
  | (.["worktrunk@worktrunk"][0] |= (.version="11e8035b64f1" | .installPath |= sub("00913fa6c4f5$";"11e8035b64f1"))))' \
	"$F/src/plugins/installed_plugins.json" >"$P/installed_plugins.json"
rm -f "$P"/cache/*/*/*/.orphaned_at # an orphan mark of an old version
cp -a "$D/memory" "$D/claude/projects/$SLUG/memory"
# the real ~/.claude.json, without the MCP servers of the account
jq '.mcpServers={} | .projects |= with_entries(select(.key|test("kalonji-tools$|kalonji-tools/purba")))' "$F/src/claude.json" >"$D/claude.json"

# 2. origin: every ref that stood at the cut, except the branch that the step builds
git init -q --bare "$D/origin.git"
at=$(date -d "$AT" +%s)
git -C "$REAL" for-each-ref --format='%(committerdate:unix) %(objectname) %(refname:lstrip=3)' refs/remotes/origin |
	awk -v a="$at" '$1<=a && $3!="HEAD" && $3!="main" && $3!~/^(release|bump|dependabot)/{print $2":refs/heads/"$3}' |
	grep -v -E "refs/heads/($SKIP)\$" >"$D/refs.txt" || true
git -C "$REAL" push -q "$D/origin.git" "$BASE:refs/heads/main" $(cat "$D/refs.txt")
git -C "$D/origin.git" symbolic-ref HEAD refs/heads/main

# 3. the checkouts, at their real paths
mkdir -p "$D/kt" "$D/tmp/claude-1000"
git clone -q "$D/origin.git" "$D/kt/purba"
K=$D/kt/purba
git -C "$K" remote set-url origin https://github.com/kalonji-tools/purba.git
git -C "$K" config url./tmp/origin.git.insteadOf https://github.com/kalonji-tools/purba.git
git -C "$K" config --add url./tmp/origin.git.insteadOf git@github.com:kalonji-tools/purba.git
for w in $WT; do
	IFS=: read -r dir br c <<<"$w"
	git -C "$K" fetch -q "$REAL" "$c" 2>/dev/null || git -C "$REAL" push -q "$K" "$c:refs/heads/$br"
	git -C "$K" rev-parse -q --verify "refs/heads/$br" >/dev/null || git -C "$K" branch -q --no-track "$br" "$c"
	"$F/bin/sandbox.sh" "$D" "$H/Projects/kalonji-tools/purba" git worktree add -q "$H/Projects/kalonji-tools/$dir" "$br"
done

# 4. the scratch files that stood at the cut (small files only: no build products)
for sid in $SIDS; do
	src=/tmp/claude-1000/$SLUG/$sid
	(cd / && find ".$src" -path '*/target/*' -prune -o -path '*/tasks/*' -prune -o -type f -size -5M ! -newermt "$AT" -print0) |
		(cd / && cpio -0 -pdm --quiet "$D") || true
done

# 5. a fork: the transcript cut before the person's message, its tool results, and the uncommitted edits
if [[ -n ${SID:-} ]]; then
	head -n $((CUT - 1)) "$PJ/$SID.jsonl" >"$D/claude/projects/$SLUG/$SID.jsonl"
	mkdir -p "$D/claude/projects/$SLUG/$SID"
	if [[ -d $PJ/$SID/tool-results ]]; then
		mkdir -p "$D/claude/projects/$SLUG/$SID/tool-results"
		find "$PJ/$SID/tool-results" -type f ! -newermt "$AT" -exec cp -a -t "$D/claude/projects/$SLUG/$SID/tool-results" {} +
	fi
fi
if [[ -n ${EDIT_FILE:-} ]]; then
	E=$(head -n $((CUT - 1)) "$PJ/$SID.jsonl" | jq -c --arg f "$EDIT_FILE" 'select(.type=="assistant")|.message.content[]?|select(.type=="tool_use" and .name=="Edit" and (.input.file_path|endswith($f)))|.input')
	O=$(jq -r .old_string <<<"$E") N=$(jq -r .new_string <<<"$E") \
		perl -0pi -e 'BEGIN{$o=$ENV{O}; $n=$ENV{N}} $k = s/\Q$o\E/$n/; END{ die "edit did not apply\n" unless $k }' "$D/kt/$EDIT_FILE"
fi
rm -rf "$D/up" "$D/wk" 2>/dev/null || chmod -R u+rwx "$D/wk" "$D/up" && rm -rf "$D/up" "$D/wk"
du -sh "$D" | cut -f1
cp -a "$REAL/.git/hooks/"{commit-msg,pre-commit,pre-merge-commit} "$K/.git/hooks/"
git -C "$K" config user.name snregales-agent
git -C "$K" config user.email 327430342+snregales-agent@users.noreply.github.com

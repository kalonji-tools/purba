#!/usr/bin/env bash
# Edit a trial's copy for the Graphify arm (#1370). usage: graphify.sh TRIAL_DIR
set -euo pipefail
T=$1
F=/home/snregales/.local/share/purba-1378-fixture
G=/home/snregales/.local/share/purba-1370-graphify
K=/home/snregales/Projects/kalonji-tools
mkdir -p "$T/up/.local/state/nix/profile/bin" && ln -s "$G/bin/graphify" "$T/up/.local/state/nix/profile/bin/graphify" # the zsh of a trial resets PATH; this folder stays on it
cat "$G/claude-md.md" >>"$T/claude/CLAUDE.md"
g() { jq -nc --arg c "$G/bin/graphify-guard $1" '[{type:"command",command:$c,timeout:10}]'; }
jq --argjson s "$(g search)" --argjson r "$(g read)" --argjson c "$(g compact)" \
	'.hooks={PreToolUse:[{matcher:"Bash|Grep",hooks:$s},{matcher:"Read|Glob",hooks:$r}],SessionStart:[{matcher:"compact",hooks:$c}]}' \
	"$T/claude/settings.json" >"$T/settings.new" && mv "$T/settings.new" "$T/claude/settings.json"
echo graphify-out/ >>"$T/kt/purba/.git/info/exclude"
cp "$G/post-checkout" "$T/kt/purba/.git/hooks/post-checkout"
for d in "$T"/kt/purba*; do
	"$F/bin/sandbox.sh" "$T" "$K/${d##*/}" "$G/bin/graphify" update . >"$T/graph-${d##*/}.log" 2>&1
done

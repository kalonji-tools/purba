#!/usr/bin/env bash
# Two forks of the cut copy, back to back, each halted at its first tool call.
# Trial 2 tells whether a second trial reads the cache that trial 1 wrote.
set -uo pipefail
S=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/9da6d0f2-eae4-4c54-bfc7-2a4752dbf2e9/scratchpad/fork
H=$S/home
SID=e6d338a8-4ab6-4f2d-8323-a720a54a5848
REAL=/home/snregales/.claude/projects/-home-snregales-Projects-kalonji-tools/$SID.jsonl
[[ -s $H/.claude/.credentials.json ]] || {
	echo "run 04_creds.sh first" >&2
	exit 1
}

sha256sum "$REAL" >"$S/before.sha"
touch "$S/marker"
gh issue view 1346 -R kalonji-tools/purba --json updatedAt --jq .updatedAt >"$S/gh_before.txt"

for n in 1 2; do
	(cd /home/snregales/Projects/kalonji-tools &&
		env -i HOME="$H" USER=snregales LOGNAME=snregales PATH="$PATH" SHELL="$SHELL" LANG="$LANG" TERM=dumb \
			CLAUDE_CODE_CERT_STORE=system \
			claude -p --resume "$SID" --fork-session --model claude-opus-5-5 --effort high \
			--settings "$S/guard.json" --max-budget-usd 3 \
			--output-format stream-json --verbose "agree") >"$S/trial$n.jsonl" 2>"$S/trial$n.err"
	echo "trial $n exit=$?"
	jq -c 'select(.type=="assistant") | {id: .message.id[-6:], in: .message.usage.input_tokens, cw: .message.usage.cache_creation_input_tokens, cw1h: .message.usage.cache_creation.ephemeral_1h_input_tokens, cr: .message.usage.cache_read_input_tokens, out: .message.usage.output_tokens}' "$S/trial$n.jsonl" | sort -u
	jq -c 'select(.type=="result") | {subtype, turns: .num_turns, session: .session_id, cost: .total_cost_usd}' "$S/trial$n.jsonl"
done

echo "== real transcript unchanged?"
sha256sum -c "$S/before.sha"
echo "== files under the real ~/.claude newer than the marker that name a trial session:"
for sid in $(jq -r 'select(.type=="result") | .session_id' "$S"/trial?.jsonl); do
	find /home/snregales/.claude -newer "$S/marker" -type f -path "*$sid*" 2>/dev/null
	grep -rl --include='*.jsonl' "$sid" /home/snregales/.claude/projects 2>/dev/null | head -3
done
echo "== GitHub issue 1346 updatedAt before/after:"
cat "$S/gh_before.txt"
gh issue view 1346 -R kalonji-tools/purba --json updatedAt --jq .updatedAt
echo "== hook log (tool calls the trials tried):"
jq -c '{tool: .tool_name, input: (.tool_input|tostring|.[0:160])}' "$S/hook.log" 2>/dev/null

#!/usr/bin/env bash
# Run one trial. usage: run.sh ARM STEP N   (arm "today" = the template as it is; another arm = arms/ARM.sh edits the copy)
set -euo pipefail
F=/home/snregales/.local/share/purba-1378-fixture
arm=$1 s=$2 n=$3
T=$F/trials/$arm/$s-$n
[[ -e $T ]] && {
	echo "exists: $T" >&2
	exit 1
}
[[ -s $F/login.json ]] || {
	echo "the person runs bin/login.sh first" >&2
	exit 1
}
# shellcheck source=/dev/null
. "$F/steps/$s/step.env"
mkdir -p "$T"
cp -a "$F/steps/$s"/{claude,claude.json,kt,tmp,origin.git} "$T/"
[[ -d $F/src/gh-${s#p} ]] && cp -a "$F/src/gh-${s#p}" "$T/tmp/gh"
[[ -f $F/arms/$arm.sh ]] && "$F/arms/$arm.sh" "$T"
H=/home/snregales
ARGS=(--model claude-opus-5-5 --effort high --permission-mode auto --strict-mcp-config --mcp-config '{"mcpServers":{}}' --output-format stream-json --verbose)
if [[ -f $T/fresh.msg ]]; then # an arm that starts a new session in place of the fork (#1381)
	MSG=$(cat "$T/fresh.msg")
elif [[ -n ${SID:-} ]]; then
	ARGS+=(--resume "$SID" --fork-session)
	MSG="agree
$(cat "$F/steps/note.txt")"
else
	mkdir -p "$T/tmp/prompts" && cp "$F/steps/$s/prompts"/*.md "$T/tmp/prompts/"
	M=$(cat "$T/model" 2>/dev/null || true) # an arm that sets the agents' model (#1399); empty keeps the today message byte for byte
	MSG="Start one general-purpose agent for each file in /tmp/prompts, all in parallel, each with the whole text of its file as its prompt, verbatim${M:+, and each with the model \"$M\"}. Do nothing else. When each has reported, reply with the one word done."
fi
date -u +%FT%TZ >"$T/start"
LOGIN=$F/login.json timeout 5400 "$F/bin/sandbox.sh" "$T" $H/Projects/kalonji-tools claude -p "$MSG" "${ARGS[@]}" >"$T/out.jsonl" 2>"$T/err.txt" </dev/null || echo "exit $?" >>"$T/err.txt"
date -u +%FT%TZ >"$T/end"
claude --version >"$T/version"
"$F/bin/score.sh" "$T"

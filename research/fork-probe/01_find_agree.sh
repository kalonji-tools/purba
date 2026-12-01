#!/usr/bin/env bash
# List typed "agree" prompts in recent main sessions, with the usage of the next response.
set -euo pipefail
since="${1:-2026-11-26}"
for f in "$HOME"/.claude/projects/*kalonji-tools*/*.jsonl; do
	[[ $(date -r "$f" +%F) < "$since" ]] && continue
	jq -c --arg f "$f" '
    select(.type=="user" and (.isSidechain|not) and (.message.content|type)=="string")
    | select(.message.content|test("^\\s*agree"; "i"))
    | {f:$f, uuid, ts:.timestamp, cwd, branch:.gitBranch, ver:.version, text:(.message.content[0:60])}
  ' "$f" 2>/dev/null || true
done

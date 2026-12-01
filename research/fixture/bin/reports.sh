#!/usr/bin/env bash
# Write the reports of a post pass trial's agents to TRIAL/report.md
T=$1
for f in "$T"/claude/projects/*/*/subagents/*.jsonl; do
	echo "# $(jq -r .description "${f%.jsonl}.meta.json")"
	jq -rs '([.[]|select(.type=="assistant")|.message.content[]?|select(.type=="tool_use" and .name=="SubagentHandback")|.input.message]|last) // ([.[]|select(.type=="assistant")|.message.content[]?|select(.type=="text")|.text]|last) // "(no report)"' "$f"
	echo
done >"$T/report.md"
wc -c "$T/report.md"

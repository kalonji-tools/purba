#!/usr/bin/env bash
# Map each subagent transcript to its agentType (from the sibling .meta.json).
set -euo pipefail
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/3661cb7d-c3aa-4034-80f1-4925248f8051/scratchpad/token-audit/data
cd /home/snregales/.claude/projects
find . -path '*/subagents/*.meta.json' -print0 |
	xargs -0 -n 100 jq -c '{f: (input_filename | sub("\\.meta\\.json$"; ".jsonl")), type: .agentType, depth: .spawnDepth}' \
		>"$D/agent_meta.jsonl"
wc -l <"$D/agent_meta.jsonl"

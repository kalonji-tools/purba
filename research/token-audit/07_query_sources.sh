#!/usr/bin/env bash
# Count api-request records by querySource in the window. These lines carry no usage,
# so they only show which kinds of API calls exist beyond the recorded assistant responses.
set -euo pipefail
OUT=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/3661cb7d-c3aa-4034-80f1-4925248f8051/scratchpad/token-audit/data
cd /home/snregales/.claude/projects
xargs -0 -n 50 jq -r 'select(.type=="api-request" and .timestamp >= "2026-10-01" and .timestamp < "2026-12-02") | .querySource // "-"' \
	<"$OUT/files.list0" | sort | uniq -c | sort -rn | tee "$OUT/query_sources.txt"

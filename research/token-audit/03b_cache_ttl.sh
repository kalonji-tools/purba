#!/usr/bin/env bash
# Share of cache_creation written with 1h vs 5m TTL (raw lines, not deduped: a ratio only).
set -euo pipefail
OUT=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/3661cb7d-c3aa-4034-80f1-4925248f8051/scratchpad/token-audit/data
cd /home/snregales/.claude/projects
xargs -0 -n 50 jq -r 'select(.type=="assistant" and .message.usage.cache_creation != null)
  | .message.usage.cache_creation | [(.ephemeral_1h_input_tokens // 0), (.ephemeral_5m_input_tokens // 0)] | @tsv' \
	<"$OUT/files.list0" | awk '{h+=$1; m+=$2} END{printf "cc_1h=%d cc_5m=%d share_1h=%.4f\n", h, m, h/(h+m)}' | tee "$OUT/cache_ttl.txt"

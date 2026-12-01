#!/usr/bin/env bash
# Verify the dedupe rule: repeated lines of one message.id differ ONLY in output_tokens,
# and measure how much a naive (non-deduped) sum would overcount in the window.
set -euo pipefail
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/3661cb7d-c3aa-4034-80f1-4925248f8051/scratchpad/token-audit/data
U="$D/usage.jsonl"
W='select(.model != "<synthetic>" and .ts >= "2026-10-01" and .ts < "2026-12-02")'
echo "raw lines in window: $(jq -c "$W" "$U" | wc -l)"
echo "ids whose repeats differ in in/cc/cr (should be 0): $(jq -r "$W"' | [.id,.i,.cc,.cr] | @tsv' "$U" | sort -u | cut -f1 | uniq -d | wc -l)"
echo "ids whose repeats differ in output_tokens: $(jq -r "$W"' | [.id,.o] | @tsv' "$U" | sort -u | cut -f1 | uniq -d | wc -l)"
raw=$(jq -n "[inputs | $W | .i + .cc + .cr + .o] | add" "$U")
deduped=$(jq -n '[inputs | .tot] | add' "$D/dedup.jsonl")
echo "naive sum: $raw  deduped sum: $deduped  overcount factor: $(jq -n "$raw / $deduped * 100 | round / 100")"

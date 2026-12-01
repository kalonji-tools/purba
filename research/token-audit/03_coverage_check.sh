#!/usr/bin/env bash
# Why does data start at 10-25? Retention setting, per-day line coverage, cross-file id repeats.
set -euo pipefail
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/3661cb7d-c3aa-4034-80f1-4925248f8051/scratchpad/token-audit/data
U="$D/usage.jsonl"
echo "--- cleanupPeriodDays in settings files:"
for s in /home/snregales/.claude/settings.json /home/snregales/.claude/settings.local.json; do
	[ -f "$s" ] && echo "$s: $(jq -c '.cleanupPeriodDays // "unset (default 30)"' "$s")"
done
echo "--- oldest file mtimes (main session files):"
find /home/snregales/.claude/projects -maxdepth 2 -name '*.jsonl' -printf '%TY-%Tm-%Td\n' | sort | uniq -c | head -5
echo "--- distinct assistant ids per day (first 12 days of data):"
jq -r '[.id, .ts[0:10]] | @tsv' "$U" | sort -u | cut -f2 | sort | uniq -c | head -12
echo "--- cross-file repeated ids: file-kind pairs"
jq -r '[.id, (if (.f|test("/subagents/")) then "sub" else "main" end), .f] | @tsv' "$U" | sort -u |
	awk -F'\t' '{k[$1]=k[$1] $2 ","; n[$1]++} END{for(i in n) if(n[i]>1) print k[i]}' | sort | uniq -c
echo "--- cross-file repeated ids: are the main files sessions with the same first prompt (resume)?"
jq -r '[.id, .f] | @tsv' "$U" | sort -u | awk -F'\t' '{f[$1]=f[$1] " " $2; n[$1]++} END{for(i in n) if(n[i]>1) print f[i]}' |
	sort | uniq -c | sort -rn | head -5 | sed -E 's#/home/snregales/.claude/projects/##g; s#\./##g'

#!/usr/bin/env bash
# Survey: (1) command names on user lines with and without origin.kind=human;
# (2) per day: count of human-origin lines vs plain no-origin lines (does origin exist across the window?).
set -euo pipefail
cd /home/snregales/.claude/projects
find ./-home-snregales-Projects-kalonji-tools/ -maxdepth 1 -name '*.jsonl' -newermt 2026-10-20 -print0 |
	xargs -0 -n 50 jq -r '
  select(.type=="user" and (.isSidechain // false | not) and (.isMeta // false | not))
  | (.message.content) as $c
  | (if ($c|type)=="string" then $c
     elif ($c|type)=="array" then ([$c[] | select(.type=="text") | .text] | join(" "))
     else "" end) as $t
  | select($t | length > 0)
  | ((.origin.kind // "-")) as $o
  | ($t | capture("<command-name>(?<c>[^<]+)</command-name>").c // "") as $cmd
  | [$o, .timestamp[0:10], $cmd] | @tsv' >/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/b6aefa1e-4183-441f-a620-3e3ae0ac0373/scratchpad/step-kinds/survey_origin.tsv
F=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/b6aefa1e-4183-441f-a620-3e3ae0ac0373/scratchpad/step-kinds/survey_origin.tsv
echo "== command names by origin"
awk -F'\t' '$3!=""{print $1"\t"$3}' "$F" | sort | uniq -c | sort -rn | head -30
echo "== per day: origin kind counts"
awk -F'\t' '{n[$2"\t"$1]++} END{for (k in n) print k"\t"n[k]}' "$F" | sort | head -80

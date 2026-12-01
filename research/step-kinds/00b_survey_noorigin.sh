#!/usr/bin/env bash
# Survey: samples of non-meta user text lines WITHOUT origin, and command lines, to settle the real-prompt rule.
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
  | select(.origin == null or ($t | startswith("<command")))
  | [ (.origin // "-" | tostring | .[0:16]), .timestamp[0:10], ($t | gsub("\\s+"; " ") | .[0:110]) ] | @tsv' |
	awk -F'\t' '{k=$1 substr($3,1,14); n[k]++; if (n[k]<=4) print}' | head -60

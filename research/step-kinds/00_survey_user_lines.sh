#!/usr/bin/env bash
# Survey: what kinds of user-type lines with text exist in main session files (prefix + flags).
set -euo pipefail
cd /home/snregales/.claude/projects
find ./-home-snregales-Projects-kalonji-tools/ -maxdepth 1 -name '*.jsonl' -newermt 2026-10-20 -print0 |
	xargs -0 -n 50 jq -r '
  select(.type=="user" and (.isSidechain // false | not))
  | (.message.content) as $c
  | (if ($c|type)=="string" then $c
     elif ($c|type)=="array" then ([$c[] | select(.type=="text") | .text] | join(" "))
     else "" end) as $t
  | select($t | length > 0)
  | [ (.isMeta // false), (.isCompactSummary // false), (.origin // "-" | tostring | .[0:20]),
      ($t | gsub("\\s+"; " ") | .[0:28]) ] | @tsv' |
	awk -F'\t' '{p=$4; if (p ~ /^</) {sub(/>.*/, ">", p)} else {p="(plain)"}; print $1"\t"$2"\t"$3"\t"p}' |
	sort | uniq -c | sort -rn | head -40

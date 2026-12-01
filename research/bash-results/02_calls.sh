#!/usr/bin/env bash
# Join each tool_use to its tool_result in the same transcript file, inside the window of the audit:
# result ts from 2026-10-01 to 2026-12-01T11:30:05.198Z, the last result the audit extracted.
#   calls.jsonl  one row per Bash call per file (a resumed session copies a call into a 2nd file)
#   tools.jsonl  one row per tool result of any tool, deduped on tool_use_id
#   firsts.jsonl the first line of each response (message id) in each file
set -euo pipefail
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/3661cb7d-c3aa-4034-80f1-4925248f8051/scratchpad/bash-results/data
L="$(dirname "$0")"
jq -c 'select(.k=="r" and .ts >= "2026-10-01" and .ts <= "2026-12-01T11:30:05.198Z")' "$D/raw.jsonl" >"$D/results.jsonl"

jq -nc --slurpfile R "$D/results.jsonl" '
  ($R | map({key: (.f + "|" + .tid), value: .}) | from_entries) as $res
  | inputs | select(.k=="u") | . as $u | $res[.f + "|" + .id] as $r | select($r != null)
  | {f, ln, mid, id, name, c, cl, gc, bg,
     ts: $r.ts, n: $r.n, img: $r.img, err: $r.err, ek: $r.ek, prek: $r.prek, pers: $r.pers}
' "$D/raw.jsonl" >"$D/joined.jsonl"

jq -c -L "$L" 'include "lib"; select(.name=="Bash")
  | (.c // "" | strip) as $s | del(.c) + {s: $s[0:200], kind: ($s | kind), showpath: ($s | showpath)}' \
	"$D/joined.jsonl" >"$D/calls.jsonl"

# one row per tool_use_id: keep the earliest [ts, f], as the audit does for responses
jq -nc '[inputs] | group_by(.id)[] | min_by([.ts, .f]) | if .name == "Bash" then del(.c) else . end' \
	"$D/joined.jsonl" >"$D/tools.jsonl"

jq -nc '[inputs | select(.k=="a")] | group_by([.f, .mid])[] | min_by(.ln) | {f, ln, mid}' \
	"$D/raw.jsonl" >"$D/firsts.jsonl"

echo "results in window: $(wc -l <"$D/results.jsonl")  joined: $(wc -l <"$D/joined.jsonl")  tools (deduped): $(wc -l <"$D/tools.jsonl")"
echo "bash calls (per file): $(wc -l <"$D/calls.jsonl")  responses (per file): $(wc -l <"$D/firsts.jsonl")"

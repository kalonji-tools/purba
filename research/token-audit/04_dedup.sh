#!/usr/bin/env bash
# Dedupe usage on message.id: repeated lines share input/cache fields but carry a partial
# output_tokens on the streaming line, so keep the MAX of each field. Keep the earliest ts,
# and the file of that earliest line (resumed sessions copy lines into a 2nd file).
# Window: 2026-10-01 <= ts < 2026-12-02. Drops model "<synthetic>".
set -euo pipefail
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/3661cb7d-c3aa-4034-80f1-4925248f8051/scratchpad/token-audit/data
jq -c 'select(.model != "<synthetic>" and .ts >= "2026-10-01" and .ts < "2026-12-02")' "$D/usage.jsonl" |
	jq -nc '
  reduce inputs as $r ({};
    .[$r.id] |= (if . == null then $r
      else . as $a
        | (if [$r.ts, $r.f] < [$a.ts, $a.f] then $r else $a end)
        + {i: ([$a.i,$r.i]|max), cc: ([$a.cc,$r.cc]|max), cr: ([$a.cr,$r.cr]|max), o: ([$a.o,$r.o]|max),
           c1h: ([$a.c1h,$r.c1h]|max), c5m: ([$a.c5m,$r.c5m]|max)}
      end))
  | .[]
  | (.f | ltrimstr("./") | split("/")) as $p
  | def week: .[0:10] | strptime("%Y-%m-%d") | mktime | (. / 86400 | floor) as $d
              | (($d - (($d + 3) % 7)) * 86400) | strftime("%Y-%m-%d");
  {id, ts, f, model, i, cc, cr, o, c1h, c5m,
   tot: (.i + .cc + .cr + .o),
   # price-weighted, in input-token equivalents: in x1, 1h write x2, 5m write x1.25, read x0.1, out x5
   w: (.i + 2 * .c1h + 1.25 * .c5m + 0.1 * .cr + 5 * .o),
   kind: (if (.f | test("/subagents/")) then "sub" else "main" end),
   proj: $p[0], sid: ($p[1] | rtrimstr(".jsonl")),
   day: .ts[0:10], week: (.ts | week)}
' >"$D/dedup.jsonl"
echo "deduped responses in window: $(wc -l <"$D/dedup.jsonl")"
# self-check: no id appears twice
test "$(jq -r .id "$D/dedup.jsonl" | sort | uniq -d | wc -l)" -eq 0 && echo "check: ids unique OK"

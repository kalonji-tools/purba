#!/usr/bin/env bash
# One response, one count: keep the MAX of each usage field per message.id; owner = file of the earliest (ts, f).
# Window 2026-10-25 <= ts < 2026-12-02. Drops model "<synthetic>".
# Price w: in x1, 5m write x1.25, 1h write x2, cache read x0.05, out x5. When the split is absent, cc counts as 5m.
# w10 = same with cache read x0.1 (the audit's weight), only to compare with the audit's totals.
set -euo pipefail
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/b6aefa1e-4183-441f-a620-3e3ae0ac0373/scratchpad/step-kinds/data
jq -c 'select(.model != "<synthetic>" and .ts >= "2026-10-25" and .ts < "2026-12-02")' "$D/usage.jsonl" |
	jq -nc '
  reduce inputs as $r ({};
    .[$r.id] |= (if . == null then $r
      else . as $a
        | (if [$r.ts, $r.f] < [$a.ts, $a.f] then $r else $a end)
        + {i: ([$a.i,$r.i]|max), cc: ([$a.cc,$r.cc]|max), cr: ([$a.cr,$r.cr]|max), o: ([$a.o,$r.o]|max),
           c1h: ([$a.c1h,$r.c1h]|max), c5m: ([$a.c5m,$r.c5m]|max)}
      end))
  | .[]
  | (if (.c5m + .c1h) == 0 then .cc else .c5m end) as $c5
  | {id, ts, f,
     w: (.i + 1.25 * $c5 + 2 * .c1h + 0.05 * .cr + 5 * .o),
     w10: (.i + 1.25 * $c5 + 2 * .c1h + 0.1 * .cr + 5 * .o),
     sub: (.f | test("/subagents/")), kal: (.f | test("kalonji-tools")),
     sid: (.f | ltrimstr("./") | split("/")[1] | rtrimstr(".jsonl"))}
' >"$D/dedup.jsonl"
echo "deduped responses in window: $(wc -l <"$D/dedup.jsonl")"
test "$(jq -r .id "$D/dedup.jsonl" | sort | uniq -d | wc -l)" -eq 0 && echo "check: ids unique OK"

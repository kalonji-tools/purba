#!/usr/bin/env bash
# Check round undercount: segments NOT classed round whose last text-bearing response contains a looser
# question marker (Q1 in any form, ★, or "Round N"), split by the class they got instead.
set -euo pipefail
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/b6aefa1e-4183-441f-a620-3e3ae0ac0373/scratchpad/step-kinds/data
cd /home/snregales/.claude/projects
tr '\0' '\n' <"$D/files.list0" | grep 'kalonji-tools' | grep -v '/subagents/' | tr '\n' '\0' |
	xargs -0 -n 50 jq -c '
  select(.type=="assistant" and .message.id != null)
  | ([.message.content // [] | if type=="array" then .[] else empty end | select(.type=="text") | .text] | join(" ")) as $t
  | select($t | test("Q1|★|\\bRound [0-9]"))
  | {key: .message.id, value: true}
' | jq -s 'from_entries' >"$D/loose_q.json"
jq -nc --slurpfile L "$D/loose_q.json" --slurpfile O "$D/owner.jsonl" '
  ($O | from_entries) as $own | $L[0] as $lq
  | foreach inputs as $e ({f: null, n: 0, out: null};
      (if $e.f != .f then {f: $e.f, n: 0} else . end)
      | if $e.k == "p" then .n += 1 else . end | .out = ($e + {seg: .n}); .out)
  | select(.k == "a" and .hastxt and ($own[.id].f == .f)) | {f, seg, lq: ($lq[.id] // false)}
' <"$D/events.jsonl" |
	jq -sr --slurpfile S "$D/segments.jsonl" '
  (group_by([.f, .seg]) | map({key: "\(.[0].f)#\(.[0].seg)", value: (last.lq)}) | from_entries) as $k
  | $S | map(select(.nresp > 0 and .cls != "round" and ($k["\(.f)#\(.seg)"] // false)))
  | group_by(.cls)[] | "\(.[0].cls): \(length) segs, \(map(.w) | add / 1e6 * 10 | round / 10)M end on a loose question marker (Q1|★|Round N) but no ❓/**Q1**"'

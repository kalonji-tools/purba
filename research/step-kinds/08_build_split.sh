#!/usr/bin/env bash
# Split build segments by what they edited in a purba checkout: code (any non-.md file), .md only, or no edit.
set -euo pipefail
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/b6aefa1e-4183-441f-a620-3e3ae0ac0373/scratchpad/step-kinds/data
LIB='
def sig2M: if . < 10 then 0 else (. as $x | ($x | log10 | floor) as $e | pow(10; $e - 1) as $s | ($x / $s | round) * $s / 1e6) end;
def pct(p): sort | .[((p * length) | ceil) - 1];
'
cd /home/snregales/.claude/projects
tr '\0' '\n' <"$D/files.list0" | grep 'kalonji-tools' | grep -v '/subagents/' | tr '\n' '\0' |
	xargs -0 -n 50 jq -c '
  select(.type=="assistant") | .message.content // [] | if type=="array" then .[] else empty end
  | select(.type=="tool_use" and (.name | test("^(Edit|Write|MultiEdit|NotebookEdit)$")))
  | (.input.file_path // .input.notebook_path // "" | tostring) as $p
  | select($p | test("^/home/snregales/Projects/kalonji-tools/purba"))
  | {key: .id, value: (if ($p | test("\\.md$")) then "md" else "code" end)}
' | jq -s 'from_entries' >"$D/edit_kind.json"
TOT=$(jq -s 'map(select(.kal)) | map(.w) | add' "$D/dedup.jsonl")
jq -nc --slurpfile E "$D/edit_kind.json" --slurpfile O "$D/owner.jsonl" '
  ($O | from_entries) as $own | $E[0] as $ek
  | foreach inputs as $e ({f: null, n: 0, out: null};
      (if $e.f != .f then {f: $e.f, n: 0} else . end)
      | if $e.k == "p" then .n += 1 else . end | .out = ($e + {seg: .n}); .out)
  | select(.k == "a" and ($own[.id].f == .f)) | {f, seg, k: [.tools[] | $ek[.tid] // empty]}
' <"$D/events.jsonl" |
	jq -sr --slurpfile S "$D/segments.jsonl" --argjson T "$TOT" "$LIB"'
  (group_by([.f, .seg]) | map({key: "\(.[0].f)#\(.[0].seg)", value: (map(.k[]) | unique)}) | from_entries) as $k
  | $S | map(select(.cls == "build" and .nresp > 0)
      | ($k["\(.f)#\(.seg)"] // []) as $e
      | . + {lab: (if ($e | index("code")) then "build: edits code (non-.md)" elif ($e | index("md")) then "build: edits .md only" else "build: no purba edit (commit/test/lint only)" end)})
  | group_by(.lab)[]
  | [.[0].lab, length, (map(.w) | pct(0.5) | sig2M), (map(.w) | pct(0.9) | sig2M), (map(.w) | add / 1e6 * 10 | round / 10), (map(.w) | add / $T * 1000 | round / 10)] | @tsv
' | (
	echo -e "sub-class\tn\tmedM\tp90M\tsumM\t%total"
	cat
) | column -t -s $'\t' | tee "$D/../out_build_split.txt"

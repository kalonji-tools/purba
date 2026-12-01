#!/usr/bin/env bash
# Table A: kalonji-tools subagents by kind (from .meta.json agentType + description), price per subagent file.
set -euo pipefail
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/b6aefa1e-4183-441f-a620-3e3ae0ac0373/scratchpad/step-kinds/data
LIB='
def M: (. / 1e6 * 100 | round / 100);
# 2 significant digits of a raw token count (>= 10), then shown in M; integer math avoids float noise
def sig2M: if . < 10 then 0 else (. as $x | ($x | log10 | floor) as $e | pow(10; $e - 1) as $s | ($x / $s | round) * $s / 1e6) end;
def pct(p): sort | .[((p * length) | ceil) - 1];   # nearest-rank percentile
def kind: (.desc | ascii_downcase) as $d | (.type // "") as $t
  | if .type == null then "other (no meta)"
    elif ($d | test("^(blind )?port\\b|^implement\\b|^build\\b|^prototype\\b|^p-[a-z] |^(re-)?probe\\b|^rewrite\\b|^draft\\b|^update\\b")) then "build/implement"
    elif ($d | test("post.?pass|^(second |re-)?pass\\b|judge")) then "review: post pass"
    elif ($d | test("critique|review")) then "review: critique"
    elif ($d | test("rater\\b|rating|blind reader")) then "review: rater"
    elif ($d | test("^audit\\b|^sweep\\b|bias scan|red-team|fresh check|mutation (run|check)|micro design-pattern pass")) then "review: audit"
    elif ($t | test("web-fetch|claude-code-guide")) or ($d | test("research|survey|verify|summari[sz]e|^fetch|gather|docs|evidence|mechanism|codeberg|^check\\b|how to|^compare|^measure|^count|^r[0-9]+ |^q[0-9]+ |^vet\\b|benefit|facts")) then "research"
    elif ($t == "Explore") or ($d | test("explore|^walk|search|^find|^map\\b|inventory|investigate|micro patterns|locate")) then "explore/search"
    elif ($d | test("implement|port|prototype|probe|build|fix|rewrite|draft|apply|write|add|create")) then "build/implement"
    else "other" end;
'
jq -nc --slurpfile A "$D/agent_meta.jsonl" "$LIB"'
  ($A | map({key: .f, value: .}) | from_entries) as $am
  | [inputs | select(.kal and .sub)] | group_by(.f)[]
  | ($am[.[0].f] // {type: null, desc: ""}) as $m
  | {f: .[0].f, sid: .[0].sid, w: (map(.w) | add), n: length, type: $m.type, desc: $m.desc, kind: ($m | kind)}
' <"$D/dedup.jsonl" >"$D/subagents.jsonl"

TOT=$(jq -s 'map(select(.kal)) | map(.w) | add' "$D/dedup.jsonl")
{
	echo "== A. kalonji-tools subagents by kind. price = w (in x1, 5m x1.25, 1h x2, read x0.05, out x5); share of ALL kalonji price ($(jq -n "$TOT/1e6|round")M)"
	jq -sr --argjson T "$TOT" "$LIB"'
    (group_by(.kind) | map({k: .[0].kind, n: length, med: (map(.w) | pct(0.5)), p90: (map(.w) | pct(0.9)), s: (map(.w) | add)}) | sort_by(-.s))
    + [{k: "ALL subagents", n: length, med: (map(.w) | pct(0.5)), p90: (map(.w) | pct(0.9)), s: (map(.w) | add)}]
    | .[] | [.k, .n, (.med | sig2M), (.p90 | sig2M), (.s | M), (.s / $T * 100 * 10 | round / 10)] | @tsv
  ' "$D/subagents.jsonl" | (
		echo -e "kind\tn\tmedM\tp90M\tsumM\t%total"
		cat
	) | column -t -s $'\t'
	echo
	echo "== A2. sample descriptions per kind (5 each, most expensive first)"
	jq -sr 'group_by(.kind)[] | sort_by(-.w) | .[0:5][] | [.kind, .type, (.w/1e6*10|round/10), .desc] | @tsv' "$D/subagents.jsonl"
	echo
	echo "== A3. 'other' bucket, all descriptions"
	jq -r 'select(.kind | startswith("other")) | [.type, .desc, (.w/1e6*10|round/10)] | @tsv' "$D/subagents.jsonl"
} | tee "$D/../out_A.txt"

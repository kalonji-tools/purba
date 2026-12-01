#!/usr/bin/env bash
# Table B (segments by class), line C (build stretches), flag breakdown and sample prompts.
set -euo pipefail
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/b6aefa1e-4183-441f-a620-3e3ae0ac0373/scratchpad/step-kinds/data
LIB='
def M: (. / 1e6 * 10 | round / 10);
def sig2M: if . < 10 then 0 else (. as $x | ($x | log10 | floor) as $e | pow(10; $e - 1) as $s | ($x / $s | round) * $s / 1e6) end;
def pct(p): sort | .[((p * length) | ceil) - 1];   # nearest-rank percentile
def row($k; $T): [$k, length, (map(.w) | pct(0.5) | sig2M), (map(.w) | pct(0.9) | sig2M), (map(.w) | add | M),
   (map(.w) | add / $T * 1000 | round / 10),
   (map(.w + .wsub) | pct(0.5) | sig2M), (map(.w + .wsub) | add | M), (map(.w + .wsub) | add / $T * 1000 | round / 10)];
'
TOT=$(jq -s 'map(select(.kal)) | map(.w) | add' "$D/dedup.jsonl")
{
	echo "== B. main-session segments (responses from one real prompt to the next), nresp>0. share = of ALL kalonji price ($(jq -n "$TOT/1e6|round")M)"
	echo "   +sub = the segment plus the subagents its Agent calls spawned (depth 2 rolled up)"
	jq -sr --argjson T "$TOT" "$LIB"'
    map(select(.nresp > 0)) | (group_by(.cls) | sort_by(-(map(.w) | add)) | map(row(.[0].cls; $T))) + [row("ALL"; $T)] | .[] | @tsv
  ' "$D/segments.jsonl" | (
		echo -e "class\tn\tmedM\tp90M\tsumM\t%total\tmedM+sub\tsumM+sub\t%total+sub"
		cat
	) | column -t -s $'\t'
	echo
	echo "== C. build stretches: consecutive build segments in one session file, broken by a non-empty non-build segment or a /clear"
	jq -sr "$LIB"'
    group_by(.f) | map(sort_by(.seg)
      | reduce .[] as $s ({cur: null, out: []};
          if $s.cls == "build" and $s.nresp > 0 then
            (if .cur == null then .cur = {w: 0, wsub: 0, segs: 0} else . end)
            | .cur.w += $s.w | .cur.wsub += $s.wsub | .cur.segs += 1
          elif ($s.nresp > 0 or $s.clear) and .cur != null then .out += [.cur] | .cur = null
          else . end)
      | .out + (if .cur then [.cur] else [] end)) | add
    | "stretches=\(length)  segs/stretch med=\(map(.segs) | pct(0.5)) p90=\(map(.segs) | pct(0.9))  medM=\(map(.w) | pct(0.5) | sig2M)  p90M=\(map(.w) | pct(0.9) | sig2M)  sumM=\(map(.w) | add | M)  |  +sub: medM=\(map(.w + .wsub) | pct(0.5) | sig2M)  p90M=\(map(.w + .wsub) | pct(0.9) | sig2M)"
  ' "$D/segments.jsonl"
	echo
	echo "== flags behind each class (bd=build Bash, be=Edit/Write in purba, bs=build cmd only inside a Written .sh, wd=gh write Bash, ws=gh write only inside a Written .sh)"
	jq -r 'select(.nresp > 0 and (.cls == "build" or .cls == "write-up"))
    | [.cls, (if .cls == "build" then ([(if .bd then "bd" else empty end), (if .be then "be" else empty end), (if .bs then "bs" else empty end)] | join("+"))
              else ([(if .wd then "wd" else empty end), (if .ws then "ws" else empty end)] | join("+")) end)] | @tsv' "$D/segments.jsonl" |
		sort | uniq -c | sort -k2,2 -k1,1rn
	echo
	echo "== samples: 3 segment first-prompts per class (at the 25/50/75% points by time)"
	jq -sr 'map(select(.nresp > 0)) | group_by(.cls)[] | sort_by(.ts) | length as $n | . as $g
    | [0.25, 0.5, 0.75][] | $g[(. * $n | floor)]
    | "[\(.cls)] \(.ts[0:10]) w=\(.w/1e6*10|round/10)M flags=\([(if .bd then "bd" else empty end),(if .be then "be" else empty end),(if .bs then "bs" else empty end),(if .wd then "wd" else empty end),(if .ws then "ws" else empty end),(if .q then "q" else empty end)] | join(","))\n    prompt: \(.prompt[0:110])\n    last:   \(.last[0:80])"' "$D/segments.jsonl"
} | tee "$D/../out_B.txt"

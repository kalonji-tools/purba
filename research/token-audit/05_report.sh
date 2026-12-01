#!/usr/bin/env bash
# Build the 5 report tables from data/dedup.jsonl, prompts.jsonl, agent_meta.jsonl, tools.jsonl.
# All token figures are deduped (one usage per message.id). M = millions.
set -euo pipefail
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/3661cb7d-c3aa-4034-80f1-4925248f8051/scratchpad/token-audit/data
R=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/3661cb7d-c3aa-4034-80f1-4925248f8051/scratchpad/token-audit/report
mkdir -p "$R"
LIB='
def M: (. / 1e6 * 10 | round / 10);
def K: (. / 1e3 | round);
def pct(p): sort | .[((p * length) | ceil) - 1];   # nearest-rank percentile
def med: pct(0.5);
def kindof: if .cmd then .cmd
  elif .label == "(no real prompt)" then "(no real prompt)"
  elif (.label | test("next|pick ?up|unmapped"; "i")) then "plain: next/pickup issue"
  elif (.label | test("^\\s*[0-9]+\\s*$")) then "plain: bare issue number"
  else "plain: other" end;
'

# ---------- per-session table (used by 2, 4, 5) ----------
jq -nc --slurpfile P "$D/prompts.jsonl" "$LIB"'
  ($P | map({key: (.f | ltrimstr("./") | split("/")[1] | rtrimstr(".jsonl")), value: .}) | from_entries) as $pm
  | [inputs] | group_by(.sid)[]
  | . as $g | ($pm[$g[0].sid] // {label: "(main file absent)", cmd: null}) as $p
  | {sid: $g[0].sid, proj: ($g[0].proj | sub("^-home-snregales-Projects-"; "") | .[0:30]),
     date: ([$g[].day] | min),
     turns: ([$g[] | select(.kind=="main")] | length),
     sub_resp: ([$g[] | select(.kind=="sub")] | length),
     subagents: ([$g[] | select(.kind=="sub") | .f] | unique | length),
     i: ([$g[].i] | add), cc: ([$g[].cc] | add), cr: ([$g[].cr] | add), o: ([$g[].o] | add),
     tot: ([$g[].tot] | add), w: ([$g[].w] | add),
     sub_tot: ([$g[] | select(.kind=="sub") | .tot] | add // 0),
     kind: ($p | kindof), label: $p.label}
' <"$D/dedup.jsonl" >"$D/sessions.jsonl"

{
	echo "== 1a. Weekly totals (Mon-start weeks). tot=in+cc+cr+out. w=price-weighted input-equivalents"
	jq -nr "$LIB"'
  [inputs] | group_by(.week)[]
  | . as $g
  | ([$g[].day] | unique | length) as $days
  | ([$g[] | select(.kind=="main") | .sid] | unique | length) as $sess
  | ([$g[].tot] | add) as $tot
  | [ $g[0].week, $days, $sess,
      ([$g[] | select(.kind=="main") | .tot] | add // 0 | M),
      ([$g[] | select(.kind=="sub") | .tot] | add // 0 | M),
      ([$g[].i] | add | M), ([$g[].cc] | add | M), ([$g[].cr] | add | M), ([$g[].o] | add | M),
      ($tot | M), (($tot / $days) | M), (($tot / ([$sess,1]|max)) | M),
      ((([$g[].cr] | add) / $tot * 100) | round),
      (([$g[].w] | add) | M), ((([$g[].w] | add) / $days) | M),
      (($g | length) / $days | round),
      (([$g[] | .i + .cc + .cr] | add) / ($g | length) | K) ]
  | @tsv
' <"$D/dedup.jsonl" | (
		echo -e "week\tdays\tsess\tmainM\tsubM\tinM\tccM\tcrM\toutM\ttotM\ttotM/day\ttotM/sess\tcr%\twM\twM/day\tresp/day\tctxK/resp"
		cat
	) | column -t
	echo
	echo "== 1b. Weekly share of price-weighted cost by field (%), all sessions"
	jq -nr '
  [inputs] | group_by(.week)[] | . as $g | ([$g[].w] | add) as $w
  | [$g[0].week,
     (([$g[].i] | add) / $w * 100 | round),
     ((([$g[].c1h] | add) * 2 + ([$g[].c5m] | add) * 1.25) / $w * 100 | round),
     (([$g[].cr] | add) * 0.1 / $w * 100 | round),
     (([$g[].o] | add) * 5 / $w * 100 | round),
     (([$g[] | select(.kind=="sub") | .w] | add // 0) / $w * 100 | round)]
  | @tsv
' <"$D/dedup.jsonl" | (
		echo -e "week\tin%\tcc%\tcr%\tout%\tsub%ofW"
		cat
	) | column -t
	echo
	echo "== 1c. Weekly total tokens (M) by model"
	jq -nr "$LIB"'
  [inputs] | (map(.model) | unique) as $models
  | ($models | join("\t")) as $hdr
  | "week\t" + $hdr,
    (group_by(.week)[] | . as $g
     | [$g[0].week] + [$models[] as $m | ([$g[] | select(.model==$m) | .tot] | add // 0 | M)] | @tsv)
' <"$D/dedup.jsonl" | column -t
} >"$R/1_weekly.txt"

{
	echo "== 2a. Per main session (incl. its subagents): median / p90 / max"
	jq -sr "$LIB"'
  (["stat","totM","inK","ccM","crM","outK","wM","turns","subagents"] | @tsv),
  ((["median", 0.5], ["p90", 0.9], ["max", 1.0]) as [$n, $p]
   | [$n, (map(.tot) | pct($p) | M), (map(.i) | pct($p) | K), (map(.cc) | pct($p) | M),
      (map(.cr) | pct($p) | M), (map(.o) | pct($p) | K), (map(.w) | pct($p) | M),
      (map(.turns) | pct($p)), (map(.subagents) | pct($p))]
   | @tsv)
' "$D/sessions.jsonl" | column -t
	jq -sr "$LIB"'"sessions: \(length), total \(map(.tot) | add | M)M, top-15 share \((sort_by(-.tot)[:15] | map(.tot) | add) / (map(.tot) | add) * 100 | round)%, top-50 share \((sort_by(-.tot)[:50] | map(.tot) | add) / (map(.tot) | add) * 100 | round)%"' "$D/sessions.jsonl"
	echo
	echo "== 2b. Top 15 sessions by total tokens"
	jq -sr "$LIB"'
  ["date","sid8","proj","turns","subs","totM","sub%","inK","ccM","crM","outK","wM","label"],
  (sort_by(-.tot)[:15][]
   | [.date, .sid[0:8], .proj, .turns, .subagents, (.tot | M), (.sub_tot / .tot * 100 | round),
      (.i | K), (.cc | M), (.cr | M), (.o | K), (.w | M), (.label | gsub("\t"; " "))])
  | @tsv
' "$D/sessions.jsonl" | column -t -s $'\t'
} >"$R/2_sessions.txt"

{
	echo "== 3a. Startup prefix = in+cc+cr of the FIRST response per transcript (K tokens), by week"
	jq -nr --slurpfile A "$D/agent_meta.jsonl" "$LIB"'
  [inputs] | group_by(.f) | map(min_by(.ts)) as $firsts
  | ["week","main_n","main_med","main_p90","main_cc_med","sub_n","sub_med","sub_p90"],
    ($firsts | group_by(.week)[] | . as $g
     | [$g[] | select(.kind=="main") | .i + .cc + .cr] as $m
     | [$g[] | select(.kind=="sub") | .i + .cc + .cr] as $s
     | [$g[0].week, ($m|length), ($m | med // 0 | K), ($m | pct(0.9) // 0 | K),
        ([$g[] | select(.kind=="main") | .cc] | med // 0 | K),
        ($s|length), ($s | med // 0 | K), ($s | pct(0.9) // 0 | K)])
  | @tsv
' <"$D/dedup.jsonl" | column -t
	echo
	echo "== 3b. Subagent startup prefix by agentType (K tokens, whole window)"
	jq -nr --slurpfile A "$D/agent_meta.jsonl" "$LIB"'
  ($A | map({key: .f, value: .type}) | from_entries) as $am
  | [inputs | select(.kind=="sub")] | group_by(.f) | map(min_by(.ts) | . + {type: ($am[.f] // "?")})
  | ["agentType","n","med","p90","max"],
    (group_by(.type)[] | [.[0].type, length, (map(.i+.cc+.cr) | med | K), (map(.i+.cc+.cr) | pct(0.9) | K), (map(.i+.cc+.cr) | max | K)])
  | @tsv
' <"$D/dedup.jsonl" | column -t
	echo
	echo "== 3c. Startup prefix by session kind (main transcripts, K tokens)"
	jq -nr --slurpfile S "$D/sessions.jsonl" "$LIB"'
  ($S | map({key: .sid, value: .kind}) | from_entries) as $km
  | [inputs | select(.kind=="main")] | group_by(.f) | map(min_by(.ts) | . + {k: ($km[.sid] // "?")})
  | ["kind","n","med","p90"],
    (group_by(.k)[] | [.[0].k, length, (map(.i+.cc+.cr) | med | K), (map(.i+.cc+.cr) | pct(0.9) | K)])
  | @tsv
' <"$D/dedup.jsonl" | column -t -s $'\t'
	echo
	echo "== 3d. Prefix carried: sum over transcripts of (first-response prefix x responses in that transcript)"
	echo "   = tokens spent re-reading the startup prefix every turn, as a share of in+cc+cr"
	jq -nr "$LIB"'
  [inputs] | group_by(.f)
  | map({kind: .[0].kind, n: length, p: (min_by(.ts) | .i + .cc + .cr), ctx: (map(.i + .cc + .cr) | add)})
  | (["kind","transcripts","carriedM","ctxM","carried%"] | @tsv),
    (group_by(.kind)[], . | [(map(.kind) | unique | if length == 1 then .[0] else "all" end),
       length, (map(.p * .n) | add | M), (map(.ctx) | add | M), ((map(.p * .n) | add) / (map(.ctx) | add) * 100 | round)] | @tsv)
' <"$D/dedup.jsonl" | column -t
} >"$R/3_startup.txt"

{
	echo "== 4. tool_result text chars by tool name, window 2026-10-01..12-01, deduped on tool_use_id"
	jq -nr --slurpfile S "$D/sessions.jsonl" '
  def grp: if test("^mcp__") then (split("__")[0:2] | join("__")) else . end;
  ($S | sort_by(-.tot)[:15] | map({key: .sid, value: true}) | from_entries) as $top
  | [inputs] as $all
  | ($all | map(select(.k=="u")) | map({key: .id, value: .name}) | from_entries) as $names
  | [$all[] | select(.k=="r" and .ts >= "2026-10-01" and .ts < "2026-12-02")]
  | unique_by(.tid)
  | map(. + {name: ($names[.tid] // "(unmapped)" | grp),
             sid: (.f | ltrimstr("./") | split("/")[1] | rtrimstr(".jsonl"))})
  | (map(.n) | add) as $T
  | ([.[] | select($top[.sid])] | map(.n) | add) as $TT
  | "all transcripts: \(length) results, \($T / 1e6 | . * 10 | round / 10)M chars; top-15 sessions: \($TT / 1e6 | . * 10 | round / 10)M chars",
    (["tool","calls","Mchars","%","avgK/call","top15:Mchars","top15:%"] | @tsv),
    (group_by(.name) | map({name: .[0].name, calls: length, n: (map(.n) | add),
                            tn: ([.[] | select($top[.sid]) | .n] | add // 0)})
     | sort_by(-.n)[:12][]
     | [.name, .calls, (.n / 1e6 * 10 | round / 10), (.n / $T * 100 | round),
        (.n / .calls / 1e3 * 10 | round / 10), (.tn / 1e6 * 10 | round / 10), (.tn / $TT * 100 | round)] | @tsv)
' <"$D/tools.jsonl" | column -t -s $'\t'
	echo
	echo "== 4b. Context size per response (in+cc+cr, K tokens) and share of context tokens by size band"
	jq -nr "$LIB"'
  [inputs | {kind, c: (.i + .cc + .cr)}]
  | (["kind","resp","med","p90","max",">=200K:resp%",">=200K:tok%",">=400K:tok%"] | @tsv),
    (group_by(.kind)[], . | (map(.c)) as $c | ($c | add) as $T
     | [(map(.kind) | unique | if length == 1 then .[0] else "all" end), ($c | length),
        ($c | med | K), ($c | pct(0.9) | K), ($c | max | K),
        ([$c[] | select(. >= 200000)] | length / ($c | length) * 100 | round),
        ([$c[] | select(. >= 200000)] | add / $T * 100 | round),
        ([$c[] | select(. >= 400000)] | add // 0 | . / $T * 100 | round)] | @tsv)
' <"$D/dedup.jsonl" | column -t
} >"$R/4_tool_results.txt"

{
	echo "== 5. Sessions by kind (first real prompt after /clear; plain-text kinds are a regex heuristic)"
	jq -sr "$LIB"'
  (map(.tot) | add) as $T | (map(.w) | add) as $W
  | ["kind","n","med_totM","p90_totM","sum_totM","%tot","sum_wM","%w","med_turns","med_subs"],
    (group_by(.kind) | sort_by(-(map(.tot) | add))[]
     | [.[0].kind, length, (map(.tot) | med | M), (map(.tot) | pct(0.9) | M), (map(.tot) | add | M),
        ((map(.tot) | add) / $T * 100 | round), (map(.w) | add | M), ((map(.w) | add) / $W * 100 | round),
        (map(.turns) | med), (map(.subagents) | med)])
  | @tsv
' "$D/sessions.jsonl" | column -t -s $'\t'
} >"$R/5_kinds.txt"

cat "$R"/*.txt

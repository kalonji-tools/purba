#!/usr/bin/env bash
# Table B + line C: split each kalonji-tools main session at each real prompt (origin.kind=human, or a
# <command-name> line such as /clear). A segment = the main-session responses up to the next prompt.
# Only responses whose deduped owner is this file count (resumed sessions copy lines into a 2nd file).
# Class priority: build > write-up > round > other.
set -euo pipefail
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/b6aefa1e-4183-441f-a620-3e3ae0ac0373/scratchpad/step-kinds/data

# owner map id -> {f, w} for kalonji main responses in window
jq -c 'select(.kal and (.sub|not)) | {key: .id, value: {f, w}}' "$D/dedup.jsonl" >"$D/owner.jsonl"
# subagent price rolled up to the main session's Agent tool_use id (depth-2 rolls into its parent's id)
jq -nc --slurpfile S "$D/subagents.jsonl" '
  ($S | map({key: .f, value: .w}) | from_entries) as $w
  | [inputs] | (map({key: .f, value: .}) | from_entries) as $m
  | map(. as $a
      | (if $a.parent then ($m[($a.f | sub("agent-[^/]+$"; "agent-\($a.parent).jsonl"))].tuid // null) else $a.tuid end) as $root
      | select($root != null) | {tuid: $root, w: ($w[$a.f] // 0)})
  | group_by(.tuid) | map({key: .[0].tuid, value: (map(.w) | add)}) | from_entries
' <"$D/agent_meta.jsonl" >"$D/tuid_w.json"

jq -nc --slurpfile O "$D/owner.jsonl" --slurpfile T "$D/tuid_w.json" '
  ($O | from_entries) as $own | $T[0] as $tw
  | foreach inputs as $e ({f: null, n: 0, out: null};
      (if $e.f != .f then {f: $e.f, n: 0} else . end)
      | if $e.k == "p" then .n += 1 | .out = ($e + {seg: .n}) else .out = ($e + {seg: .n}) end;
      .out)
  | select(.k == "p" or ($own[.id].f == .f))   # keep prompts, and assistant lines owned by this file
' <"$D/events.jsonl" |
	jq -nc --slurpfile O "$D/owner.jsonl" --slurpfile T "$D/tuid_w.json" '
  ($O | from_entries) as $own | $T[0] as $tw
  | [inputs] | group_by([.f, .seg])[]
  | (map(select(.k == "p")) | first // {t: "(no prompt: start of file)", ts: null}) as $p
  | map(select(.k == "a")) as $a
  | ($a | map(.id) | unique) as $ids
  | ([$a[].tools[]]) as $tl
  | ($a | map(select(.hastxt)) | last // {q: false, tx: ""}) as $last
  | {f: .[0].f, seg: .[0].seg, ts: ($p.ts // ($a[0].ts)), prompt: $p.t,
     clear: ($p.t | test("^\\s*<command-name>/clear")),
     nresp: ($ids | length), w: ([$ids[] | $own[.].w] | add // 0),
     wsub: ([$tl[] | select(.n == "Agent" or .n == "Task") | $tw[.tid] // 0] | add // 0),
     bd: any($tl[]; .bd), be: any($tl[]; .be), bs: any($tl[]; .bs), wd: any($tl[]; .wd), ws: any($tl[]; .ws),
     q: $last.q, last: $last.tx}
  | .cls = (if (.bd or .be or .bs) then "build" elif (.wd or .ws) then "write-up" elif .q then "round" else "other" end)
' >"$D/segments.jsonl"
wc -l <"$D/segments.jsonl"

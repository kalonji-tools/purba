#!/usr/bin/env bash
# Check: which BUILD-regex hits make a segment "build". Map each Bash tool_use id -> normalized match kinds,
# then tally build segments by the set of kinds they hit, with price.
set -euo pipefail
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/b6aefa1e-4183-441f-a620-3e3ae0ac0373/scratchpad/step-kinds/data
cd /home/snregales/.claude/projects
tr '\0' '\n' <"$D/files.list0" | grep 'kalonji-tools' | grep -v '/subagents/' | tr '\n' '\0' |
	xargs -0 -n 50 jq -c '
  def BUILD: "git(\\s+-[Cc]\\s+\\S+)*\\s+commit\\b|mise(\\s+-C\\s+\\S+)?\\s+run\\s+(test|check|lint|build)\\b|\\bcargo\\s+(\\+\\S+\\s+)?(build|test|nextest)\\b";
  select(.type=="assistant") | .message.content // [] | if type=="array" then .[] else empty end
  | select(.type=="tool_use" and .name=="Bash") | (.input.command // "" | tostring) as $c
  | select($c | test(BUILD))
  | {tid: .id, k: ([$c | match(BUILD; "g") | .string
      | if test("commit") then (if test("commit-") then "git commit-*" else "git commit" end)
        elif test("^mise") then (capture("run\\s+(?<t>[a-z]+)").t | "mise run " + .)
        else (capture("cargo\\s+(\\+\\S+\\s+)?(?<t>[a-z]+)").t | "cargo " + .) end] | unique),
     amend: ($c | test("git(\\s+-[Cc]\\s+\\S+)*\\s+commit\\b[^;&|]*(--amend|--fixup)"))}
' >"$D/build_hits.jsonl"
jq -s 'map({key: .tid, value: .}) | from_entries' "$D/build_hits.jsonl" >"$D/build_hits.json"

# re-walk events to get each build segment's tool ids (same segmenting as 04_segments.sh)
jq -nc --slurpfile H "$D/build_hits.json" --slurpfile O "$D/owner.jsonl" '
  ($O | from_entries) as $own | $H[0] as $h
  | foreach inputs as $e ({f: null, n: 0, out: null};
      (if $e.f != .f then {f: $e.f, n: 0} else . end)
      | if $e.k == "p" then .n += 1 else . end | .out = ($e + {seg: .n}); .out)
  | select(.k == "a" and ($own[.id].f == .f)) | {f, seg, k: [.tools[] | $h[.tid].k // empty | .[]]}
' <"$D/events.jsonl" |
	jq -sr --slurpfile S "$D/segments.jsonl" '
  (group_by([.f, .seg]) | map({key: "\(.[0].f)#\(.[0].seg)", value: (map(.k[]) | unique)}) | from_entries) as $k
  | $S | map(select(.cls == "build" and .nresp > 0) | . + {kinds: ($k["\(.f)#\(.seg)"] // [])})
  | (map(.kinds | if any(.[]; . == "git commit") then "has git commit"
                   elif length == 0 then "no build cmd (Edit/Write in purba or .sh only)"
                   else "no commit: " + join("+") end)) as $lab
  | [range(length) as $i | {lab: $lab[$i], w: .[$i].w}] | group_by(.lab)
  | map("\(length)\t\(map(.w) | add / 1e6 * 10 | round / 10)M\t\(.[0].lab)") | .[]'

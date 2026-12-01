#!/usr/bin/env bash
# Extract every tool_use (with the first 400 chars of a Bash command), every tool_result
# (text chars, is_error, a coarse error kind, the prek-refusal flag, the persisted size)
# and every assistant line (file, line, message id) from Claude Code transcripts.
# Read-only on ~/.claude. Output goes to $D. Result text never leaves jq: only flags and sizes.
set -euo pipefail
ROOT=/home/snregales/.claude/projects
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/3661cb7d-c3aa-4034-80f1-4925248f8051/scratchpad/bash-results/data
mkdir -p "$D"
cd "$ROOT"
# shortcut: mtime filter assumes no file with in-window lines was last written before 2026-10-01.
find . -name '*.jsonl' -newermt 2026-09-30 -print0 >"$D/files.list0"
# no -P: parallel jq processes interleave output mid-line. One file per jq, so the line number is per file.
xargs -0 -n 1 jq -c '
  input_filename as $f | input_line_number as $ln
  | def text: if (.content|type)=="string" then .content
              elif (.content|type)=="array" then ([.content[] | select(.type=="text") | .text] | join("\n"))
              else "" end;
  if .type=="assistant" then
      .message.id as $mid | .timestamp as $ts
      | {k:"a", f:$f, ln:$ln, mid:$mid},
        (.message.content // [] | if type=="array" then .[] else empty end
         | select(.type=="tool_use")
         | {k:"u", f:$f, ln:$ln, ts:$ts, mid:$mid, id:.id, name:.name}
           + (if .name=="Bash" then
                (.input.command // "") as $c
                | {c: $c[0:400], cl: ($c|length),
                   gc: ($c | test("\\bgit( +-[Cc] +[^ ]+| +--no-pager)* +commit\\b")),
                   bg: (.input.run_in_background // false)}
              elif (.name=="Read" or .name=="Grep" or .name=="Glob") then
                {c: ((.input.file_path // .input.path // "") + " " + (.input.pattern // ""))[0:200]}
              else {} end))
  elif .type=="user" then
      .timestamp as $ts
      | (if (.toolUseResult|type)=="object" then .toolUseResult.persistedOutputSize else null end) as $pers
      | (.message.content // [] | if type=="array" then .[] else empty end
         | select(.type=="tool_result")
         | text as $t
         | (.is_error // false) as $err
         | {k:"r", f:$f, ln:$ln, ts:$ts, tid:.tool_use_id,
            n: ($t|length),
            img: (if (.content|type)=="array" then ([.content[] | select(.type=="image")] | length) else 0 end),
            err: $err,
            ek: (if ($err|not) then null
                 elif ($t|test("^Exit code [0-9]+")) then "exit"
                 elif ($t|test("^<tool_use_error>")) then "tool_use_error"
                 elif ($t|test("doesn.t want to proceed|^Permission for this|auto mode|classifier|denied|requires approval|blocked by"; "i")) then "denied"
                 elif ($t|test("interrupt"; "i")) then "interrupted"
                 else "other" end),
            prek: ($t|test("- hook id:|\\.\\.\\.+ *Failed")),
            pers: $pers})
  else empty end
' <"$D/files.list0" >"$D/raw.jsonl"
wc -l "$D/raw.jsonl"
jq -r .k "$D/raw.jsonl" | sort | uniq -c

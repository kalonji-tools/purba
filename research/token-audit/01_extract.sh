#!/usr/bin/env bash
# Extract usage, tool_use/tool_result sizes and first prompts from Claude Code transcripts.
# Read-only on ~/.claude. Output goes to $OUT.
set -euo pipefail
ROOT=/home/snregales/.claude/projects
OUT=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/3661cb7d-c3aa-4034-80f1-4925248f8051/scratchpad/token-audit/data
mkdir -p "$OUT"
cd "$ROOT"
# shortcut: mtime filter assumes no file with in-window lines was last written before 2026-10-01.
find . -name '*.jsonl' -newermt 2026-09-30 -print0 >"$OUT/files.list0"
tr '\0' '\n' <"$OUT/files.list0" | wc -l >"$OUT/files.count"

# A) one record per assistant line that carries usage
# no -P: parallel jq processes interleave output mid-line
xargs -0 -n 50 jq -c '
  select(.type=="assistant" and .message.usage != null)
  | .message as $m | $m.usage as $u
  | {f: input_filename, ts: .timestamp, id: $m.id, rid: .requestId, model: $m.model,
     sc: .isSidechain,
     i: ($u.input_tokens // 0), cc: ($u.cache_creation_input_tokens // 0),
     cr: ($u.cache_read_input_tokens // 0), o: ($u.output_tokens // 0),
     c1h: ($u.cache_creation.ephemeral_1h_input_tokens // 0),
     c5m: ($u.cache_creation.ephemeral_5m_input_tokens // 0),
     nit: (($u.iterations // []) | length),
     iti: ([($u.iterations // [])[] | .input_tokens // 0] | add // 0),
     itcc: ([($u.iterations // [])[] | .cache_creation_input_tokens // 0] | add // 0),
     itcr: ([($u.iterations // [])[] | .cache_read_input_tokens // 0] | add // 0),
     ito: ([($u.iterations // [])[] | .output_tokens // 0] | add // 0)}
' <"$OUT/files.list0" >"$OUT/usage.jsonl"

# B) tool_use (name by id) and tool_result (text chars, image count)
xargs -0 -n 50 jq -c '
  input_filename as $f
  | if .type=="assistant" then
      (.message.content // [] | if type=="array" then .[] else empty end
       | select(.type=="tool_use") | {k:"u", f:$f, id:.id, name:.name})
    elif .type=="user" then
      .timestamp as $ts
      | (.message.content // [] | if type=="array" then .[] else empty end
         | select(.type=="tool_result")
         | {k:"r", f:$f, ts:$ts, tid:.tool_use_id,
            n: (if (.content|type)=="string" then (.content|length)
                elif (.content|type)=="array" then ([.content[] | select(.type=="text") | .text | length] | add // 0)
                else 0 end),
            img: (if (.content|type)=="array" then ([.content[] | select(.type=="image")] | length) else 0 end)})
    else empty end
' <"$OUT/files.list0" >"$OUT/tools.jsonl"

# C) first real user prompt per main session: see 01c_prompts.sh (skips /clear)
bash "$(dirname "$OUT")/01c_prompts.sh"
wc -l "$OUT"/*.jsonl

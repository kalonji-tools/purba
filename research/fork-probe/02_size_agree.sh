#!/usr/bin/env bash
# For one session file and one typed-prompt uuid: first response usage after it,
# segment responses, commits, and the segment's line span.
# usage: 02_size_agree.sh <session.jsonl> <uuid-prefix>
set -euo pipefail
f="$1"
u="$2"
jq -s -r --arg u "$u" '
  . as $all
  | ($all | to_entries | map(select(.value.uuid? and (.value.uuid|startswith($u)))) | .[0].key) as $i
  | ($all[$i+1:] | to_entries
      | map(select(.value.type=="user" and (.value.isSidechain|not)
                   and (.value.message.content|type)=="string"
                   and (.value.message.content|startswith("<")|not)))
      | (.[0].key // 1e9)) as $n
  | $all[$i+1 : $i+1+$n] as $seg
  | ($seg | map(select(.type=="assistant" and .message.usage)) ) as $resp
  | ($resp | group_by(.message.id) | map(.[-1])) as $uniq
  | ($uniq[0].message.usage) as $u0
  | ($seg | map(select(.type=="assistant") | .message.content[]? | select(.type=="tool_use" and .name=="Bash") | .input.command | select(test("git commit"))) | length) as $commits
  | "line=\($i+1) segLines=\($n) responses=\($uniq|length) commits=\($commits) model=\($uniq[0].message.model)"
    + " first: in=\($u0.input_tokens) cw=\($u0.cache_creation_input_tokens) cr=\($u0.cache_read_input_tokens) out=\($u0.output_tokens)"
    + " cwd=\($all[$i].cwd)"
' "$f"

#!/usr/bin/env bash
# First real user prompt per MAIN session file, skipping /clear and similar no-op local commands.
# Emits 80 chars max, plus the slash-command name and the entrypoint (cli vs sdk).
set -euo pipefail
OUT=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/3661cb7d-c3aa-4034-80f1-4925248f8051/scratchpad/token-audit/data
cd /home/snregales/.claude/projects # files.list0 holds paths relative to here
tr '\0' '\n' <"$OUT/files.list0" | grep -v '/subagents/' | tr '\n' '\0' |
	xargs -0 -n 1 jq -nc '
  first(inputs
    | select(.type=="user" and (.isMeta // false | not) and (.isSidechain // false | not))
    | .entrypoint as $ep | .timestamp as $ts
    | (.message.content) as $c
    | (if ($c|type)=="string" then $c
       elif ($c|type)=="array" then ([$c[] | select(.type=="text") | .text] | join(" "))
       else "" end)
    | select(length > 0)
    | select(test("^\\s*<local-command-caveat>|^\\s*<local-command-stdout>|^\\s*<local-command-stderr>|^Caveat:") | not)
    | ((capture("<command-name>(?<c>[^<]+)</command-name>").c) // null) as $cmd
    | ((capture("<command-args>(?<a>[^<]*)</command-args>").a) // "") as $args
    | select($cmd as $x | ["/clear","/model","/effort","/config","/compact","/status","/cost","/usage","/context","/resume","/login","/exit","/hooks","/mcp","/permissions","/plugin","/doctor","/help","/memory","/ide","/theme","/terminal-setup"] | index($x) | not)
    | {f: input_filename, ts: $ts, ep: $ep, cmd: $cmd,
       label: ((if $cmd then ($cmd + " " + $args) else . end) | gsub("\\s+"; " ") | .[0:80])}
  ) // {f: input_filename, ts: null, ep: null, cmd: null, label: "(no real prompt)"}
' >"$OUT/prompts.jsonl"
wc -l "$OUT/prompts.jsonl"

#!/usr/bin/env bash
# Extract (A) usage per assistant line from ALL project dirs (kalonji-only filtering happens later),
# (B) an ordered event stream for kalonji-tools MAIN session files: prompt boundaries and assistant lines
#     with per-tool-call build/write-up flags, and (C) subagent meta.
# Read-only on ~/.claude. Output goes to $D.
set -euo pipefail
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/b6aefa1e-4183-441f-a620-3e3ae0ac0373/scratchpad/step-kinds/data
mkdir -p "$D"
cd /home/snregales/.claude/projects
# shortcut: mtime filter assumes no file with in-window lines was last written before 2026-10-20.
find . -name '*.jsonl' -newermt 2026-10-20 -print0 >"$D/files.list0"

# A) usage per assistant line (same fields as the audit's 01_extract.sh)
xargs -0 -n 50 jq -c '
  select(.type=="assistant" and .message.usage != null)
  | .message as $m | $m.usage as $u
  | {f: input_filename, ts: .timestamp, id: $m.id, model: $m.model,
     i: ($u.input_tokens // 0), cc: ($u.cache_creation_input_tokens // 0),
     cr: ($u.cache_read_input_tokens // 0), o: ($u.output_tokens // 0),
     c1h: ($u.cache_creation.ephemeral_1h_input_tokens // 0),
     c5m: ($u.cache_creation.ephemeral_5m_input_tokens // 0)}
' <"$D/files.list0" >"$D/usage.jsonl"

# B) event stream, kalonji-tools MAIN files only, in file then line order (no -P: keeps order).
tr '\0' '\n' <"$D/files.list0" | grep 'kalonji-tools' | grep -v '/subagents/' | tr '\n' '\0' |
	xargs -0 -n 50 jq -c '
  def PURBA: "^/home/snregales/Projects/kalonji-tools/purba";
  # build: git commit, mise run test|check|lint|build, cargo build|test|nextest
  def BUILD: "git(\\s+-[Cc]\\s+\\S+)*\\s+commit\\b|mise(\\s+-C\\s+\\S+)?\\s+run\\s+(test|check|lint|build)\\b|\\bcargo\\s+(\\+\\S+\\s+)?(build|test|nextest)\\b";
  # write-up: gh issue/pr comment|create|edit|review, gh api with a write method
  def WRITE: "\\bgh\\s+(issue|pr)\\s+(comment|create|edit|review)\\b|\\bgh\\s+api\\b[^;&|]*(-X|--method)[\\s=]*(POST|PATCH|PUT|DELETE)\\b|\\bgh\\s+api\\s+graphql\\b[^;&|]*mutation";
  def txt($c): if ($c|type)=="string" then $c
     elif ($c|type)=="array" then ([$c[] | select(.type=="text") | .text] | join(" "))
     else "" end;
  input_filename as $f
  | if .type=="user" and (.isSidechain // false | not) and (.isMeta // false | not) then
      txt(.message.content) as $t
      | select(($t | length) > 0 and ((.origin.kind // "") == "human" or ($t | test("^\\s*<command-name>"))))
      | {k:"p", f:$f, ts:.timestamp, t: ($t | gsub("\\s+"; " ") | .[0:140])}
    elif .type=="assistant" and .message.id != null then
      .message as $m
      | ([$m.content // [] | if type=="array" then .[] else empty end | select(.type=="tool_use")]) as $tu
      | ([$m.content // [] | if type=="array" then .[] else empty end | select(.type=="text") | .text] | join(" ")) as $tx
      | {k:"a", f:$f, ts:.timestamp, id:$m.id,
         hastxt: (($tx | length) > 0),
         q: ($tx | test("❓|\\*\\*Q1\\*\\*")),
         tx: ($tx | gsub("\\s+"; " ") | .[0:80]),
         tools: [$tu[] | . as $u | ($u.input // {}) as $in
           | ($in.command // "" | tostring) as $cmd
           | ($in.file_path // $in.notebook_path // "" | tostring) as $p
           | (if ($u.name=="Write" and ($p | test("\\.sh$"))) then ($in.content // "" | tostring) else "" end) as $sh
           | {n: $u.name, tid: $u.id,
              bd: ($u.name=="Bash" and ($cmd | test(BUILD))),
              be: (($u.name | test("^(Edit|Write|MultiEdit|NotebookEdit)$")) and ($p | test(PURBA))),
              bs: ($sh | test(BUILD)),
              wd: ($u.name=="Bash" and ($cmd | test(WRITE))),
              ws: ($sh | test(WRITE))}
           | select(.n=="Agent" or .n=="Task" or .bd or .be or .bs or .wd or .ws)]}
    else empty end
' >"$D/events.jsonl"

# C) subagent meta: file -> type, description, toolUseId, parent
find . -path '*kalonji-tools*' -path '*/subagents/*.meta.json' -print0 |
	xargs -0 -n 100 jq -c '{f: (input_filename | sub("\\.meta\\.json$"; ".jsonl")), type: .agentType,
    desc: (.description // ""), tuid: .toolUseId, parent: .parentAgentId, depth: .spawnDepth}' >"$D/agent_meta.jsonl"
wc -l "$D"/*.jsonl

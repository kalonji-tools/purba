#!/usr/bin/env bash
# Check: where do the matched `git commit` commands run (purba checkout, /tmp scratch, other), and how many
# hits sit in a command that also writes prose (gh ... --body / heredoc), i.e. a possible mention, not a run.
set -euo pipefail
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/b6aefa1e-4183-441f-a620-3e3ae0ac0373/scratchpad/step-kinds/data
cd /home/snregales/.claude/projects
tr '\0' '\n' <"$D/files.list0" | grep 'kalonji-tools' | grep -v '/subagents/' | tr '\n' '\0' |
	xargs -0 -n 50 jq -r '
  select(.type=="assistant") | .cwd as $cwd | .message.content // [] | if type=="array" then .[] else empty end
  | select(.type=="tool_use" and .name=="Bash") | (.input.command // "" | tostring) as $c
  | select($c | test("git(\\s+-[Cc]\\s+\\S+)*\\s+commit\\b"))
  | (($c | capture("git\\s+-C\\s+(?<p>\\S+)[^;&|]*commit").p) // ($c | capture("cd\\s+(?<p>\\S+)").p) // $cwd // "") as $p
  | [ (if ($p | test("kalonji-tools/purba")) then "purba checkout"
       elif ($p | test("^/tmp|scratchpad")) then "tmp/scratchpad"
       elif ($p | test("SNROS|oxitest|oxi-nixinfra")) then "other repo"
       else "other: " + ($p | .[0:40]) end),
      (if ($c | test("gh\\s+(issue|pr)\\s+(comment|create|edit)[^;&|]*--body\\s")) then "with gh --body" else "-" end)] | @tsv
' | sort | uniq -c | sort -rn | head -20

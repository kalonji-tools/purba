#!/usr/bin/env bash
# Self-check of lib.jq: each command must strip and classify to the kind on its right.
set -euo pipefail
cd "$(dirname "$0")"
jq -n -L . 'include "lib";
  [
    ["cd /a/b && git log --oneline -3", "git log"],
    ["cd \"/a b\" && git -C /x commit -m y", "git commit"],
    ["export GH_TOKEN=\"$(gh auth token --user u)\" && gh pr view 1", "gh pr"],
    ["GH_TOKEN=$(gh auth token) gh api repos/x", "gh api"],
    ["A=1 B=2 cargo test", "cargo"],
    ["mise exec -- cargo nextest run", "cargo"],
    ["cd /p\nmise run lint 2>&1 | tail -5", "mise run lint"],
    ["# note\ngrep -rn foo .", "grep"],
    ["sed -n 1,5p f", "sed"],
    ["mise run -q lint:records", "mise run lint:records"],
    ["sed -i s/a/b/ f", "sed -i"],
    ["timeout 60 git --no-pager diff", "git diff"],
    ["git fetch -q origin", "git other"],
    ["/usr/bin/rg x", "rg"],
    ["for f in a b; do cat $f; done", "cat"],
    ["while read -r n\ndo gh issue view $n; done < x", "gh issue"],
    ["export P=$(mise exec -- python -c \"import s; print(s.f(1))\")/lib && cargo test", "cargo"],
    ["for n in 1 2; do echo \"== $n ==\"; gh issue view $n; done", "gh issue"],
    ["echo x | jq .", "other"],
    ["echo hi", "other"]
  ][] as [$c, $want]
  | ($c | strip | kind) as $got
  | if $got == $want then empty else error("\($c) -> \($got), want \($want)") end,
  ( [["git -C /x show origin/main:AGENTS.md", true], ["git show --stat HEAD", false]][] as [$c, $want]
    | if ($c | showpath) == $want then empty else error("showpath \($c)") end ),
  ( [["cat", "cat/sed/head/tail/awk", true], ["grep", "grep/rg/find/ls", true], ["git log", "git", false],
     ["other", "other", false]][] as [$k, $g, $sr]
    | if ($k | group) == $g and ($k | searchread) == $sr then empty else error("group/searchread \($k)") end )' &&
	echo "lib.jq self-check OK"

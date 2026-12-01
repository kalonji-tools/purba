#!/usr/bin/env bash
# Self-check of the BUILD and WRITE regexes in 01_extract.sh (copied verbatim). Exits non-zero on a mismatch.
set -euo pipefail
jq -nr '
  def BUILD: "git(\\s+-[Cc]\\s+\\S+)*\\s+commit\\b|mise(\\s+-C\\s+\\S+)?\\s+run\\s+(test|check|lint|build)\\b|\\bcargo\\s+(\\+\\S+\\s+)?(build|test|nextest)\\b";
  def WRITE: "\\bgh\\s+(issue|pr)\\s+(comment|create|edit|review)\\b|\\bgh\\s+api\\b[^;&|]*(-X|--method)[\\s=]*(POST|PATCH|PUT|DELETE)\\b|\\bgh\\s+api\\s+graphql\\b[^;&|]*mutation";
  [ ["git commit -m x", BUILD, true],
    ["git -C /a/b commit --fixup x", BUILD, true],
    ["git -c user.name=x -C /p commit -F f", BUILD, true],
    ["mise run test", BUILD, true],
    ["mise -C /p run lint:rust", BUILD, true],
    ["mise exec -- cargo test -p x", BUILD, true],
    ["git log --format=%H", BUILD, false],
    ["git show abc:commit.txt", BUILD, false],
    ["mise run list:records", BUILD, false],
    ["GH_TOKEN=x gh pr comment 12 --body-file f", WRITE, true],
    ["gh issue create --title t", WRITE, true],
    ["gh api repos/o/r/issues/1/comments -X POST -f body=x", WRITE, true],
    ["gh api --method PATCH repos/o/r/issues/comments/9", WRITE, true],
    ["gh api graphql -f query=\"mutation { x }\"", WRITE, true],
    ["gh api repos/o/r/pulls/1 --jq .state", WRITE, false],
    ["gh api graphql -f query=\"query { x }\"", WRITE, false],
    ["gh pr view 12 --json body", WRITE, false]
  ] | map(. as $c | select(($c[0] | test($c[1])) != $c[2])) as $bad
  | if ($bad | length) == 0 then "regex self-check OK (17 cases)" else ($bad | tostring | error) end'

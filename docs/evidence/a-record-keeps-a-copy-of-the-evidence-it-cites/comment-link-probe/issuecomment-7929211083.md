## Probe 9: T8 to T12 on main, the new forms at main, Context L20 and L21, and the refusals of lint:links

[Post pass 3](https://github.com/kalonji-tools/purba/pull/1712#issuecomment-7929298494) found four claims that no linked probe decides. This probe runs each at `5d1aefd9`.

| claim | what it shows |
|---|---|
| plan rows T8 to T12 | on the script of `f8bf0c3b`, each test runs it to exit 0. T8, T9, T10 and T12 fail, and T11 passes |
| body: no record links a new form | the pattern of `5d1aefd9` finds 466 links at `f8bf0c3b` and at `ed787836`. Each is a comment on an issue or a pull request of purba, or a run of purba |
| Context L20 and L21 | 461 links to 236 comments in 105 records, 383 on a table line. 349 links at `0c7fc264`, committed 2026-12-13T22:32+01:00. `f8bf0c3b` was committed 2026-12-21T20:29+01:00, 7 days and 22 hours later |
| plan step 10: `lint:links` refused four addresses on `f10c63e7` | the job Quality-macOS of run 50907558156 refused two with 301 and two with 404 |

<details><summary>The script, and its output</summary>

```bash
#!/usr/bin/env bash
# Probe 9 of #1705: T8 to T12 on the script of main, the pattern of the head at
# f8bf0c3b and ed787836, and the counts and dates of Context L20 and L21.
# Run from the worktree, at the head 5d1aefd9.
set -euo pipefail
head=5d1aefd9
export PURBA_CHECK_PROSE="$PWD/target/scripts/release/check-prose"
[[ -x "${PURBA_CHECK_PROSE}" ]]

echo "== T8 to T12: the tests of ${head} on the script of f8bf0c3b"
tree=<scratch>/probe9-tree
out=<scratch>/probe9-status.txt
rm -f "${out}"
git worktree add --quiet --detach "${tree}" "${head}"
(
  cd "${tree}"
  git show f8bf0c3b:scripts/check-records.sh >scripts/check-records.sh
  awk -v out="${out}" '{ print } /^  run "\$\{script\}"$/ { print "  echo \"${BATS_TEST_DESCRIPTION}: status=${status}\" >>" out }' \
    scripts/test/check-records.bats ><scratch>/probe9.bats
  cp <scratch>/probe9.bats scripts/test/check-records.bats
  echo "tests: $(git rev-parse --short=8 HEAD)  script: f8bf0c3b  changed files: $(git status --porcelain | wc -l)"
  mise exec -- bats -f 'line of the list is refused when its record links only|blank line of the list|list that exists and cannot be read|line of the list passes|through the API are refused' \
    scripts/test/check-records.bats || echo "bats exit=$?"
)
cat "${out}"
git worktree remove --force "${tree}"
rm -f <scratch>/probe9.bats "${out}"

echo
echo "== the pattern of ${head}, at f8bf0c3b and ed787836"
comment_kind='(issue|discussion|commit|gist)comment-|pullrequestreview-|discussion_r'
comment_link="#(${comment_kind})[0-9]+|/pull/[0-9]+/[^#)> \`]*#r[0-9]+|/comments/[0-9]+"
run_link="/(runs|checks|jobs)/[0-9]+|[?&]check_run_id=[0-9]+"
github='https?://(www\.|gist\.|api\.)?github\.com/'
part="[^)> \`]*"
github_link="${github}${part}(${comment_link}|${run_link})${part}"
old='^https://github\.com/kalonji-tools/purba/((issues|pull)/[0-9]+#issuecomment-[0-9]+|actions/runs/[0-9]+)'
for rev in f8bf0c3b ed787836; do
  all=$(git grep -h -o -E "${github_link}" "${rev}" -- 'docs/decisions/*.md' | wc -l)
  other=$(git grep -h -o -E "${github_link}" "${rev}" -- 'docs/decisions/*.md' | grep -c -v -E "${old}" || true)
  echo "${rev}: links ${all}, not an issue comment or a run of purba ${other}"
done

echo
echo "== Context L20 and L21"
pat='github\.com/kalonji-tools/purba/(issues|pull)/[0-9]+#issuecomment-[0-9]+'
for rev in 0c7fc264 f8bf0c3b; do
  echo "${rev}, committed $(git log -1 --format=%cI "${rev}")"
  echo "  links:    $(git grep -h -o -E "${pat}" "${rev}" -- 'docs/decisions/*.md' | wc -l)"
  echo "  comments: $(git grep -h -o -E "${pat}" "${rev}" -- 'docs/decisions/*.md' | sed 's/.*#issuecomment-//' | sort -u | wc -l)"
  echo "  records:  $(git grep -l -E "${pat}" "${rev}" -- 'docs/decisions/*.md' | wc -l)"
  echo "  on a table line: $(git grep -h -E "^\|.*${pat}" "${rev}" -- 'docs/decisions/*.md' | grep -o -E "${pat}" | wc -l)"
done
```

```text
== T8 to T12: the tests of 5d1aefd9 on the script of f8bf0c3b
tests: 5d1aefd9  script: f8bf0c3b  changed files: 2
1..5
not ok 1 a line of the list is refused when its record links only a CI run and a whole issue
# (in test file scripts/test/check-records.bats, line 1777)
#   `[[ "${status}" -eq 1 ]]' failed
not ok 2 a blank line of the list is refused
# (in test file scripts/test/check-records.bats, line 1789)
#   `[[ "${status}" -eq 1 ]]' failed
not ok 3 a list that exists and cannot be read exits 2
# (in test file scripts/test/check-records.bats, line 1804)
#   `[[ "${status}" -eq 2 ]]' failed
ok 4 a line of the list passes when its record links only a review comment
not ok 5 a review comment and a commit comment through the API are refused
# (in test file scripts/test/check-records.bats, line 1828)
#   `[[ "${status}" -eq 1 ]]' failed
bats exit=1
a line of the list is refused when its record links only a CI run and a whole issue: status=0
a blank line of the list is refused: status=0
a list that exists and cannot be read exits 2: status=0
a line of the list passes when its record links only a review comment: status=0
a review comment and a commit comment through the API are refused: status=0

== the pattern of 5d1aefd9, at f8bf0c3b and ed787836
f8bf0c3b: links 466, not an issue comment or a run of purba 0
ed787836: links 466, not an issue comment or a run of purba 0

== Context L20 and L21
0c7fc264, committed 2026-12-13T22:32:21+01:00
  links:    349
  comments: 172
  records:  85
  on a table line: 309
f8bf0c3b, committed 2026-12-21T20:29:07+01:00
  links:    461
  comments: 236
  records:  105
  on a table line: 383
```

</details>

<details><summary>The refusals of lint:links on f10c63e7, from the log that GitHub deletes after 90 days</summary>

```bash
gh run view 50907558156 --repo kalonji-tools/purba --log-failed
```

```text
[scripts/test/check-records.bats]:
  [301] http://github.com/kalonji-tools/purba/issues/9#issuecomment-100 (at 1557:6) | Rejected status code: 301 Moved Permanently
  [404] https://api.github.com/repos/owner/repo (at 1547:7) | Rejected status code: 404 Not Found
  [404] https://gist.github.com/someone/abc123#gistcomment-102 (at 1559:6) | Rejected status code: 404 Not Found
  [301] https://www.github.com/kalonji-tools/purba/issues/9#issuecomment-101 (at 1558:6) | Rejected status code: 301 Moved Permanently
```

</details>

Assisted-by: Claude:claude-opus-5-5

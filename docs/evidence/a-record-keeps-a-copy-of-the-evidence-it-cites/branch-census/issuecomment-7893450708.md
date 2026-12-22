## Resolved

[The findings](https://github.com/kalonji-tools/purba/issues/1648#issuecomment-7893439133) are posted to this issue. No branch was made.

- **The 186 branches hold 4,480 distinct files, 36.9 MB.** By a path rule: code 21.6 MB, results 10.1 MB, prose 9.1 MB, data 1.6 MB.
- **The branches stack.** 32 sit wholly inside another branch, and commit `63e77357` is on 41 branches.
- **220 cited commits live only on a side branch.** 137 branches are the only holder of at least one. Records on `main` cite 77 of these commits, from 48 records.
- **Most cited files are results that a record could copy.** Of 880 cited commit-and-path pairs, 459 are results, most under 64 KB. 242 are code, 84 are data, 95 are prose.
- **1,081 cited commits are on no branch, and GitHub serves all of them today.** They come from 403 merged pull requests, whose heads a force push replaced. Records on `main` already pin 5 of them.
- **Deleting a branch breaks each link that names it.** 31 links name 20 live branches, and links to branches already gone answer 404.

⚠️ **The starting evidence of this issue counted SHA strings, not commits.** A short and a full SHA of one commit counted twice. So 254 strings are 220 commits, and 1,455 strings are 1,081 commits. "84 branches carry no number" counted `feat/1272-a-test-carries-a-tag`; the findings count 83 without it. The findings are right.

[What must the home of a branch's evidence guarantee, and which branches does it cover?](https://github.com/kalonji-tools/purba/issues/1647) weighs these.

The session that filed this issue checked 3 claims again on 2026-12-20: `origin/main` is `97002a27` · `git branch -r --contains 63e77357` lists 41 side branches · the 254 side-only SHA strings resolve to 220 distinct commits.

Assisted-by: Claude:claude-opus-5-5

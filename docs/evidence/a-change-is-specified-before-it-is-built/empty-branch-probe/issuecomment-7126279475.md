## Probe: GitHub opens no pull request on a branch with no commit beyond its base

Run against a throwaway repository of the agent account, never against purba. The script:

```bash
#!/usr/bin/env bash
# Probe: does GitHub open a draft pull request on a branch that holds no commit beyond its base?
# Runs against a throwaway repository of the agent account, never against purba.
set -u
R=snregales-agent/purba-proto-sequencing
B=probe-983-no-commit
echo "\$ gh --version"; gh --version | head -1
echo "\$ date -u"; date -u +%Y-%m-%dT%H:%M:%SZ
base_sha=$(gh api "repos/${R}/git/ref/heads/main" --jq .object.sha)
echo "repository ${R}, base main at ${base_sha}"
echo "\$ gh api -X POST repos/${R}/git/refs -f ref=refs/heads/${B} -f sha=${base_sha} --jq .object.sha"
gh api -X POST "repos/${R}/git/refs" -f "ref=refs/heads/${B}" -f "sha=${base_sha}" --jq .object.sha
echo "\$ gh api -X POST repos/${R}/pulls -f title=probe -f head=${B} -f base=main -F draft=true"
gh api -X POST "repos/${R}/pulls" -f title=probe -f "head=${B}" -f base=main -F draft=true 2>&1
echo "exit=$?"
echo "\$ gh api -X DELETE repos/${R}/git/refs/heads/${B}"
gh api -X DELETE "repos/${R}/git/refs/heads/${B}" && echo "deleted"
```

Its output:

```
$ gh --version
gh version 2.103.3 (2026-10-26)
$ date -u
2026-11-24T08:33:00Z
repository snregales-agent/purba-proto-sequencing, base main at 057a2b83f96edd8fe314083f9092a008832e1f0e
$ gh api -X POST repos/snregales-agent/purba-proto-sequencing/git/refs -f ref=refs/heads/probe-983-no-commit -f sha=057a2b83f96edd8fe314083f9092a008832e1f0e --jq .object.sha
057a2b83f96edd8fe314083f9092a008832e1f0e
$ gh api -X POST repos/snregales-agent/purba-proto-sequencing/pulls -f title=probe -f head=probe-983-no-commit -f base=main -F draft=true
{"message":"Validation Failed","errors":[{"resource":"PullRequest","code":"custom","message":"No commits between main and probe-983-no-commit"}],"documentation_url":"https://docs.github.com/rest/pulls/pulls#create-a-pull-request","status":"422"}gh: Validation Failed (HTTP 422)
exit=1
$ gh api -X DELETE repos/snregales-agent/purba-proto-sequencing/git/refs/heads/probe-983-no-commit
deleted
```

Assisted-by: Claude:claude-opus-5-5

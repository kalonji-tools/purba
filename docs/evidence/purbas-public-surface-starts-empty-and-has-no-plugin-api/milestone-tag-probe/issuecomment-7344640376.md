## Probe: milestones and the change that added the tag

Run on 2026-12-02T11:57:21Z.

```console
$ gh api 'repos/kalonji-tools/purba/milestones?state=all' -q length
0
$ gh pr view 1355 --json number,state,milestone,closingIssuesReferences -q '"\(.number) \(.state) milestone=\(.milestone) closes=\([.closingIssuesReferences[].number])"'
1355 MERGED milestone=null closes=[1350]
```

The repository holds no GitHub milestone, open or closed. The pull request that closed [A test carries a tag in a # purba: tag[…] comment, and tag(…) picks it](https://github.com/kalonji-tools/purba/issues/1350) merged with no milestone.

Assisted-by: Claude:claude-opus-5-5

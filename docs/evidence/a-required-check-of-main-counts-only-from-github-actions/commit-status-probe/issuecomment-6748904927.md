## The pin, measured

A commit status that the agent account posts meets a required check that names no app. Once the check names app 15368, the same status no longer meets it.

`protect-main` also requires one approval, and that rule keeps a pull request `BLOCKED` whatever the checks hold. So the reads ran on a sandbox: the ruleset `probe-814` on the branch `probe/814-base` at `main`, which required `Sign-off` and nothing else. The probe [#884](https://github.com/kalonji-tools/purba/pull/884) changed no file. Each read is GraphQL `mergeStateStatus`. The status is posted with `POST /repos/kalonji-tools/purba/statuses/<sha>` and context `Sign-off`.

```
no ruleset                                  UNSTABLE  (non-required checks failed; mergeable)
probe-814: {"context":"Sign-off"}
  a  status success (agent)                 UNSTABLE
  b  status pending (agent)                 BLOCKED    the ruleset is live
  c  status success (agent)                 UNSTABLE   the agent's status meets the check
probe-814: {"context":"Sign-off","integration_id":15368}
  d  same status                            BLOCKED
  e  fresh status success (agent)           BLOCKED    the agent's status meets it no more
```

GraphQL `StatusContext.isRequired(pullRequestNumber:)` read `true` both before and after the pin of `protect-main`. It matches the name only, so it tells the two apart in neither case.

`protect-main` now reads back:

```
$ gh api repos/kalonji-tools/purba/rulesets/22774939 --jq '.rules[] | select(.type == "required_status_checks") | .parameters.required_status_checks'
[{"context":"Sign-off","integration_id":15368},{"context":"Quality","integration_id":15368},{"context":"Build","integration_id":15368}]
```

Not measured: a merge attempt, because the agent does not merge.
#884 is closed unmerged, and both probe branches are deleted. The sandbox ruleset is deleted by the person.

Assisted-by: Claude:claude-opus-5-5

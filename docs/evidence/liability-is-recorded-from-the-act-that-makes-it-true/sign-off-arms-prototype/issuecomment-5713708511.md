## Arm E: a review approval survives a push that does not change the tree

This removes the reason for the second human click.

`dismiss_stale_reviews_on_push` is `true` on the ruleset, and the design needed a workflow to append a trailer **after** the approval it is derived from. The expectation was that the push would dismiss that approval and deadlock the merge. It does not.

Measured on a mirror of purba's ruleset: `required_approving_review_count: 1`, `dismiss_stale_reviews_on_push: true`, `allowed_merge_methods: ["rebase"]`.

| push | actor | tree | review state after |
|---|---|---|---|
| amend, trailer only | `github-actions[bot]` | `93acb74` to `93acb74`, unchanged | **APPROVED** |
| **content change** | `snregales-agent` | `93acb74` to `92c3e82`, **changed** | **DISMISSED** |
| amend, trailer only | `snregales-agent` | `92c3e82` to `92c3e82`, unchanged | **APPROVED** |

**The middle row is the control.** Dismissal fires in this setup, so the two survivals are not an inert ruleset. The third row isolates the actor from the tree: a non-bot account performing the same tree-preserving amend also keeps the approval.

**The rule is the tree, not the commit.** GitHub also re-pointed the approval's `commit_id` at the amended head rather than leaving it on the commit that was read.

### What it changes

A single review approval is enough.

```
checks pass
  the code owner approves, once
  the sign job reads the approval, appends the acceptance trailer, pushes
  the approval survives, because the tree did not change
  the sign job posts its own check run against the new SHA
  merge
```

The `signoff` environment and its separate approval are no longer needed.

**The acceptance record moves out of the committer field and into the message.** The committer field is legitimately the agent's, because the agent makes the commit, and a rebase merge overwrites it with whoever merged. An `Accepted-by:` trailer states the same fact without spending a field that already means something.

### Conditions and costs, all measured

1. The sign job **must** post its own check run against the amended SHA. The amended head carries zero check runs.
2. The job **cannot** run on a pull request from a fork. The push is refused with `403`, and `maintainer_can_modify` does not change that.
3. ⚠️ **The environment approval was the only act in this repository that the agent could not perform.** Removing it means no mechanism separates the code owner from the agent that holds the code owner's credentials. The code owner accepts that trade knowingly. The record must state it rather than imply a separation that does not exist.

## Prototype results: arms A, B, C and D

Run 2026-09-17 in a throwaway repository, `snregales/purba-proto-fork-token`. It exists because purba cannot produce the control: both accounts here are OWNER or COLLABORATOR on purba, and the question needs a contributor with no write access. The throwaway is owned by the human, and the agent account is not a collaborator on it.

| control | value |
|---|---|
| agent permission on the throwaway | `pull` only, `push=false` |
| `author_association` on the first fork pull request | `NONE` |

### Arm A. A fork pull request receives a read-only token

| | |
|---|---|
| verdict | **the token is read-only** |
| error | `403 Resource not accessible by integration` |
| declared in the workflow | `pull-requests: write`, `issues: write` |
| comments actually written | 0 |

The claim in `signoff.yml` holds. It was read from documentation before. It is measured now.

**A second gate exists and the workflow header does not name it.** The first run reported `conclusion: action_required` and **produced zero check runs**. GitHub refuses to start a workflow for a first-time contributor until a maintainer approves the run. The merge is still refused, because a required context that never appears cannot pass. The refusal happens earlier than the header describes, and for a different reason.

⚠️ `author_association` changed from `NONE` to `CONTRIBUTOR` after the first pull request merged, and the second fork pull request ran without that gate.

### Arms B and C. The trailer survives, and the committer becomes the merger

One rebase merge of the fork pull request.

| field | before merge | on `main` |
|---|---|---|
| commit | `78da310` | `883172b` |
| **tree** | `d17a7cc` | **`d17a7cc`** |
| author | `snregales-agent` | `snregales-agent` |
| **committer** | `snregales-agent` | **`Sharlon N. Regales <31469087+snregales@users.noreply.github.com>`** |

The `Signed-off-by:` and `Assisted-by:` trailers survived byte for byte, and they parse as trailers rather than as text:

```
SOB=[Sharlon N. Regales <31469087+snregales@users.noreply.github.com>]
AB=[Claude:claude-opus-5]
```

**The merged commit is not signed.** `verified=false`, `reason=unsigned`, no signature present. GitHub does not sign what a rebase merge replays, so a signature is not available as a third place to record anything.

⚠️ **Not measured:** `main` never moved during this run, so the case the record describes, where rebasing onto a moved `main` rebuilds the tree, is untested. The pull request also carried one commit, and the commit was made through the API, so author and committer were identical before the merge.

### Arm D. A workflow can write the trailer, on a same-repo pull request only

| | same-repo | fork |
|---|---|---|
| the workflow appends a trailer and pushes | **succeeded** | **refused**, exit 128 |
| error | | `Permission to ... denied to github-actions[bot]`, `403` |
| `maintainer_can_modify: true` set on the pull request | | **does not help** |

That flag grants a person push access to a fork branch. It does not grant the Actions token.

The trailer lands on a same-repo branch:

```
chore: same-repo probe

Signed-off-by: Sharlon N. Regales <31469087+snregales@users.noreply.github.com>
Accepted-by: a-person <31469087+snregales@users.noreply.github.com>
```

**Two conditions, both measured.**

1. ⚠️ **The amended head carries zero check runs.** The old head held `probe: success` and `sign: success`. The new head held nothing. A required context evaluates against the head, so the job must post its own check run against the SHA it just created, or the merge is refused forever.
2. ⚠️ **The push does not loop.** It created a run whose actor is `github-actions[bot]`, and that run reported `action_required` and never executed.

### What this changes

**The job that writes the trailer after sign-off is restored to the design.** It was removed on the claim that a workflow cannot write the trailer. The measured claim is narrower: it cannot do so on a fork. It works for every pull request this repository has had.

⚠️ **The mechanism covers insiders and not outside contributors**, which is the inverse of the threat model. How purba accepts an outside contribution is a separate question, and it gets its own issue.

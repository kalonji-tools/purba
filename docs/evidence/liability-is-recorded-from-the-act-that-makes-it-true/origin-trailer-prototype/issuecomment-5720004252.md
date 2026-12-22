## Prototype: the mechanism is measured, and neither candidate won as written

Run 2026-09-17 in `snregales/purba-proto-fork-token`. Its ruleset mirrors `protect-main`, and ⚠️ **the bypass actor list was empty throughout and is still empty**, so every refusal below is real. Four arms, PRs 17 to 20. The workflow under test is purba's shipped `sign.yml`, copied onto each branch; the two files differ only in comments.

Every arm carries purba's commit shape: author `snregales-agent`, committer the human.

### The arms

| arm | what it tested | result |
|---|---|---|
| **A** | an ordinary job named `Origin` holds a second required context | ❌ **DEADLOCK, as predicted** |
| **A2** | the `sign` job posts `Origin` itself, on the SHA it creates | ✅ releases the merge |
| **B** | the `sign` job refuses **before** rewriting | ✅ refuses, and names the commit |
| **B2** | control: the same refusal, every commit signed | ✅ passes, both trailers land |

### ⚠️ Arm A — the deadlock is real, and it is permanent

`Origin` was added to the ruleset. Before the approval, on head `4e9f60c`:

```
Decision-record thread=success   sign=success   Origin=success   state=blocked
```

The approval fired. The sign job rewrote the branch and force-pushed. On the new head `44c111b`:

```
Sign-off=success                 state=blocked
```

⚠️ **`Origin` is gone, and nothing can put it back.** The bot's push produced **two `pull_request` runs, both `action_required`, with zero jobs** — one for each workflow. GitHub does not start a workflow from an event its own token caused. The state stayed `blocked` for the whole observation and no further event can arrive.

**So a required context cannot be held by an ordinary job on this repository.** This is arm G's shape, reached by a different route.

### Arm A2 — the sign job can carry both, but it should not

Moving the `Origin` post inside the sign job works. On the rewritten head `4a61dcc`: `Sign-off=success Origin=success`, and the state left `blocked`.

⚠️ **It is still the wrong design, for a reason the spec did not foresee.** The post happens **after** the rewrite. So an unsigned branch is rewritten, force-pushed, and given `Accepted-by:` on every commit **before** anything notices the origin trailer is missing. In my arm A2 file `Sign-off` was posted as success on that same run. **Acceptance would be recorded on a contribution whose right to be submitted was never certified.** That inverts the order the record exists to protect.

### Arm B — refusing before the rewrite

One commit of two carried no trailer. On approval the job failed, the head **did not move**, no force-push happened, `Sign-off` was never posted, and the state stayed `blocked`.

The log names the right commit, and only that one:

```
##[error]these commits carry no Signed-off-by trailer, so this branch cannot be accepted:
677e32c chore: arm B second commit, NOT signed
```

⚠️ **Defect found in my own draft: the commit list reaches the log and not the annotation.** GitHub takes only the `::error::` line itself into the annotation, so a reviewer reading the checks panel sees the sentence and no commits. Acceptance criterion 2 is **not** met by an `echo` after the error line. The list must sit inside the `::error::` line, with `%0A` between entries.

### Arm B2 — the control, so arm B is not passing vacuously

Same workflow, both commits signed. The refusal did not fire, the rewrite ran, `Sign-off` was posted, and the state left `blocked`. Read back from the rewritten branch:

| commit | `Signed-off-by:` | `Accepted-by:` |
|---|---|---|
| `7fa0e66` | present | present |
| `eb26bdc` | present | present |

⚠️ **`git commit --amend` preserves the origin trailer** while adding the acceptance one. That was assumed and is now measured.

### What this chooses

**Refuse inside the sign job, and add the ordinary job back as an advisory check that is not required.**

| | |
|---|---|
| the gate | the `sign` job refuses before it rewrites. One required context, **no ruleset change** |
| early feedback | the ordinary `Origin` job runs on every push and stays **out** of the required list, so it can never deadlock |
| the rule's text | one shared script both call, so the rule is written once |

This was not one of the two options in the spec. It is what the measurements leave standing: arm A kills the required ordinary job, arm A2 kills posting acceptance before checking origin, and arm B costs only the feedback that the advisory job restores.

### Provenance

| claim | tier |
|---|---|
| every check-run name, conclusion, head SHA, `mergeable_state` and trailer read-back above | **measured this session** |
| the bot's push starts no workflow | **measured** — two `action_required` runs with zero jobs |
| the annotation drops everything after the `::error::` line | **measured** on arm B |
| a fork pull request's behaviour under this design | **not measured**, and #102 owns it |

### Still unmeasured

- The advisory-plus-gate combination as one file. Both halves are measured; the pair is not.
- The `%0A` annotation fix.
- Anything on a pull request from a fork.

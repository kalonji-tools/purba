## Five prototypes, measured 2026-09-18

The question is how an outside contribution reaches `main` with an acceptance record.
A workflow cannot write to a fork. Each arm below attacks a different part of that limit.

Two repositories hosted the work. purba cannot host it, because a control needs an account without write access here.

| repository | arms |
|---|---|
| `snregales/purba-proto-fork-token` (user-owned) | A, B, D |
| `kalonji-tools/purba-proto-merge-queue` (org-owned) | C |

### Result

| arm | what it tests | result |
|---|---|---|
| **A** | a base-repo job posts the required check on a fork head | **works** |
| **D** | the maintainer writes the trailer onto the fork branch | **works** |
| **B** | a job mirrors the branch inside, then opens a second pull request | **refused** |
| **C** | a `merge_group` job rewrites the merge-queue branch | **refused** |
| **E** | the contributor pushes to `contrib/**` in this repository | not measured |

**Arms A and D together make a path that works.** The other two are closed by measurement.

---

## Arm A: the required check crosses the fork boundary

A job on the `pull_request_target` event holds a token for this repository, not for the fork.
That token cannot push to the fork. It can post a check run.

| probe | exit |
|---|---|
| `GET /repos/{base}/commits/{fork_head_sha}` | `0` |
| `POST /repos/{base}/check-runs` with `name=Sign-off`, `head_sha={fork_head_sha}` | `0` |

The first probe shows that a fork and its parent share one object store.
The base repository reads the fork's commit by SHA.

The second probe shows that the required status check can report on a commit that lives on a fork.
The check appeared on the pull request. The ruleset accepted it.

**This removes the first obstacle. The gate can report on a fork pull request.**

---

## Arm D: the maintainer writes the trailer, and a job judges it

`#80` records that `maintainer_can_modify: true` "does not help".
That statement is correct for the Actions token and incorrect for the person.

**The maintainer pushed to the contributor's fork branch three times. Every push succeeded.**

| head | tree | `Accepted-by:` value | check | review |
|---|---|---|---|---|
| `e5c3f81` | `aa9dda06` | wrong account id | not written | `APPROVED` |
| `b821b50` | `aa9dda06` | two trailers, one wrong | **failure** | `APPROVED` |
| `2dfe063` | `aa9dda06` | one correct trailer | **success** | `APPROVED` |

The tree is the same on all three commits. **The approval survived every push.**
GitHub moved the review onto each new head. This repeats the measurement on `#80` in the configuration that matters.

The verifier reads the approval from `GET /pulls/{n}/reviews`. It compares that approval against each commit.
Verbatim output of the refusal:

```
D3 want=Accepted-by: snregales <31469087+snregales@users.noreply.github.com>
D3 commit b821b50 accepted='snregales <1+snregales@users.noreply.github.com>snregales <31469087+snregales@users.noreply.github.com>' signed='snregales-agent <231352064+snregales-agent@users.noreply.github.com>'
D3 conclusion=failure b821b50:acceptance-mismatch
```

Verbatim output of the acceptance:

```
D3 want=Accepted-by: snregales <31469087+snregales@users.noreply.github.com>
D3 commit 2dfe063 accepted='snregales <31469087+snregales@users.noreply.github.com>' signed='snregales-agent <231352064+snregales-agent@users.noreply.github.com>'
D3 conclusion=success
```

### The order of acts

```
contributor   pushes commits that carry Signed-off-by:
maintainer    approves the pull request
maintainer    runs one local command:
                read the approval, write Accepted-by:, force-push to the fork
workflow      verifies the trailer against the approval, posts Sign-off
              merge
```

### What this changes about the mechanism

The current `sign` job writes the trailer. A reader trusts the trailer because a workflow wrote it.
On this path a person writes the trailer and a workflow refuses every value that disagrees with the approval.
The guarantee comes from the refusal, not from the authorship.

`#80` lists this downside: "the mechanism reports its own required check, and a pull request can change the mechanism".
**That downside does not apply here.** A `pull_request_target` job runs the base branch's copy of the workflow.
A fork cannot change the code that judges it. The `sign` job runs the head's copy and does not have this property.

### What stops arm D

| condition | effect |
|---|---|
| the contributor clears "Allow edits from maintainers" | the maintainer cannot push. The path stops. |
| the fork belongs to an organization | GitHub does not offer the option |
| `strict_required_status_checks_policy` is `true` | see below |

The prototype pull request reports `mergeStateStatus: BEHIND`.
An update to the branch changes the tree. A changed tree dismisses the approval. The trailer comes from that approval.
This is the `update-branch` behaviour recorded on `#103`. It is not new to forks. A fork meets it on every contribution.

---

## Arm B: a workflow cannot open the mirror pull request

A job on the `pull_request_target` event moved the fork's commits into this repository.

| probe | exit |
|---|---|
| `git fetch origin refs/pull/22/head` | `0` |
| `git push origin pr-head:refs/heads/accepted/pr-22` | `0` |
| `gh pr create --head accepted/pr-22` | `1` |

The branch `accepted/pr-22` holds the contributor's commit at its original SHA.
The third probe failed. Verbatim:

```
GitHub Actions is not permitted to create or approve pull requests (createPullRequest)
```

One repository setting controls this. The REST field is `can_approve_pull_request_reviews`.
The interface names it "Allow GitHub Actions to create and approve pull requests".
**The same setting grants both powers.** It is `false` on purba today.

purba derives the acceptance record from an approval.
A setting that lets a workflow approve a pull request makes that record forgeable by a workflow.

**Arm B costs more than it returns. A maintainer can open the mirror pull request by hand instead, at the same cost as arm D and with two pull requests instead of one.**

⚠️ This kill is documented, not measured. The setting was not changed. To measure it, a workflow must hold the power to approve a pull request, and the repository must then keep that power until the setting is changed back.

---

## Arm C: the merge queue refuses the rewrite

A merge queue builds the pull request's commits onto a branch in this repository.
That branch is `gh-readonly-queue/{base}/pr-{n}-{sha}`. A `merge_group` job runs against it.

**The rule is not available on a user-owned repository.** The user-owned throwaway returned:

```
{"message":"Validation Failed","errors":["Invalid rule 'merge_queue': "],"status":"422"}
```

purba is organization-owned and accepts the rule. A disabled ruleset on a branch that does not exist confirmed this, and was then deleted.
The arm therefore ran in a new organization-owned repository.

| probe | exit |
|---|---|
| `POST /git/refs` for an ordinary branch, from the `merge_group` job | `0` |
| `git rebase` that adds `Accepted-by:` to the queued commit | `0` |
| `git push` of the result to the queue branch | **`1`** |

The token holds write permission. The first probe proves it.
The push to the queue branch is refused. Verbatim:

```
! [remote rejected] HEAD -> gh-readonly-queue/main/pr-1-2b14b90bf8164329bf7f9792e6c40d9749e6b5f3 (protected branch hook declined)
```

The queue then merged the commit it built. `main` holds `d0f1d48`. That commit carries no `Accepted-by:` trailer.
**A `merge_group` job cannot change what the queue merges.**

One further measurement: the queue rebase sets the committer to the account that queued the pull request.

```
C1 commit d0f1d48 author=snregales-agent committer=Sharlon  N. Regales subject=chore: a change for the queue to build
```

The committer field carries the same fact a rebase merge carries. The queue adds nothing to a trailer.

---

## Arm E: not measured

A ruleset can confine an account to one branch prefix.
The API accepted a ruleset with `include: ["~ALL"]` and `exclude: ["refs/heads/contrib/**"]`, with `creation`, `update` and `deletion` rules.
The ruleset was then deleted, because it also refuses the push that arm B makes.

The grant itself was not made. An account that can push can also approve a pull request.
purba derives the acceptance record from an approval. This cost belongs to the decision, not to the mechanism.

---

## Other measurements

**The first-time-contributor gate cannot be switched off.** `approval_policy` accepts three values only:
`first_time_contributors_new_to_github`, `first_time_contributors`, `all_external_contributors`.
purba holds `first_time_contributors`. The loosest value still stops an account that is new to GitHub.
The issue asks whether to relax this setting. **The setting has one step of slack and no "off".**

**A workflow needs time before its first event.** `arm-d.yml` reached `main` at 08:37Z.
An approval at 08:52Z started `sign.yml` and did not start `ArmD`. A review event at 08:54Z started both.
This is registration delay. It is not a property of the triggers.

**`git commit --trailer` writes a second line when the value differs.** The branch carried two `Accepted-by:` trailers.
`git -c trailer.Accepted-by.ifExists=replace` did not remove the first one.
The maintainer's local command must remove the existing trailer before it writes a new one.
`CONTRIBUTING.md` already states this hazard for `Signed-off-by:`. It applies to the acceptance trailer too.

---

## What is still not measured

| claim | state |
|---|---|
| a contributor with `author_association: NONE` reaches the same result | not measured. The account holds `CONTRIBUTOR`, because it has merged pull requests in the throwaway. |
| the acceptance trailer survives the rebase merge on this path | not measured here. `#80` measured it for a branch in this repository. |
| the "create and approve" setting grants approval to a workflow | documented, not measured |
| "Allow edits from maintainers" is absent on an organization-owned fork | documented, not measured |

---

## What this issue must still decide

1. **Does purba accept a fork pull request?** A path exists. The path stops if the contributor clears one checkbox, or if the fork belongs to an organization.
2. **Who writes the acceptance trailer on that path?** A person writes it and a workflow refuses every wrong value. This differs from what `CONTRIBUTING.md` states today.
3. **What does `CONTRIBUTING.md` tell an outside contributor?** `sign.yml` already says "purba takes your contribution another way: see CONTRIBUTING.md". `CONTRIBUTING.md` does not state that way.
4. **Does the first-time-contributor gate move one step?** It cannot move further than one step.

## Residue

| item | state |
|---|---|
| `snregales/purba-proto-fork-token` | live. Pull request 22 open, arm workflows on `main`. |
| `kalonji-tools/purba-proto-merge-queue` | live. Created for arm C. Holds the refused push in run `35328281269`. |
| `kalonji-tools/purba` ruleset `zz-merge-queue-availability-probe` | deleted after the probe |

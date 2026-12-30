# An outside contribution is applied, not merged

## Context and Problem Statement

purba is public and `allow_forking` is `true`, so a pull request from a fork is the path an outside contributor takes.

[Liability is recorded from the act that makes it true](liability-is-recorded-from-the-act-that-makes-it-true.md) records acceptance as a trailer that a workflow writes from the approval.
That workflow holds a read-only token on a pull request from a fork, so it cannot write the trailer there.
A gate finishing starts the same workflow from `main`, where the token is this repository's own.
There the `sign` job skips the fork by its own `if:`, and does not rely on the token.
Either way the required status check is never posted.

The pull request therefore cannot merge.
`sign.yml` tells the contributor that purba takes their contribution another way, and points to `CONTRIBUTING.md`.

[How does purba accept a contribution from a fork?](https://github.com/kalonji-tools/purba/issues/102) holds the prototypes of what a workflow can and cannot do across the fork boundary.
Their measurements are in [issuecomment-5727881253.md L3-L23](../evidence/an-outside-contribution-is-applied-not-merged/fork-contribution-prototypes/issuecomment-5727881253.md).

| fact | source |
|---|---|
| four of five prototypes measured what a workflow can and cannot do across the fork boundary, and the fifth, arm E, was not measured | [issuecomment-5727881253.md L15-L23](../evidence/an-outside-contribution-is-applied-not-merged/fork-contribution-prototypes/issuecomment-5727881253.md) |
| "Allow edits from maintainers" is absent on a fork that an organization owns; GitHub documents this, and purba did not measure it | [issuecomment-5727881253.md L216, L221](../evidence/an-outside-contribution-is-applied-not-merged/fork-contribution-prototypes/issuecomment-5727881253.md) |
| a workflow on a pull request from a fork holds a read-only token, and the same push from a branch of the repository succeeds | [issue-102.md L11, L13-L15](../evidence/an-outside-contribution-is-applied-not-merged/fork-contribution-prototypes/issue-102.md) |

## Considered Options

- **Merge the pull request from the fork and write no acceptance trailer.** A record with a documented hole has to be read beside its documentation before a reader can trust it. The risk this mechanism was built against sits outside this repository.
- **Let a workflow write the trailer on the fork.** A measurement shows that the token is read only there whatever `permissions:` declares, and `maintainer_can_modify` grants an account rather than the Actions token.
- **Let a merge queue build the commits here, and have a job rewrite them.** A measurement shows that the queue branch refuses the push with `protected branch hook declined`, and the queue then merges the commit it built.
- **Have a workflow mirror the branch and open the pull request.** A workflow opens a pull request only where the repository allows Actions to create and approve them, and that is one setting rather than two. Acceptance is derived from an approval here, so a workflow that can approve voids the record it would write.
- **Give the contributor write access to one branch prefix.** Write access also carries the power to approve a pull request.
- **Have the maintainer write the trailer onto the fork branch, and a job verify it against the approval.** purba measured it, and it works. purba does not take it. It stops when the contributor clears "Allow edits from maintainers". That option is absent on a fork that an organization owns, so it cannot stand alone.

  If purba kept it beside the applied branch, a maintainer would have two paths. The better of the two fails on a condition purba does not control. A contributor who wants the merge that GitHub records would take this up.

## Decision Outcome

**Reach:** [pull request](../../CONTEXT.md#pull-request) [commit message](../../CONTEXT.md#commit-message) `scripts/apply-fork-contribution.sh` `.github/workflows/sign.yml` `.github/scripts/write-acceptance-trailer.sh` `/.config/tasks.toml` `/CONTRIBUTING.md`

**Area:** workflow

**An outside contribution is applied to a branch in this repository, and the pull request from the fork is a proposal.**
This path needs no new mechanism, because the branch is an ordinary branch here and the gate treats it as one.

| | |
|---|---|
| the pull request from the fork | a proposal, and it never merges |
| what merges | `accepted/pr-<n>` in this repository |
| who applies it | a maintainer, with `scripts/apply-fork-contribution.sh` |
| who opens `accepted/pr-<n>` | the account that opens pull requests here, and never a code owner |
| the author field | the contributor's, unchanged |
| `Signed-off-by:` | the contributor's, unchanged |
| `Accepted-by:` | written by the `sign` job from the approval, as on any branch |

**The script refuses before it writes anything.**

It refuses a code owner, because GitHub refuses a self-approval and a code owner who opens the branch leaves a pull request nobody can approve.
It refuses a branch whose commits carry no origin trailer.
It refuses a branch that adds a merge commit, because every branch in this repository refuses one.
It refuses a contribution that names no issue here with a closing keyword, because the pull request that merges must close one.

That second refusal is the only certain reading of the origin rule on this path.
A first-time contributor's workflow run waits for approval and writes no check at all.
The `sign` job reads the approval before it reads the trailers, so it writes nothing on a branch nobody approved.

**A closing keyword links an issue and never a pull request.**
When the script opens the pull request from `accepted/pr-<n>`, its body closes each issue of this repository that the contribution names with such a keyword.
The maintainer closes the contribution after the merge, and the script prints the command that does it.

**Downside:**

- **The contributor's pull request closes and does not merge.** GitHub records no merge against their account.
- **Each outside contribution costs the maintainer two acts.** One command applies the work, and one closes the contribution after the merge.
- **Nothing runs the script.** A maintainer who does not use it carries in work that no gate read.
- **Until the `sign` job rewrites the commits, the fork pull request and `accepted/pr-<n>` are one commit.** A check run belongs to a SHA, so the mirror's green gates appear on the fork pull request. Each gate is honest, and the display is not.
- **Applying a contribution raises what its code can do.** A pull request from a fork runs a workflow with a read-only token. The job that holds this repository's own token skips such a pull request. A branch here runs a workflow with this repository's own token, from the head of the pull request and before anyone approves it. The workflows that hold that token run code from `.github/`, and source helpers from `scripts/`. A contribution that changes either directory can therefore gain that token the moment the maintainer applies it.

  The script warns and names each such file. It does not refuse, because a refusal would close this path to every contribution that improves the gate. `main` is unreachable from there, because its ruleset admits no bypass actor.

## Confirmation

**A pull request from a fork cannot merge.**
The `fork` job of `sign.yml` refuses it.
The `sign` job, which posts `Sign-off`, skips it.
The ruleset requires `Sign-off`, and its `bypass_actors` is empty.
Measured: `gh pr merge --admin` on such a pull request returns `Repository rule violations found` and merges nothing.

**Nothing requires the script.**
The act it would check is the maintainer's own, and no check reaches it.

Read the result back on the applied branch with `git log --format='%(trailers:key=Accepted-by)' <base>..HEAD`, which parses the trailer and does not match it as text.

⚠️ A contributor whose `author_association` is `NONE` was not measured.
Two accounts cannot hold the three roles this path needs at once, and the path reads no such field.

## Evidence

- **[fork-contribution-prototypes](../evidence/an-outside-contribution-is-applied-not-merged/fork-contribution-prototypes/).** The agent's question of [How does purba accept a contribution from a fork?](https://github.com/kalonji-tools/purba/issues/102) and its measurements of the prototypes, as they read on 2026-09-17 and 2026-09-18. The question shows, from a throwaway repository, that a workflow cannot push a trailer to a fork branch. The measurements run four of five arms in two repositories outside purba, and two of them work.

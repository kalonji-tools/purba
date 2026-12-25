# The author runs a claim walk on its own draft before it posts it

## Context and Problem Statement

The post pass reads the claims of a pull request body and a design spec after the author posts them.
A trial measured a walk of each claim by the author, before it posts the draft.
The trial put that walk in a copy of `~/.claude`, outside purba.

| fact | source |
|---|---|
| the post pass reads the pull request body and the design spec, in a context that did not write the change | [`a-claim-links-what-decides-it.md` L65 at `ec981eba`](https://github.com/kalonji-tools/purba/blob/ec981eba23f29cfb209de3d4fca895453a583b2d/docs/decisions/a-claim-links-what-decides-it.md?plain=1#L65) |
| the builds with the walk cost 14.2% less than the builds without it | [issuecomment-8061218368.md L3](../evidence/the-author-runs-a-claim-walk-on-its-own-draft-before-it-posts-it/claim-walk-trial/issuecomment-8061218368.md) |
| over the 12 trials of the fixture, the walk saves 7.3%, and the bar is 13% | [issuecomment-8061218368.md L3, L11](../evidence/the-author-runs-a-claim-walk-on-its-own-draft-before-it-posts-it/claim-walk-trial/issuecomment-8061218368.md) |
| a lever passes the bar at a measured saving of 13% or more over 12 trials in each arm, a one-sided test at 5% | [issuecomment-7311815831.md L8](../evidence/the-author-runs-a-claim-walk-on-its-own-draft-before-it-posts-it/the-bar/issuecomment-7311815831.md) |
| the builds with the walk deliver 16 of 16 counted known items | [issuecomment-8061218368.md L11](../evidence/the-author-runs-a-claim-walk-on-its-own-draft-before-it-posts-it/claim-walk-trial/issuecomment-8061218368.md) |
| the first post pass finds 109 breaches with the walk, and 109 without it | [issuecomment-8061218368.md L20](../evidence/the-author-runs-a-claim-walk-on-its-own-draft-before-it-posts-it/claim-walk-trial/issuecomment-8061218368.md) |
| the line of the trial names the design spec, the pull request body and the rows of a record | [line.md L4 at fe52bc7c](../evidence/the-author-runs-a-claim-walk-on-its-own-draft-before-it-posts-it/claim-walk-arm/line.md) |
| the trial put a skill and one line in each trial's copy of `~/.claude`, and the main session called the skill, and no agent called it | [issuecomment-8061218368.md L17](../evidence/the-author-runs-a-claim-walk-on-its-own-draft-before-it-posts-it/claim-walk-trial/issuecomment-8061218368.md) |
| `docs/agents/` holds the steps of the post pass and of the test critique, and a line of `AGENTS.md` says when to run each | [`AGENTS.md` L40, L43 at `ec981eba`](https://github.com/kalonji-tools/purba/blob/ec981eba23f29cfb209de3d4fca895453a583b2d/AGENTS.md?plain=1#L40-L43) |
| a rule somebody acts on lands in a tracked file before its issue closes | [`a-change-is-specified-before-it-is-built.md` L68 at `ec981eba`](https://github.com/kalonji-tools/purba/blob/ec981eba23f29cfb209de3d4fca895453a583b2d/docs/decisions/a-change-is-specified-before-it-is-built.md?plain=1#L68) |

## Considered Options

- **No claim walk, as on `main`, because its saving is under the bar.** The bar tells whether the trials prove a saving. The walk delivered each counted known item. The first post pass found as many breaches with the walk as without it.
- **The walk lives in a `~/.claude` outside purba, as in the trial.** Only the machine that holds it runs the walk. A rule somebody acts on lands in a tracked file.

## Decision Outcome

**Reach:** [design spec](../../CONTEXT.md#design-spec) [pull request](../../CONTEXT.md#pull-request) `docs/decisions/*.md` `docs/agents/claim-walk.md` `/AGENTS.md` `/CONTEXT.md`

**Area:** writing

**The author runs a [claim walk](../../CONTEXT.md#claim-walk) on its own draft before it posts it.**
The builds with the walk cost less, and the walk delivered each counted known item.

- **The walk reads the design spec, the pull request body, and the rows that a change adds to a record.** The line of the trial named these texts. [A claim links what decides it](a-claim-links-what-decides-it.md#decision-outcome) also reaches the issue body and the post pass, and the walk leaves them out.
- **The context that wrote the draft walks its claims.** In the trial, the main session called the skill, and no agent called it. The [post pass](../../CONTEXT.md#post-pass) still reads the claims in a context that did not write them.
- **[`docs/agents/claim-walk.md`](../agents/claim-walk.md) holds the steps, and `AGENTS.md` says when to run them.** purba keeps the steps of the post pass and of the test critique the same way.

**Downside:**

- **The saving can be noise.** A saving under the bar does not stand out from the spread between trials. Each session in purba still reads the line in `AGENTS.md`.
- **No trial measured the form that purba carries.** The trial gave the steps as a skill, and their line in a `CLAUDE.md`.
- **Nothing shows that the walk ran.** The walk adds no text to the pull request.

## Confirmation

No command checks this rule, and nothing in the pull request shows that the walk ran.

[Does a session run the claim walk on its own draft before it posts it?](https://github.com/kalonji-tools/purba/issues/1813) decided the rule.
[A claim links what decides it](a-claim-links-what-decides-it.md#decision-outcome) holds the rule that the walk checks.

## Evidence

- **[claim-walk-trial](../evidence/the-author-runs-a-claim-walk-on-its-own-draft-before-it-posts-it/claim-walk-trial/).** The agent's answer to [How much does a build with a claim walk save over one without, with the same known items found?](https://github.com/kalonji-tools/purba/issues/1773), as it read on 2026-12-25. It prices each trial with the walk and without it.
- **[claim-walk-arm](../evidence/the-author-runs-a-claim-walk-on-its-own-draft-before-it-posts-it/claim-walk-arm/).** The line that the arm of the trial adds to each trial's `CLAUDE.md`. The agent copied it from `proto/1773/fixture/arms/claim-walk/line.md` at `fe52bc7c` with `git show`.
- **[the-bar](../evidence/the-author-runs-a-claim-walk-on-its-own-draft-before-it-posts-it/the-bar/).** The agent's answer to [Which bar must a lever clear, and on which recorded work is it measured?](https://github.com/kalonji-tools/purba/issues/1369), as it read on 2026-12-01. It sets the bar and the fixture of each trial.

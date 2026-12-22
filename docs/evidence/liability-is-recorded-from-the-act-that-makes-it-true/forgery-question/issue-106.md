## Question

**Can an act by a person be made impossible for that person's agent to forge?**

Everything purba records about a person is a string the agent can write. The author field, the committer field, and every trailer. A cryptographic signature is the only candidate that is not, because it needs a key rather than a string.

## Why this is open

[The liability record](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/liability-is-recorded-from-the-act-that-makes-it-true.md) grades one row and does not hide it:

> | a person is distinguishable from their agent | **none, and this is deliberate** |

[#105](https://github.com/kalonji-tools/purba/issues/105) adds a check on the origin trailer. That check proves a trailer is present. **It cannot prove a person wrote it.** Both tickets therefore stop at the same wall, and this one owns the wall.

⚠️ The identity model is **not** in question here. [#38](https://github.com/kalonji-tools/purba/issues/38) stands: the author field names whoever wrote the commit, so the agent authors what the agent writes. This ticket asks only whether an act can be made unforgeable.

## Measured 2026-09-17

| | |
|---|---|
| commits on `main` carrying a signature (`%G?`) | **0 of 27**, every one `N` |
| signing configuration on the maintainer's machine | none |
| `required_signatures` rule on `protect-main` | absent |

⚠️ **`.github/workflows/sign.yml` destroys a signature.** It runs `git rebase --exec` with `git commit --amend` over every commit on every branch. An amend makes a new commit object. The job holds no key, so nothing signs again.

⚠️ **GitHub breaks it a second time at the merge.** Its own documentation states that Rebase and Merge adds commits *"without commit signature verification"*. So a rule requiring signed commits and purba's merge method cannot both stand.

⚠️ **A signature proves key custody, not authorship.** GitHub says so in its vigilant-mode table: when the author is not the committer, *"the commit signature doesn't guarantee the consent of the author"*. And a key that sits unprotected on the machine the agent runs on is a key the agent can use. **The separation comes from the key being unusable by the agent, never from signing as such.**

Prior art is on [#50](https://github.com/kalonji-tools/purba/issues/50). Signing is the only row in its comparison table marked not forgeable, and it is also the row that proves the least about who wrote the code.

## What must be decided

- **Whether purba wants this at all.** A recorded "no" is a complete answer, and it closes the row honestly instead of leaving it blank.
- **Where a key could live that the agent cannot reach.** A hardware key needing a touch, or a passphrase typed by a person. Anything else is the same string problem with more ceremony.
- **What happens to the sign job.** Either it signs again with a key, which certifies a robot and proves nothing about a person, or signing stops at the branch and never reaches `main`. Both need writing down.
- **Whether the merge method changes.** Rebase and Merge drops verification. Keeping it means signatures never survive to `main`.
- **What the record admits it cannot do**, if the answer is no.

## Out of scope

- The check on the origin trailer. [#105](https://github.com/kalonji-tools/purba/issues/105) owns it, and is **not** blocked by this ticket.
- Which account authors a commit. [#38](https://github.com/kalonji-tools/purba/issues/38) decided it and this ticket does not reopen it.
- The path a contribution from a fork takes. [#102](https://github.com/kalonji-tools/purba/issues/102) owns it.

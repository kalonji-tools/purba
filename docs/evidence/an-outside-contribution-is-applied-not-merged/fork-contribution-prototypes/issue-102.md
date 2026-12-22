## Question

**How does purba accept a contribution from a fork, given that no workflow can write to one?**

⚠️ This is the gap [Does the sign-off land in git, and in what order do liability, review and merge happen?](https://github.com/kalonji-tools/purba/issues/80) leaves open. That record decides that acceptance is written as an `Accepted-by:` trailer by a workflow, and the mechanism it chooses **cannot run on a pull request from a fork**.

## The problem, measured 2026-09-17

Measured in a throwaway repository, because purba cannot produce the control: both accounts here are OWNER or COLLABORATOR, and the question needs a contributor with no write access. Full results are on [#80](https://github.com/kalonji-tools/purba/issues/80#issuecomment-5713494711).

| | |
|---|---|
| a fork pull request's `GITHUB_TOKEN` | read only, whatever `permissions:` declares |
| a workflow appending a trailer and pushing, same repo | **succeeded** |
| the same push to a fork branch | **refused**, exit 128, `Permission to ... denied to github-actions[bot]` |
| `maintainer_can_modify: true` set on the pull request | **does not help**, it grants a person and not the Actions token |

⚠️ **So the acceptance record exists for insiders and not for outside contributors.** That is the inverse of the threat model #80 was built against. purba is public, `allow_forking` is `true`, and a fork pull request is the contribution path.

⚠️ **A second gate sits in front of the first.** A first-time contributor's workflow run reports `conclusion: action_required` and produces **zero check runs**. The merge is still refused, because a required context that never appears cannot pass. `author_association` moves from `NONE` to `CONTRIBUTOR` after the first merge and the gate stops firing.

## What must be decided

- **Whether a fork pull request merges directly at all.** If it does, it carries no acceptance trailer, and the record must say which contributions carry one and which do not.
- **Whether a maintainer applies the work onto a branch in this repository instead.** The Linux kernel does exactly this, and it is what a chain of custody assumes. The author field keeps the contributor, the committer becomes the maintainer, and the workflow can write the trailer because the branch is no longer on a fork. It costs a manual step for every outside contribution.
- **Whether the first-time-contributor run approval is a cost worth carrying**, or whether it should be relaxed in the repository settings.
- **What an outside contributor is told.** `CONTRIBUTING.md` states what they certify. It does not state how their work reaches `main`.

## Out of scope

The mechanism that writes `Accepted-by:` is decided on #80. This issue decides only the path an outside contribution takes.

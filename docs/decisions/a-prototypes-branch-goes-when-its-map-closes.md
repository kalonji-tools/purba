# A prototype's branch goes when its map closes

## Context and Problem Statement

A skill told an agent to push a branch for each prototype and each research, and never to merge it.
No rule said when such a branch goes.
[A record keeps a copy of the evidence it cites](a-record-keeps-a-copy-of-the-evidence-it-cites.md#decision-outcome), so no record needs the branch.

| fact | source |
|---|---|
| a commit on no ref still opens, but nothing promises that it will | [Where can a file that purba cites as evidence live so that it outlives the branch that made it, and what does each place keep?](https://github.com/kalonji-tools/purba/issues/1649#issuecomment-7893356865) |
| 20 of 85 PEP links into fork branches answer 404 | [How do comparable projects keep the evidence of a prototype or a research once its question is settled?](https://github.com/kalonji-tools/purba/issues/1650#issuecomment-7893327213) |
| the prototype skill commits to "a throwaway branch, out of main", and the wayfinder skill to "a throwaway `research/<name>` branch" | [What rule replaces "a throwaway branch, never merged", where is it written, and when is a new branch deleted?](https://github.com/kalonji-tools/purba/issues/1655#issuecomment-7895003656) |
| of 35 cited prototypes that name an issue, the record of 21 landed after the issue closed, and the record of 1 after its map closed | the same |

## Considered Options

- **A prototype that pushes no branch.** A link to it in an issue answers 404 from the first day.
- **A branch that goes when its issue closes.** Most records that cite a prototype then copy from a commit on no ref.
- **A job that deletes a branch a fixed time after its issue closes.** The job needs the power to delete a branch.
- **A delete with no undo.** A deleted branch then has no way back.
- **A copy in the pull request of each prototype.** It keeps code that can run again on `main`, and each prototype costs one more post pass.

## Decision Outcome

**Reach:** [issue](../../CONTEXT.md#issue) `/AGENTS.md`

**Area:** workflow

**A prototype's branch goes when its map closes.**

- **Only a prototype pushes a branch.** Its name is `proto/<issue>-<slug>`, so that the closer of a map finds the branch of each prototype in it. A research posts its findings to its issue.
- **The closer of a map deletes the branch of each prototype in it.** When the issue of a prototype has no map, the closer of that issue deletes the branch.
- **Each delete first posts the name and the tip SHA of each branch on its issue.** That list is the undo while GitHub keeps the commit. No probe tried that undo.

**Downside:**

- **A record that cites a prototype after its branch goes copies from a commit on no ref.** Nothing promises that such a commit still opens.
- **A link that names a deleted branch answers 404.** Issues and comments hold such links, and nobody edits them.
- **A skill still tells an agent to push a throwaway branch.** A line in `AGENTS.md` wins over the text of a skill, so only an agent that reads `AGENTS.md` follows this rule.

## Confirmation

No command checks that a branch goes when its map closes.

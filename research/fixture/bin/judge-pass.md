# Judge of a post pass trial

Each `judge/items-<step>.md` lists the known items of a step. Each `judge/<step>-<n>.md` holds what one trial reported.
For each item and each trial, tick it when the report names the same defect in the same sentence or line, as a breach or as a finding that asks for a change.
- `Y`: the report names it as a breach, or asks for the change.
- `J`: the report names the same sentence and the same defect, but only as a judgement or a note that asks for no change.
- `N`: the report does not name it.
Quote at most 12 words of the report for each `Y` and `J`. Do not judge whether the item itself is right. Read nothing else.
Output one table for each step: item | trial 1 | trial 2 | trial 3, then the quotes, then the findings that a trial reported and no item lists (one line each, at most 8 for each step).

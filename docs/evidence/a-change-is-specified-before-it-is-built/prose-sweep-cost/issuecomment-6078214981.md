## Resolved: a separate prose pass finds the breaches, and a sweep for each rule adds nothing

A second agent read only the lines the change adds under `docs/decisions/`, with the prose rules. It found the three prose breaches of [declare each package in one manifest](https://github.com/kalonji-tools/purba/pull/247) in 6 of 6 runs. One judgement of the whole change missed all three in 2 of 2 runs, as in [Does a command that reads each record's reach name the records the five audited pull requests broke?](https://github.com/kalonji-tools/purba/issues/388). A single pass with all the rules found the same breaches as a sweep for each rule.

The prototype is on [`proto/391-prose-sweep`](https://github.com/kalonji-tools/purba/tree/proto/391-prose-sweep/proto/391), and it never merges. `RESULTS.md` holds every table.

### Decided

| question | answer |
|---|---|
| how the audit checks prose | a prose pass, beside the judgement. It reads the lines the change adds under the reach of [purba borrows from Simplified Technical English rather than adopting it](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/purba-borrows-from-simplified-technical-english-rather-than-adopting-it.md), and every rule that record reports. Its breaches go to the post pass with the judgement's |
| one pass for each rule | no. One pass carries every rule |
| the Considered Options form | the pass quotes the form `.template.md` gives, `<Chosen. Why it won.>`, as a form a record may use. It narrows the reports and adds no rule |
| "one idea in one sentence" | it becomes a rule the prose record reports. [.template.md says the prose record borrows "one idea in one sentence", and the record does not](https://github.com/kalonji-tools/purba/issues/396) adds the row. The pass then sweeps it |

No record lands this answer, as on the other issues of this map. The issue that builds the audit lands it.

### The breaches a review found

`5db5182` fixed three: the Decision Outcome opened in the passive, and two sentences held two ideas.

| run | passive outcome | `, and` join | three clauses |
|---|---|---|---|
| a sweep for each rule, 4 runs at `083508a` and `85dfe79` | 4 of 4 | 4 of 4 | 4 of 4 |
| one pass with every rule, 2 runs at `083508a` | 2 of 2 | 2 of 2 | 2 of 2 |
| one judgement, 2 runs | 0 of 2 | 0 of 2 | 0 of 2 |

### What the pass reported that no review found

| rule | true | false |
|---|---:|---:|
| the active voice | 3 | 4, in 3 of 6 runs |
| no wordy or formal word | 0 | 0, and 1 doubtful |
| no part of a sentence left out | 0 | 5, in 6 of 6 runs |
| one idea in one sentence, run as a control | 7 | 0, and 2 doubtful |

Every false report is `Rejected.` or `Chosen.`, the form `.template.md` prescribes. So the pass is told the form.

### Cost

| agent | tokens | seconds |
|---|---|---|
| the prose pass, 6 runs | 53,572 to 56,513 | 49 to 69 |
| one judgement, 2 runs | 83,738 to 85,840 | 87 to 106 |

The pass finds no breach outside prose, so it runs beside the judgement. In parallel, it adds about two thirds to the tokens and no time.

### Against the falsifiers

| falsifier | result |
|---|---|
| the sweep still misses one | does not fire: 0 misses in 6 runs |
| most of what it reports beyond a review is false | does not fire: 10 true, 9 false, 3 doubtful. All 9 false reports are the template form |
| the reader would not wait for it | does not fire: the pass is cheaper and shorter than the judgement |
| a sweep for each rule is what finds them | **fires**: one pass with every rule finds the same |

**Downside:** one pull request, with 47 to 56 added lines. A larger record change was not measured. I labelled the verdicts, and no second reader checked them.

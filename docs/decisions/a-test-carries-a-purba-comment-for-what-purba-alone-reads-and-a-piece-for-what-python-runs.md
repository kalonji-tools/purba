# A test carries a # purba: comment for what purba alone reads, and a piece for what Python runs

## Context and Problem Statement

A test carries two forms from purba: a `# purba:` comment, and a [piece](../../CONTEXT.md#piece) that it imports.
[The seam's record](the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md#decision-outcome) gives a piece one of three slots.
No record gives a rule for which form is a piece.

| fact | source |
|---|---|
| a suppression is a comment, so that purba's public surface stays empty | [`a-suppression-is-an-outcome-and-not-a-switch.md` L42](https://github.com/kalonji-tools/purba/blob/1d64c3a7/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L42) |
| a tag is no piece, since a test carries it in a comment | [`the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md` L48](https://github.com/kalonji-tools/purba/blob/1d64c3a7/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md?plain=1#L48) |
| the person chose a comment for a tag, after a blind rating of a comment beside a decorator | [How do raters who know nothing of the design score a tag written in a comment beside a tag written as a decorator?](https://github.com/kalonji-tools/purba/issues/1347#issuecomment-7292644881) |
| the person chose a comment for a known failure, after a blind rating of a comment beside a decorator | [How do raters who know nothing of the design score a known failure written in a comment beside a known failure written as a decorator?](https://github.com/kalonji-tools/purba/issues/1383#issuecomment-7339119804) |
| execution runs the condition of `skip_if` when the module loads, and selection never reads its value | [How do @purba.skip_if and @purba.known_failure join the kit, when selection takes only a literal?](https://github.com/kalonji-tools/purba/issues/1382#issuecomment-7338398489) |
| ty flags `@purba.known_failure(1)` against the stub, and sees no comment | [How do raters who know nothing of the design score a known failure written in a comment beside a known failure written as a decorator?](https://github.com/kalonji-tools/purba/issues/1383#issuecomment-7339119804) |
| selection picks a test under `# porbo: tag[slow]`, two edits from `purba:`, with no refusal | [`crates/selection/tests/tag.rs` L518-L527](https://github.com/kalonji-tools/purba/blob/1d64c3a7/crates/selection/tests/tag.rs#L518-L527) |

## Considered Options

- **Each new form gets a blind rating of a comment beside a decorator, and no rule.** Each form then costs one more rating.
- **A piece by default, and a comment only for a form that reaches no test.** It undoes the two ratings that chose a comment.
- **The rule as a default, which a rating of a comment beside a decorator can overrule.** Each form then costs two ratings.
- **A new word for the set of comments and pieces, such as "subject" or "mark".** "Subject" already names a part of a [commit message](../../CONTEXT.md#commit-message), and "mark" names pytest's decorator.
- **A comment stays outside the public surface.** A tester depends on `# purba: tag[slow]`, as a tester depends on a name that a test imports.
- **Fit stays a rule of two pieces.** No rule then judges `skip_if` beside a known failure.
- **A comment answers no checklist.** Its issue then can leave out a row, such as its fit.
- **A line in the seam's record.** A comment is no piece of the kit.
- **A comment joins the public surface with a milestone.** [Does a name that a test imports wait for a milestone before it joins purba's public surface?](https://github.com/kalonji-tools/purba/issues/1387) asks that of a name first.

## Decision Outcome

**Reach:** `crates/**` `/CONTEXT.md`

**Area:** the Rust/Python seam

**A [form](../../CONTEXT.md#form) that a test carries is a comment or a piece, by what reads it.**
A new form then needs no rating to choose between the two.

- **A form that Python runs is a piece, in its [slot](../../CONTEXT.md#slot).** `@purba.skip_if` is one: Python runs its condition when the module loads.
- **A form that purba's Rust alone reads is a `# purba:` comment.** A suppression, a tag and a known failure are comments. A test imports nothing for a comment.
- **This rule chooses between a comment and a piece.** The [blind rating](a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md#decision-outcome) of a new form rates its words and its lines.
- **A `# purba:` comment is [public surface](../../CONTEXT.md#public-surface).** It joins the public surface through the issue that needs it.
- **[Fit](../../CONTEXT.md#fit) judges each pair of forms, and a pair can hold a comment.** The issue of each form answers each row of the checklist in [the seam's record](the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md#decision-outcome). The issue answers "none" to a row that a comment cannot meet, such as its type stub.

**Downside:**

- **A type checker sees no comment.** ty flags `@purba.known_failure(1)`, and lets `# purba: known_failure[1]` pass.
- **A prefix two edits from `purba:` drops a comment in silence.** `# porbo: tag[slow]` is one. Selection refuses a prefix one edit away, such as `# pruba:`.
- **One test can carry a form of each type.** A tester who puts `skip_if` and a tag on one test imports purba for one, and writes a comment for the other.

## Confirmation

No command checks that a form follows this rule.
The reviewer of the issue of each form checks it.

This record answers [When does a test carry a # purba: comment, and when a piece that it imports?](https://github.com/kalonji-tools/purba/issues/1384).
It waits on [Does a name that a test imports wait for a milestone before it joins purba's public surface?](https://github.com/kalonji-tools/purba/issues/1387).

# A test carries a # purba: comment for what purba alone reads, and a piece for what Python runs

## Context and Problem Statement

A test carries two forms from purba: a `# purba:` comment, and a [piece](../../CONTEXT.md#piece) that it imports.
[The seam's record](the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md#decision-outcome) gives each piece one slot.
No record gives a rule for which form is a piece.

| fact | source |
|---|---|
| a suppression is a comment, so that purba's public surface stays empty | [`a-suppression-is-an-outcome-and-not-a-switch.md` L42](https://github.com/kalonji-tools/purba/blob/1d64c3a7/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L42) |
| a tag is no piece, since a test carries it in a comment | [`the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md` L48](https://github.com/kalonji-tools/purba/blob/1d64c3a7/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md?plain=1#L48) |
| the person chose a comment for a tag, after a blind rating of a comment beside a decorator | [issuecomment-7292644881.md L9, L28](../evidence/a-test-carries-a-purba-comment-for-what-purba-alone-reads-and-a-piece-for-what-python-runs/comment-tag-rating/issuecomment-7292644881.md) |
| the person chose a comment for a known failure, after a blind rating of a comment beside a decorator | [issuecomment-7339119804.md L9, L29](../evidence/a-test-carries-a-purba-comment-for-what-purba-alone-reads-and-a-piece-for-what-python-runs/known-failure-comment-rating/issuecomment-7339119804.md) |
| execution runs the condition of `skip_if` when the module loads, and selection never reads its value | [issuecomment-7338398489.md L13, L15](../evidence/a-test-carries-a-purba-comment-for-what-purba-alone-reads-and-a-piece-for-what-python-runs/skip-if-known-failure-decision/issuecomment-7338398489.md) |
| ty flags `@purba.known_failure(1)` against the stub, and sees no comment | [issuecomment-7339119804.md L1, L23](../evidence/a-test-carries-a-purba-comment-for-what-purba-alone-reads-and-a-piece-for-what-python-runs/known-failure-comment-rating/issuecomment-7339119804.md) |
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
- **A comment joins the public surface with a milestone.** A `# purba:` comment joins through the issue that needs it, as [purba's public surface starts empty and has no plugin API](purbas-public-surface-starts-empty-and-has-no-plugin-api.md#decision-outcome) says.

## Decision Outcome

**Reach:** `crates/**` `/CONTEXT.md`

**Area:** the Rust/Python seam

**A [form](../../CONTEXT.md#form) that a test carries is a comment or a piece, by what reads it.**
A new form then needs no rating to choose between the two.

- **A form that Python runs is a piece, in its [slot](../../CONTEXT.md#slot).** `@purba.skip_if` is one: Python runs its condition when the module loads.
- **A form that purba's Rust alone reads is a `# purba:` comment.** A suppression, a tag, a known failure and a `timeout` are comments. A test imports nothing for a comment.
- **This rule chooses between a comment and a piece.** The [blind rating](a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md#decision-outcome) of a new form rates its words and its lines.
- **A `# purba:` comment is [public surface](../../CONTEXT.md#public-surface).** It joins the public surface through the issue that needs it.
- **[Fit](../../CONTEXT.md#fit) judges each pair of forms, and a pair can hold a comment.** The issue of each form answers each row of the checklist in [the seam's record](the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md#decision-outcome). The issue answers "none" to a row that a comment cannot meet, such as its type stub.

**Downside:**

- **A type checker sees no comment.** ty flags `@purba.known_failure(1)`, and lets `# purba: known_failure[1]` pass.
- **A prefix that is not near `purba:` drops a comment in silence.** `# porb: tag[slow]`, two edits in five characters, is one. Selection refuses a prefix that is near, such as `# pruba:` or `# porbo:`, as [purba names every name the fewest edits from an unknown word](purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query.md#decision-outcome) decides.
- **One test can carry a form of each type.** A tester who puts `skip_if` and a tag on one test imports purba for one, and writes a comment for the other.

## Confirmation

No command checks that a form follows this rule.
The reviewer of the issue of each form checks it.

This record answers [When does a test carry a # purba: comment, and when a piece that it imports?](https://github.com/kalonji-tools/purba/issues/1384).

## Evidence

- **[comment-tag-rating](../evidence/a-test-carries-a-purba-comment-for-what-purba-alone-reads-and-a-piece-for-what-python-runs/comment-tag-rating/).** The agent's resolution of [How do raters who know nothing of the design score a tag written in a comment beside a tag written as a decorator?](https://github.com/kalonji-tools/purba/issues/1347), as it read on 2026-11-30. Three raters scored the two forms of the tag blind.
- **[known-failure-comment-rating](../evidence/a-test-carries-a-purba-comment-for-what-purba-alone-reads-and-a-piece-for-what-python-runs/known-failure-comment-rating/).** The agent's resolution of [How do raters who know nothing of the design score a known failure written in a comment beside a known failure written as a decorator?](https://github.com/kalonji-tools/purba/issues/1383), as it read on 2026-12-02. Three raters scored the comment and the decorator blind. The person chose the comment.
- **[skip-if-known-failure-decision](../evidence/a-test-carries-a-purba-comment-for-what-purba-alone-reads-and-a-piece-for-what-python-runs/skip-if-known-failure-decision/).** The agent's resolution of [How do @purba.skip_if and @purba.known_failure join the kit, when selection takes only a literal?](https://github.com/kalonji-tools/purba/issues/1382), as it read on 2026-12-02. It decides that `@purba.skip_if` joins the kit as its first piece. Raters then score a known failure as a comment beside a decorator, before the person decides its form.

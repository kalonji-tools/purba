## Resolved

**`@purba.skip_if` joins the kit as its first piece: selection reads its name and its reason, and execution runs its condition. A known failure is rated as a comment beside a decorator before the person decides its form.**

```text
 BEFORE THE RUN (no import)     THE MODULE LOADS            THE CASE
 selection reads                execution runs              execution
   the name skip_if               the condition               True  → skipped: <reason>
   the reason, a literal          → one bool, as data         False → the call
   refuses a literal condition
```

### Decide

1. **Selection never reads the value of the condition.** It reads the name, refuses a condition that is a literal, and reads the reason, as [the decision of 1019](https://github.com/kalonji-tools/purba/issues/1019#issuecomment-6917084829) holds. Execution runs the condition when the module loads, and keeps one bool for each test. So [the seam's record, L74](https://github.com/kalonji-tools/purba/blob/1d64c3a7/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md?plain=1#L74) does not stop `skip_if`. [@purba.skip_if joins the kit: selection reads its reason, and execution runs its condition](https://github.com/kalonji-tools/purba/issues/1385) builds it and the kit, and rewrites L74.
2. **The person chose a comment for a known failure.** Selection reads it from the source alone, as it reads a tag. [A form that a tester meets is rated blind before it is decided, L36](https://github.com/kalonji-tools/purba/blob/1d64c3a7/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L36) asks a rating first, since 1019 picked the decorator. [How do raters who know nothing of the design score a known failure written in a comment beside a known failure written as a decorator?](https://github.com/kalonji-tools/purba/issues/1383) rates it.
3. **A record says when a test carries a comment and when a piece.** The person asked for it. [When does a test carry a # purba: comment, and when a piece that it imports?](https://github.com/kalonji-tools/purba/issues/1384) grills it, after the rating of a known failure.

### Considered

| question | weighed | chosen |
|---|---|---|
| which part reads the condition of `skip_if` | selection reads the name and the reason, and execution runs the condition; the condition stays under Not yet specified | the split |
| the form of a known failure | the decorator of 1019; a comment, as a tag | a comment, after a rating |
| when the form of a known failure is decided | after a blind rating; now, with the rating record changed | after a rating |
| where the rule of comment and piece is decided | an issue of its own; a line in the pull request of `skip_if` | an issue of its own |
| when `skip_if` is built | now; after the rule | now |

Assisted-by: Claude:claude-opus-5-5

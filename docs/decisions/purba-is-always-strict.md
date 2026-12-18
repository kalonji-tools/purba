# purba is always strict

## Context and Problem Statement

Strictness is one of purba's cross-cutting [concerns](../../CONTEXT.md#concern).
[The landscape](../../LANDSCAPE.md#the-cross-cutting-concerns) says that no switch turns it off.
A runner with no switch must still be able to change its checks.
rustc and clippy buy that right with a hatch.
purba buys that right with a [suppression](../../CONTEXT.md#suppression).
[A suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) holds that decision.

| fact | source |
|---|---|
| oxitest shipped three modes: `abort`, `enforce` and `off` | [What does always-strict mean, and which checks can exist under it?](https://github.com/kalonji-tools/purba/issues/32) |
| an audit found 7 of oxitest's 11 strict mechanisms defective | [Decide the distilled feature set](https://github.com/kalonji-tools/purba/issues/10#issuecomment-5597159743) |
| the audit's rule: "a detector good enough to suggest is not thereby good enough to gate" | [What does always-strict mean, and which checks can exist under it?](https://github.com/kalonji-tools/purba/issues/32) |
| oxitest had no suppression at a site and no configuration for a check, so its mode was its only hatch | [What does always-strict mean, and which checks can exist under it?](https://github.com/kalonji-tools/purba/issues/32#issuecomment-5600829294) |
| clippy's `correctness` lints "should be free of false positives", and `eq_op`, a correctness lint, carries an open false positive filed 2017-01-22 | [What does always-strict mean, and which checks can exist under it?](https://github.com/kalonji-tools/purba/issues/32#issuecomment-5600829294) |
| `manual_clamp` was restricted to trigger only where it can "guarantee" that `clamp` does not panic | [What does always-strict mean, and which checks can exist under it?](https://github.com/kalonji-tools/purba/issues/32#issuecomment-5600829294) |
| rustc and clippy stay silent where a lint cannot see, and `#[allow]` makes that silence safe | [What does always-strict mean, and which checks can exist under it?](https://github.com/kalonji-tools/purba/issues/32#issuecomment-5600829294) |
| rustc's suggestion-only idiom groups "did not seem to work very well" | [What does always-strict mean, and which checks can exist under it?](https://github.com/kalonji-tools/purba/issues/32#issuecomment-5600829294) |
| oxitest's strict judged each test by its `node_id`, so a migration by path worked | [What does always-strict mean, and which checks can exist under it?](https://github.com/kalonji-tools/purba/issues/32) |
| a suppression turns a check of the practice tier into a warning, and never reaches a check of the other two tiers | [A suppression is an outcome and not a switch, L42-L46](https://github.com/kalonji-tools/purba/blob/b2e363ab/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L42-L46) |
| the records make selection run 14 strict checks, and three Decision Outcomes name each, by its name or by its breach | [The record that purba is always strict says that the record of a test that returns nothing names each strict check that selection runs, and it names only some](https://github.com/kalonji-tools/purba/issues/1479#issuecomment-7653886004) |

## Considered Options

- **A mode switch, as oxitest's `abort`, `enforce` and `off`.** A switch makes a broken check survivable, so the broken check survives.
- **Strict by default, with a silent opt-out for each test or each check.** Each silent opt-out is the same switch at a smaller scale.
- **Every strict check decides every test.** A lint in rustc or clippy stays silent where it cannot see. Even a correctness lint carries an open false positive.

## Decision Outcome

**Reach:** `crates/**` `/LANDSCAPE.md` `/CONTEXT.md`

**Area:** strictness

**purba is always strict: no mode, flag or opt-out turns strictness off.**

- **A [strict check](../../CONTEXT.md#strict-check) blocks only when its predicate guarantees each violation or clean that it gives.** The bar is a property of the predicate, and the design of the check sets it. A check that blocks answers `unknown` where its predicate cannot guarantee the verdict. The walk of the folder where the run starts is the exception, because it charges a case with a file that another process can write. [purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) keeps the walk strict on purpose.
- **purba shows `unknown`, the verdict of a strict check that cannot guarantee clean, and never shows it as clean.**
- **A strict check that judges only what a test's code writes guarantees each verdict, so it never answers `unknown`.** [A test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome), [a test carries only purba's own decorators](a-test-carries-only-purbas-own-decorators.md#decision-outcome), [a case picks a fixture, sets a fixture's parameter, and nests `use` to reach a deeper one](a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md#decision-outcome) and [a test expects a raise by raises and a warning by warns](a-test-expects-a-raise-by-raises-and-a-warning-by-warns.md#decision-outcome) name each strict check that selection runs. A tester suppresses one of the practice tier with a [suppression](../../CONTEXT.md#suppression).
- **A value that names a fact about the project is not a switch, and no value of configuration loosens a check.** [A concern is what no part can own](a-concern-is-what-no-part-can-own.md#decision-outcome) holds that rule for configuration, and [purba reads configuration from six levels, and the higher level overwrites the lower](purba-reads-configuration-from-six-levels.md#decision-outcome) applies it to each level.
- **Selection is not a switch.** Strictness judges only the tests that a run selects, so a tester can migrate one path at a time.
- **A `skip_if` or a [known failure](../../CONTEXT.md#known-failure) with a reason is an outcome, and not a switch.** It shows as skipped or as a known failure, and never as passed.

**Downside:**

- **A false positive of a check of the practice tier costs the tester a suppression and its reason until a fix ships.**
- **A false positive of a check of the other two tiers blocks the test until a fix ships.** No suppression reaches such a check.
- **A check that warns and does not block needs a category beside the checks that block, and not a separate channel.** A separate channel of suggestions failed in rustc.
- **Each demotion states its trigger.**
- **A removed check keeps its name and states why it went.**
- **A suggested fix carries its own confidence, apart from the verdict.**
- **A bar measured on a corpus of real suites waits for a pinned [candidate](../../CONTEXT.md#candidate).** Until then, the bar on the predicate is the only one purba can run.
- **Whether a style rule has the same weight as a contract rule stays open.** The design of the checks decides it.

## Confirmation

`mise run test:wheel` runs the explicit scenario of [the landscape](../../LANDSCAPE.md#the-driver-scenarios): purba prints the project error `no expectation stated` for a test that states no expectation and holds no piece.
[A case of each strict check shows its refusal and its departure](a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md#confirmation) names the file of tests that sends a case of each strict check, and of its suppression, to the installed purba.
No command checks the rest.

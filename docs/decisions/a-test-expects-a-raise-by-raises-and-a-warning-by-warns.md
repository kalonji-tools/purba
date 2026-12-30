# A test expects a raise by raises and a warning by warns

## Context and Problem Statement

[A test that expects a raise names more than its type](a-test-that-expects-a-raise-names-more-than-its-type.md#decision-outcome) decides what a test that expects a raise names.
[The seam is a kit of pieces that a test imports](the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md#decision-outcome) decides how the pieces of the kit fit together.
Neither decides the form in which a test expects a raise or a warning.

| fact | source |
|---|---|
| the kit of `main` holds neither piece | [kit, L22-L28](https://github.com/kalonji-tools/purba/blob/479c8f5d/crates/kit/src/lib.rs#L22-L28) |
| on `main`, a test can expect a `UserWarning` and cannot expect a `DeprecationWarning`; a `try` of one path catches no warning, and does not end the act | [issuecomment-7836309708.md L138, L140](../evidence/a-test-expects-a-raise-by-raises-and-a-warning-by-warns/raises-warns-candidates/issuecomment-7836309708.md) |
| what each piece checks: `match=` as a pattern that `re.search` finds, or a check of the caught value | [issuecomment-6919967513.md L17, L19-L20](../evidence/a-test-expects-a-raise-by-raises-and-a-warning-by-warns/raise-message-decision/issuecomment-6919967513.md) |
| the verdict of a piece wins over a raise that the cleanup of a `with` swallowed, and two pieces that do not fit are a project error | [the seam's record, L46-L47](https://github.com/kalonji-tools/purba/blob/479c8f5d/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md?plain=1#L46-L47) |
| on seed 3, where click's warning stops, "pieces" scored 4.67 and "main" 3.00 on what the line tells | [issuecomment-7837984993.md L3, L9, L13](../evidence/a-test-expects-a-raise-by-raises-and-a-warning-by-warns/raises-warns-rating/issuecomment-7837984993.md), [issue-1616.md L51, L53](../evidence/a-test-expects-a-raise-by-raises-and-a-warning-by-warns/raises-warns-rating/issue-1616.md) |

## Considered Options

- **A `try` of one path and `catch_warnings(record=True)`, as `main` has them.** On seed 3, its line never says "warning", and an `IndexError` follows. It scored 3.00 on what the line tells.
- **The act goes on after the piece, as after a `try` of one path.** A second act would then hide after the raise.
- **`warns` binds a list of each warning, as pytest's does.** The two pieces would then bind two shapes.
- **A tuple of types.** A tuple loosens the check.
- **A form that calls a function.** It adds a second way to expect a raise.
- **`warns` sees only what the run's filters show.** A test could then not expect a `DeprecationWarning`.
- **The lines take pytest's words.** They would read unlike purba's other lines.
- **A `try` of one path serves only code that must run inside an `except`.** The border between the two uses is hard to draw. The tests of `main` would also break.
- **A piece never holds another.** Nothing then checks the warning of a call that raises.
- **Either piece may hold the other.** A raise then cuts the `warns` short.
- **Outside a run, the piece does nothing.** A wrong raise would then pass in silence.
- **The line of a piece names the statement inside it too.** It owes a new rating. On `main`, the line of a `try` of one path names no statement.

## Decision Outcome

**Reach:** `crates/kit/**` `crates/assertion/**` `crates/selection/**` `crates/execution/src/facts.rs` `crates/execution/src/worker.rs` `crates/execution/src/frame.rs` `crates/execution/src/lib.rs` `crates/execution/src/outcome.rs` `crates/execution/src/watch/thread.rs` `crates/execution/tests/run.rs` `/purba.pyi` `tests/expect_raise.bats` `tests/expect_raise/**` `tests/warns.bats` `tests/warns/**` `tests/strictness.bats` `tests/strictness/test_*piece*.py` `tests/strictness/test_warns_in_raises*.py`

**Area:** assertion, selection, execution, strictness

**A test expects a raise by `with raises(SomeError, match=r"…") as caught:`, and a warning by `with warns(SomeWarning, match=r"…") as caught:`.**
Each wraps the last statement of the act in a `with` of its own, and ends the act.
It won because its line says what came. It also lets a test expect a `DeprecationWarning`.

- **Each takes one type, and `match=` by keyword alone.** `re.search` finds the pattern in the text of what came.
- **`match=` takes a literal, also in a test with cases.** `computed-expected` refuses a name in `match=`, even an input that each case gives as a literal. That is an exception to [a case picks a fixture, sets a fixture's parameter, and nests `use` to reach a deeper one](a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md#decision-outcome) and to [a test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome).
- **`caught.value` holds the exception, or the first warning that matched.**
- **Inside `warns`, every category of warning shows.** Each warning that matches is the expected one. Each other warning goes on to the run with its module, its registry and its `source`. In the run, [a warning that the test does not expect is a project error of its case](a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case.md#decision-outcome). The piece puts the warning filters back as it ends. The check of the filters spares the filters that the piece sets, as an exception to [a test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome).
- **A `warns` may hold a `raises`, for a call that warns and then raises.** A `raises` that holds a `warns` is a project error.
- **A raise of another type goes on, and the case is `raised`, as after a `try` of one path.**
- **A piece in the test's body that fails ends the case as `failed`, and purba reads no later expectation.** That is an exception to [a failed line quotes each expectation that did not hold, or else the last assert that did not hold, without its comments](a-failed-line-quotes-the-last-assert-that-did-not-hold-without-its-comments.md#decision-outcome). A `warns` that saw only another message sends that warning on, so its case gives `[unexpected-warning]` first. A `SyntaxWarning` never counts, so a `warns` of one keeps its own line.
- **A piece in the test's body that holds is a check that ran.** A test whose one check is such a piece passes.
- **`type-alone` refuses a piece with no `match=` and no check of `caught.value`.** It refuses `match=""` and `match=".*"` too, since each matches every message.
- **Outside a run, a piece that fails raises `AssertionError` with its line.**

| the piece | its line |
|---|---|
| no raise | the raises at line 3 expects Closed matching 'closed', and the statement did not raise it |
| another message | the raises at line 3 expects Closed matching 'closed', and it raised 'the shop is open' |
| no warning | the warns at line 3 expects DeprecationWarning matching '^old$', and the statement did not warn it |
| another message | the warns at line 3 expects DeprecationWarning matching '^old$', and it warned 'older' |

| check | tier | where it sees it | when |
|---|---|---|---|
| `act-after-piece` | practice | a run | a line of the act runs after a piece |
| `piece-holds-two` | practice | selection | a piece holds two statements or more |
| `piece-shares-with` | practice | selection | a piece shares its `with` with another item |
| `piece-arguments` | cannot help | selection | a tuple of types, no type, or a value after the type by position |
| `warns-in-raises` | outcome | selection | a `raises` holds a `warns` at any depth, outside the body of a `def` |

**Downside:**

- **The line of a piece names the `with`, and not the statement inside it.**
- **A test whose original expects a raise by its type alone gains a `match=`, or a suppression of `type-alone`.**
- **A tuple of types takes a test for each type.**
- **A piece in a helper is no check.** The run refuses one in a helper of the test module, as [a raises or a warns in a helper of the test module is a project error](a-raises-or-a-warns-in-a-helper-of-the-test-module-is-a-project-error.md#decision-outcome) decides. An `assert` in a helper is no check either, as [a case of each strict check shows its refusal and its departure](a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md#decision-outcome) says.
- **Another pattern that matches every message, such as `"^"`, passes `type-alone`.** Selection reads the two patterns as text, and not as `re` reads them.
- **`match=` is a pattern, so a message with `(` or `.` needs `re.escape`.**
- **After a piece that fails, purba reads no later expectation.** After a `try` of one path that missed, purba still reads each one.
- **A `with` that holds the expectations cannot follow a piece.** Its entry gives `act-after-piece`.
- **A suppression of `piece-arguments` cannot help.** The kit refuses a tuple of types and a value by position as the test runs, so purba reads no expectation of such a test.

## Confirmation

`mise run test:rust` checks each piece outside a run: its line, its catch of a subclass, the filters it puts back, and the warnings it passes on.
It checks the outcome of each piece in a run, and a suppression of `act-after-piece`.
It checks each fault that selection gives a piece, through `from purba import raises` and through `purba.raises`.
It checks that the check of the filters spares a `warns`.
It also checks that the check of the filters refuses a filter that the test sets inside a `warns`.

`mise run test:wheel` checks the line of each piece on the installed purba, and a known failure whose piece fails.
It checks the stub as a type checker reads it, and a case of each new check in `tests/strictness.bats`.

[What form do `raises` and `warns` take when they join the kit?](https://github.com/kalonji-tools/purba/issues/1600) decided the form.

## Evidence

- **[raises-warns-candidates](../evidence/a-test-expects-a-raise-by-raises-and-a-warning-by-warns/raises-warns-candidates/).** The agent's state of the candidates on [What form do `raises` and `warns` take when they join the kit?](https://github.com/kalonji-tools/purba/issues/1600), as it read on 2026-12-18. It lists each line that the person agreed on in four rounds of a grilling.
- **[raise-message-decision](../evidence/a-test-expects-a-raise-by-raises-and-a-warning-by-warns/raise-message-decision/).** The agent's resolution of [Must a test that expects a raise name its message as well as its type?](https://github.com/kalonji-tools/purba/issues/1021), as it read on 2026-11-16. It decides that a test that expects a raise names a `match=` or checks `caught.value`, and that purba refuses the type alone as `type-alone`.
- **[raises-warns-rating](../evidence/a-test-expects-a-raise-by-raises-and-a-warning-by-warns/raises-warns-rating/).** The agent's question [How do raters who know nothing of the design score `raises` and `warns`, beside a `try` of one path and `catch_warnings`?](https://github.com/kalonji-tools/purba/issues/1616), and its resolution, as they read on 2026-12-18. The question names the criteria and the seeds. In the resolution, three blind raters score two versions of the form beside pytest and oxitest, on the prototype at `07c753fe`.

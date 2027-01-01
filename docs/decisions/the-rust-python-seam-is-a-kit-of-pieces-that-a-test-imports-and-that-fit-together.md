# The Rust/Python seam is a kit of pieces that a test imports and that fit together

## Context and Problem Statement

[The Rust/Python seam](../../LANDSCAPE.md#the-cross-cutting-concerns) is a concern.
It was first in [the order of design](https://github.com/kalonji-tools/purba/blob/dfef8bf6/LANDSCAPE.md?plain=1#L179).
[purba crosses the seam in execution, assertion, parsing, fixtures and kit](the-skeleton-crosses-the-seam-in-execution-and-assertion.md#decision-outcome) holds what crosses into Rust, and what stays in Python.
[Which part holds the names that a test imports from purba?](https://github.com/kalonji-tools/purba/issues/1124) found that no part of the landscape holds such a name, in [issue-1124.md L5, L8](../evidence/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together/import-names-question/issue-1124.md).

| fact | source |
|---|---|
| the extension module adds one name, `_main` | [`crates/purba/src/lib.rs` L152-L156](https://github.com/kalonji-tools/purba/blob/dfef8bf6/crates/purba/src/lib.rs#L152-L156) |
| no surveyed runner judges every pair of pieces that a test carries | `secondary`: [pieces-that-fit.md L8 at cdfb432a](../evidence/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together/piece-fit-survey/pieces-that-fit.md#answer) |
| pytest, rstest and Playwright refuse a few pairs before the run, ward crashes on one pair before the run, vitest refuses a file as it collects it, and JUnit only warns | `secondary`: [pieces-that-fit.md L11-L16 at cdfb432a](../evidence/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together/piece-fit-survey/pieces-that-fit.md#answer) |
| at a refused pair, pytest stops the session unless `--continue-on-collection-errors` is given | `secondary`: [pieces-that-fit.md L11 at cdfb432a](../evidence/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together/piece-fit-survey/pieces-that-fit.md#answer), [pieces-that-fit.md L73 at cdfb432a](../evidence/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together/piece-fit-survey/pieces-that-fit.md) |
| an expected failure absorbs an expected raise that saw no raise in pytest, ward, vitest and Playwright | `secondary`: [pieces-that-fit.md L21 at cdfb432a](../evidence/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together/piece-fit-survey/pieces-that-fit.md#answer) |
| pytest registers a marker with "an optional description" | [pytest 9.2.0, `doc/en/how-to/mark.rst` L58](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/how-to/mark.rst?plain=1#L58) |
| vitest registers a tag with a description that it shows "inside error messages when a tag is not found" | [vitest 5.1.2, `docs/config/tags.md` L54-L58](https://github.com/vitest-dev/vitest/blob/v5.1.2/docs/config/tags.md?plain=1#L54-L58) |
| neither pytest nor vitest requires the description, and neither names the nearest tag | `secondary`: [pieces-that-fit.md L29 at cdfb432a](../evidence/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together/piece-fit-survey/pieces-that-fit.md#answer) |
| three raters scored each line that names the nearest registered tag 4.00 or 5.00, where pytest and oxitest scored under 3 | [issuecomment-7285225021.md L5, L7, L9, L12, L16-L17](../evidence/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together/tag-table-rating/issuecomment-7285225021.md) |

## Considered Options

- **Each name lives in the part that runs it.** `use` then goes to fixtures. The fit of two pieces then has no one place.
- **The crate of fixtures takes a new name, and holds the pieces.** One crate then holds two jobs. Each [risk](../../LANDSCAPE.md#the-risks) that lands on fixtures then loses its part.
- **A name needs no declaration.** [purba picks a test by its name, and the tests of a run by one query](https://github.com/kalonji-tools/purba/blob/dfef8bf6/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L133) decided so for a tag. A test with a misspelled tag then runs, and a query for the right word misses it.
- **A registered list holds each name alone, with no meaning.** A tester who reads the name cannot learn what it promises.

## Decision Outcome

**Reach:** `crates/**`

**Area:** the Rust/Python seam

**The Rust/Python seam is a [kit](../../CONTEXT.md#kit) of [pieces](../../CONTEXT.md#piece) that a test imports and that fit together.**
The seam holds the kit and what purba's Rust takes from the test's Python, as one design.
One place then designs how each piece meets each other piece.

- **The kit is a part of its own, and uses no other part.** Its crate is `purba-kit`. It holds each piece: its name, its [slot](../../CONTEXT.md#slot), its [fit](../../CONTEXT.md#fit) with each other piece, and the object that a test calls. Its code is Rust, and reaches Python through PyO3. Selection, fixtures, execution and assertion use it.
- **Fixtures stays a part.** It builds each input that `use(…)` names. After each case, it undoes each stock of that case and checks each `restore`. The kit holds the name `use`, and fixtures does the work.
- **A piece joins the kit through its own issue,** as [purba's public surface starts empty and has no plugin API](purbas-public-surface-starts-empty-and-has-no-plugin-api.md#decision-outcome) decides for each name.
- **A piece sits in one slot.** It sits on the `def`, in a typed default, in the body, or as a value of another piece. It also sits at the module's level, bound to a name, or in the bases of a class. A piece on the `def` is a decorator, so [a test carries only purba's own decorators](a-test-carries-only-purbas-own-decorators.md#decision-outcome) holds its rules.
- **Selection reads each piece from the source before the run.** Where selection reads a value of a piece, it takes only a literal. Selection imports no test file, as [its line in the landscape](../../LANDSCAPE.md#the-parts-and-their-dependencies) says, so it cannot learn the value of a name. Selection reads the text of `use(…)` and `case(…)`, and nothing of a base of a stock.
- **Each pair of pieces fits or does not fit, by a rule, and no pair goes without one.** Selection judges each pair before the run. A stock with two of `Samples`, `Checkpoints` and `Shared` is the exception, since selection reads nothing of a base. Execution judges that pair before the first input of the case builds. Where both pieces of a pair that fits give a verdict, the rule names the verdict that wins.

  pytest, rstest and Playwright refuse a few pairs before the run. purba departs from them: it judges every pair, so that no pair keeps one of its pieces in silence.
- **A [strict check](../../CONTEXT.md#strict-check) judges each misuse of a piece.** A [suppression](../../CONTEXT.md#suppression) of a check of the [practice tier](../../CONTEXT.md#practice-tier), with its reason, lets the test run, as with `type-alone` in [a test that expects a raise names more than its type](a-test-that-expects-a-raise-names-more-than-its-type.md#decision-outcome). Selection holds the name of the check, as [a concern's shared names may live in a part](a-concerns-shared-names-may-live-in-a-part.md#decision-outcome) decides for each strict check.
- **Two pieces that do not fit are a [project error](../../CONTEXT.md#project-error), and no suppression lets the test run.** The error blocks that test alone, and the rest of the run goes on, as [an error stops only the work that depends on it](an-error-stops-only-the-work-that-depends-on-it.md#decision-outcome) decides. So purba needs no switch such as pytest's `--continue-on-collection-errors`.
- **A piece hands its part data, and never a live object,** as [an outcome is data](../../LANDSCAPE.md#the-invariants) asks of an outcome. `use(…)`, `case(…)` and a base of a stock are the exception. Each hands its part live objects, such as a fixture, a test, the class of a stock and the values that a case sets. Those objects stay in the processes that load the module and run the case. Out of those processes go only names, lines and the two fingerprints of a stock as text.

  A stock that [the cases of a run share](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) is an exception. Its value and its first fingerprint leave its process as pickles. Only the processes of stocks and of cases read them.

  In the body, the verdict of a piece wins over a raise that the cleanup of a `with` swallowed. That is an exception to [a test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome), where execution refuses a `with` that swallowed a raise and skipped a line. [purba crosses the seam in execution, assertion, parsing, fixtures and kit](the-skeleton-crosses-the-seam-in-execution-and-assertion.md#decision-outcome) holds the wrap that keeps that raise. [A test expects a raise by raises and a warning by warns](a-test-expects-a-raise-by-raises-and-a-warning-by-warns.md#decision-outcome) builds the rule.
- **A piece that takes a name that the tester invents takes it from a registered list, with the meaning of each name.** A name that the list does not hold is a project error. No suppression lets the test run. The error names the nearest registered name. pytest and vitest register a tag with its meaning. purba departs from both: it requires the meaning, so that a tester who reads a name learns what it promises.

  A tag is no piece, since a test carries it in a comment. [purba picks a test by its name, and the tests of a run by one query](purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md#decision-outcome) registers a tag by the same rule.
- **The words are kit, piece, slot and fit.** `block` already names a [blocked test](../../CONTEXT.md#blocked-test), and `interface` names the `pub` items of a part in [each part is a crate](each-part-is-a-crate.md#decision-outcome).

**The issue of each form, a piece or a `# purba:` comment, answers each row of the checklist below.**
No other location holds the checklist.
[A test carries a # purba: comment for what purba alone reads, and a piece for what Python runs](a-test-carries-a-purba-comment-for-what-purba-alone-reads-and-a-piece-for-what-python-runs.md#decision-outcome) says which form is which.

1. its slot
2. what selection reads of it, as literals
3. its fit with each other form, and the verdict that wins where both forms of a pair give one
4. each strict check of its misuse
5. each project error of a pair that does not fit
6. the data that it hands on, and the part that takes it
7. whether it needs a kind of outcome that `Kind` does not hold
8. whether it takes a name that the tester invents
9. whether a query takes a term for it
10. what an interrupt does to it, and what it tears down
11. whether a [dial](../../CONTEXT.md#dial) reaches it
12. its type stub
13. how it works on each Python that purba supports, under abi3, and on the free-threaded build
14. what it does outside a run of purba
15. how the report shows it

**Downside:**

- **Selection links PyO3 through the kit.** `lint:wiring` passes it, because the check reads only the manifest of a part, as [each part is a crate](each-part-is-a-crate.md#decision-outcome) says.
- **A new form answers a row of fit for each other form.** The cost of a form grows with each form that joins.
- **Selection never sees the value of a piece that Python runs.** It reads the name of `@purba.skip_if(sys.version_info < (3, 13), "needs 3.13")`, and refuses a condition that is a literal. Execution takes the reason that the piece sets on the test as data. A name that the module binds to `True` switches the test off everywhere.

## Confirmation

`mise run lint:order` refuses an order of design that still ranks the Rust/Python seam.
No command checks that the issue of a form answers each row of the checklist.
The reviewer of that issue checks it.

`skip_if` is the first piece of the kit.
`mise run test:wheel` checks in `tests/skip_if.bats` that the installed `purba` skips a case with its reason, and that a type checker reads its stub.
This record answers [Which part holds the names that a test imports from purba?](https://github.com/kalonji-tools/purba/issues/1124).

## Evidence

- **[piece-fit-survey](../evidence/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together/piece-fit-survey/).** A survey of how six test runners make the pieces of a test fit together, and which pairs each refuses. It probed each pair of pieces that a runner refuses, warns about or keeps one of in silence.
- **[import-names-question](../evidence/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together/import-names-question/).** The agent's question of [Which part holds the names that a test imports from purba?](https://github.com/kalonji-tools/purba/issues/1124), as it read on 2026-11-20. It finds on `main` at `e1490a30` that no part in `LANDSCAPE.md` holds such a name. It lists three shapes, and weighs none of them.
- **[tag-table-rating](../evidence/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together/tag-table-rating/).** The agent's resolution of [How do raters who know nothing of the design score the table that registers each tag, and the lines of its two project errors?](https://github.com/kalonji-tools/purba/issues/1333), as it read on 2026-11-30. Three raters scored the table and the lines of its errors, on a wheel of `7971e447`, beside pytest and oxitest. The person chose the second of two lines for a tag that the table does not hold.

# A suppression is an outcome and not a switch

## Context and Problem Statement

A [strict check](../../CONTEXT.md#strict-check) can give a false positive.
With no way past it, the false positive blocks the [tester](../../CONTEXT.md#tester) until a fix ships.
[purba is always strict](purba-is-always-strict.md#decision-outcome) refuses every mode, flag and opt-out that turns strictness off.
A way past one verdict must therefore show in the report.

| fact | source |
|---|---|
| clippy guarantees no stability under `#[deny]`, because a user can add `#[allow()]` to their own crate | [RFC 2476](https://rust-lang.github.io/rfcs/2476-clippy-uno.html#stability-guarantees) |
| staticcheck's `//lint:ignore` requires a reason | [staticcheck configuration](https://staticcheck.dev/docs/configuration/) |
| staticcheck exits non-zero for an ignore directive that suppresses nothing | [staticcheck 2020.2](https://staticcheck.dev/changes/2020.2/) |
| Rust's `#[expect]` raises `unfulfilled_lint_expectations` when its lint does not fire | [the Rust Reference](https://doc.rust-lang.org/reference/attributes/diagnostics.html) |
| 50.8% of 1,873 suppressions in 10 Python projects affect no warning | [An Empirical Study of Suppressed Static Analysis Warnings](https://conf.researchr.org/details/fse-2025/fse-2025-research-papers/42/An-Empirical-Study-of-Suppressed-Static-Analysis-Warnings) |
| false positives are a minor share of suppressions in 1,425 Java projects | [Quieting the Static](https://arxiv.org/abs/2311.07482) |
| developers rewrite code slightly to suppress a false positive | [Tailoring Programs for Static Analysis via Program Transformation](https://2020.icse-conferences.org/details/icse-2020-papers/72/Tailoring-Programs-for-Static-Analysis-via-Program-Transformation) |
| coding agents exploit the checks they face | [ImpossibleBench](https://arxiv.org/abs/2510.20270), [EvilGenie](https://arxiv.org/abs/2511.21654) |
| purba prints `[unnamed-path]`, `[name-near]` and `[reaped]` after `project error:`, and selection's table of checks holds none of the three | [`tests/failed_q.bats` L72](https://github.com/kalonji-tools/purba/blob/0f1a5876/tests/failed_q.bats#L72), [`tests/name_near.bats` L43](https://github.com/kalonji-tools/purba/blob/0f1a5876/tests/name_near.bats#L43), [`tests/kinds.bats` L389](https://github.com/kalonji-tools/purba/blob/0f1a5876/tests/kinds.bats#L389), [issuecomment-7288535327.md L16-L19, L26, L29, L32, L36](../evidence/a-suppression-is-an-outcome-and-not-a-switch/bracket-line-probe/issuecomment-7288535327.md), [`suppression.rs` L42-L76](https://github.com/kalonji-tools/purba/blob/0f1a5876/crates/selection/src/suppression.rs#L42-L76) |
| in one blind round, which compares only with itself, with 5 as best: the line of a misspelled prefix of a tag scores 3.00 in both of its wordings, beside pytest's 4.33 and oxitest's 2.33; each rater held it at 3 because a run by the tag then leaves the test out with no line | [README.md L14-L30 at 67d800ca](../evidence/a-suppression-is-an-outcome-and-not-a-switch/tag-fault-lines-rating/README.md#the-two-lines) |
| in one blind round, which compares only with itself, with 5 as best: the line of a suppression that reaches no test scores 4.67 on a test defined twice and 4.33 on a module's suppression when it names what suppresses the check in its place, and 3.33 and 2.33 when it says `for no test`; each rater read `for no test` as false, and two deleted a suppression that a test needed | [README.md L15-L31 at 9bbe8e70](../evidence/a-suppression-is-an-outcome-and-not-a-switch/unused-suppression-line-rating/README.md#the-two-lines) |
| in one blind round, which compares only with itself, with 5 as best: the line of a module's suppression in a module with no test scores 5.00 when it says `in a module with no test`, and 4.00 when it says `which no test of the module breaks`, beside pytest's 3.33 and oxitest's 1.00; each rater said that the second leads a reader to look for a test of the module | [README.md L13-L24 at b9ec0805](../evidence/a-suppression-is-an-outcome-and-not-a-switch/no-test-line-rating/README.md#the-line) |

## Considered Options

- **No suppression.** The tester rewrites the test until the check stops, and no report shows that rewrite.
- **An opt-out that the report does not show.** It is the switch that [purba is always strict](purba-is-always-strict.md#considered-options) refuses, at a smaller scale.
- **A suppression at a class.** A reader of one method does not see a comment on its class.
- **One bracket after `project error` that holds every name of the line.** A refused line can give several reasons, and some have no name. The tester would then match each name to its words by their order.
- **`def-under-block`, `name-without-def` and `returned-value` in the practice tier.** Execution reads an expectation only in a `def` at the top of the module, and only in its last asserts. A suppressed one of the three still changes no outcome.
- **purba says nothing about a comment whose prefix is misspelled, such as `# pruba:`.** The comment is then no comment of purba's. A tag on it drops in silence. A suppression on it drops, so its check refuses the test.
- **The line of a suppression that reaches no test says `line <n> suppresses <check> for no test`.** It is true of the suppression, and each rater read it as false. The line does not say which suppression to keep.
- **The line of a module's suppression in a module with no test says `which no test of the module breaks`.** It is true there, and each rater read it as the line of a module with tests. The same line names a module whose tests do not break the check.
- **A tier that suppresses none of the six checks of fixtures.** No reason of a tier fits the walk of the tree. The only way past the walk's charge on the file of a stock is then to move the file.
- **A name that starts with what happened, such as `no-fingerprints` or `reading-changed-stock`.** A search for `[stock-` then misses them.
- **A suppression of `stock-parameter-set` above the line of the case.** It adds a third site to the two of a test and a module.

## Decision Outcome

**Reach:** `crates/**` `tests/**` `/LANDSCAPE.md` `/CONTEXT.md`

**Area:** strictness

**A suppression is an outcome that the report shows, and not a switch.**

- **A [suppression](../../CONTEXT.md#suppression) names one strict check and gives a reason, in one comment.** purba's Rust alone reads a suppression, so it is a comment, as [a test carries a # purba: comment for what purba alone reads, and a piece for what Python runs](a-test-carries-a-purba-comment-for-what-purba-alone-reads-and-a-piece-for-what-python-runs.md#decision-outcome) says.
- **A suppression acts at a test or a module, and not at a class.** A test's suppression is `# purba: suppress[<check>] <reason>`, on its own line directly above the test's first decorator, or above its `def` when it has none. No blank line separates them. Several suppressions can stack, each with one name. A suppression of `stock-parameter-set`, `same-inputs` or `value-by-position` sits above the test, and not above the `case(…)` that breaks it. It covers each case of the test.

  A module's suppression is `# purba: suppress-module[<check>] <reason>`, above its first statement other than its docstring. purba refuses a path pattern in a file of configuration, because nobody reads it beside the test.
- **Each strict check has a name: its breach, in the glossary's words, in kebab case.** A refused line puts the name in brackets before the words of each check, such as `[computed-expected] line 7 compares to the name obj, and an expected value is a literal`. A name about a [stock](../../CONTEXT.md#stock) starts with `stock-`, so `[stock-` finds each. A project error that no strict check gives can put a name in brackets too, such as `[unnamed-path]`, `[name-near]` and `[reaped]`. Such a name sits in no tier. A reason that says purba cannot call the test, or build a case of it, has no name and no bracket.
- **Each check sits in one tier.** [The refusal of a check in the practice tier says where a test suppresses it](the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it.md#decision-outcome).

  | tier | checks |
  |---|---|
  | the [practice tier](../../CONTEXT.md#practice-tier): a suppression turns its violation into a warning, and the test runs | `foreign-decorator` `foreign-framework` `name-bound-again` `not-one-comparison` `computed-expected` `second-path` `assert-before-expectation` `swallowed-raise` `patched-name` `mock-without-spec` `iterator-read` `type-alone` `stock-parameter-set` [but for a `Shared` stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) `temporary-directory-left` `file-changed-in-tree` `default-with-cases` `same-inputs` `process-left-alive` `task-left-pending` `task-raised` `value-by-position` `act-after-piece` `unexpected-warning` `ignored-exception` `immutable-input` `piece-in-helper` `piece-holds-two` `piece-shares-with` `not-repeatable` [`tolerance-by-hand`](a-test-compares-a-computed-float-by-an-approx.md#decision-outcome) |
  | never suppressed: a suppressed one would let an outcome stand on what purba did not check | `no-expectation` `readings-differ` `assert-in-reading` `piece-in-reading` `hook-replaced` `no-item` `stock-without-fingerprints` `stock-changed-in-reading` `stock-left-changed` `temporary-directory-changed-in-reading` `warns-in-raises` |
  | never suppressed: its line sits on the module that took a stock first, as [the cases of a run can share one stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) says, and another selection moves it to another module | `stock-left-process` |
  | never suppressed: purba reads no expectation of such a test, so a suppression cannot help | `def-under-block` `name-without-def` `returned-value` `case-of-another-module` `piece-arguments` |
  | no name: purba cannot call the test, or build a case of it, so a suppression cannot help | a generator, a parameter with no default of a test with no `case(…)`, a case that leaves out an input with no default, a test in a class, a case that names a fixture, a `case(…)` with no name of its own, two `use(…)` that set the parameters of one fixture, the fixture of a stock that subclasses more than one, or none, of `Samples`, `Checkpoints` and `Shared`, an input that fixtures cannot build, a parameter of a fixture with no default, a cycle of fixtures, an async fixture of a sync test, a fixture's value that is a coroutine or an async generator, a fixture whose function yields, a `case(…)` that unpacks an input by `*` or `**`, a key that the test does not take, a stock that lacks a method of its base, a `Checkpoints` or a `Shared` stock whose class its own name does not give, a stock whose method yields, or is `async` in a sync test or in a `Shared` stock, a value of a stock's method that is a coroutine or an async generator |

- **A tester suppresses a check that execution sees as one that selection sees.** The case then gets the outcome that it would get without that check.
- **The report shows each suppressed verdict as a warning under the line of its case, and its reason on the line below.** The warning reads `⚠ suppressed [<check>] <words>`. It shows under a case that passed, failed or is a [known failure](../../CONTEXT.md#known-failure), or that an error blocked. A suppressed verdict is never the outcome of its case.
- **One check of one test gives one suppressed verdict.** A check of selection or of the paths that one test breaks on two lines gives one warning, which joins both clauses. For an assert before the first expectation, the warning names the first such assert.
- **The count line counts each suppressed verdict after the errors, such as `; 5 suppressed`.** A suppressed verdict changes no exit code.
- **Each fault of a `# purba:` comment is a project error.** A suppression with a fault does not count. A fault is a `# purba:` comment that reads as no suppression, no [tag](../../CONTEXT.md#tag), no [known failure](../../CONTEXT.md#known-failure) and no [`timeout`](a-case-may-run-for-60-s-by-default.md#decision-outcome).

  A suppression or a known failure with no reason is a fault, and so is a `timeout` with a wrong value. A site that names one check twice has a fault. A name that no check has is a fault. A suppression of a check outside the practice tier is a fault. A `suppress[…]`, a `tag[…]`, a `known_failure[…]` or a `timeout[…]` above no test is a fault. A `suppress-module[…]` below the module's first statement is a fault.

  A prefix near `purba:`, in upper or lower case, as [purba names every name the fewest edits from an unknown word](purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query.md#decision-outcome) decides, is a near prefix. A near prefix is a fault, when the rest reads as a suppression, a tag, a known failure or a `timeout`. Its line reads `line 4 starts # pruba:; did you mean # purba: tag[smoke]?`.

  A fault directly above a test refuses that test. Any other fault is the module's, and blocks each test of the module.
- **purba counts a suppression as used only when it turns a violation of a selected test into a warning.** A verdict of `unknown` or `clean` passes through it unchanged.
- **A suppression that purba judged and that suppresses nothing is a project error, and fails the run.** If purba only warned about such a suppression, the suppression would stay. The Python study above finds suppressions that suppress nothing common.
- **purba judges a suppression of a check that selection sees at each test that purba can call, whether selection refuses the test or not.**
- **purba judges a suppression of a check that execution sees only in a case where execution read the paths of the act.** A case that raised leaves such a suppression unjudged. A case that a project error blocked before execution read its paths, and a test that did not run, leave it unjudged too. purba never judges a suppression of `not-repeatable`, as [a test that does not repeat is a breach of its case](a-test-that-does-not-repeat-is-a-breach-of-its-case.md#decision-outcome) says.
- **A suppression of `value-by-position` counts as used when selection or execution turns its breach into a warning.** Selection sees it in a `case(…)`, and execution sees it in a `use(…)`. purba judges it as a suppression of a check that execution sees.
- **A suppression that reaches a test that purba cannot call stays unjudged, whether it sits above the test or is the module's.**
- **purba judges a module's suppression only when it judged that suppression at each test that the suppression reaches.** A module's suppression of a check reaches no test when each test carries its own suppression of that check, so it suppresses nothing. When the module defines one test twice, with a suppression of one check above each `def`, the second suppression reaches no test.
- **An unused suppression changes no outcome and no warning of a case.** Its line is a project error of the module. [A tester reads a line for each case](a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md#decision-outcome) places it. The line reads `line <n> suppresses <check>, which <test> does not break`, or `line <n> suppresses <check>, which no test of the module breaks` for a module's suppression. The line of a suppression that reaches no test names what takes its place: `line <n> suppresses <check>, which line <m> already suppresses for <test>`, or `line <n> suppresses <check>, which each test of the module suppresses itself` for a module's suppression. In a module with no test, the line of a module's suppression reads `line <n> suppresses <check> in a module with no test`.

  No test that the suppression reaches breaks the check that it suppresses. So the line names no check in brackets, since the name of a check is its breach.
- **An [integrator](../../CONTEXT.md#integrator) caps the suppressed verdicts with a configuration key and a flag.** The cap bounds how many violations a tester suppresses, whether a person or an agent occupies the tester. Where the integrator sets both, the lower value applies. The integrator can refuse every suppression with the cap.
- **The cap counts verdicts and not sites.** A count of sites would charge a module suppression once, however many verdicts it suppresses. A run over the cap fails. The report still lists every suppressed verdict.
- **The cap only tightens strictness, so it is not a switch.**

**Downside:**

- **A suppression hides a true violation as well as a false positive.** purba cannot judge a reason. The Java study above finds false positives a minor share of suppressions.
- **A suppressed fault that fixtures sees shows no warning when the case stops before its call.** Another fault, a raise, a coroutine, a stock that does not open, or a block can stop it.
- **A module suppression covers tests that the tester did not read.**
- **A better check fails a run whose suppression it empties.** The tester must then remove the suppression.
- **purba reports an unused suppression above a test whose act raises only in a run in which the act returns.**
- **A run with a failed case exits 1, even when a suppression is unused.** Its exit code alone does not show an unused suppression.
- **The rule for configuration admits a value that states no fact about the project.** [A concern is what no part can own](a-concern-is-what-no-part-can-own.md#decision-outcome) calls the line between a fact and a switch thin. The cap moves that line.
- **Execution keeps a copy of the names of the checks of the practice tier that it sees.** Selection's table holds each name. Execution cannot reach selection. A test of command, which reaches both, fails when the copy and the table differ. Execution still names each fault that it sees as a literal. The tests quote each name.
- **A tester cannot suppress a `def` under a block, a test name with no `def`, or a `return` of a value.** The tester rewrites such a test instead.
- **A tester cannot suppress a piece with a tuple of types, no type, or a value by position.** The tester gives one type, and `match=` by keyword.
- **A tester cannot suppress a case of a test of another module.** The tester moves the case beside its test.
- **A tester cannot suppress a check of a test in a class.** purba cannot call such a test, so a suppression cannot help.

## Confirmation

`mise run test:rust` checks in `crates/selection/tests/select.rs` each site, each tier and each fault of a suppression, and which suppressions selection judges and counts as used.
It checks there that purba never calls a suppression of `not-repeatable` unused, also in a module with no test.

`mise run test:rust` checks in `crates/selection/tests/tag.rs` each fault of a tag's comment, and the fault of a prefix near `purba:`.
It checks in `crates/assertion/tests/load.rs` each check that assertion makes as the test's call runs.
It checks in `crates/execution/tests/run.rs` each other check that execution sees then.
It checks that a suppression turns the breach of each into a warning.
It checks there in which cases execution judges such a suppression.

`mise run test:wheel` checks in `tests/suppress.bats` the warning under a case that passed and under one that failed, and the count line.
It checks five faults of a suppression above a test, and a fault of the module.
It checks the line of each unused suppression after the last case, and a suppression that a raise left unjudged.
It checks that a module's suppression that one test used, and a suppression above a generator, print nothing.

It checks in `tests/use_refused.bats` a suppression of `value-by-position`, and one of `stock-parameter-set`.
It checks that a suppression of `value-by-position` that only execution uses counts as used.
No command checks the cap yet.
[A flag joins the public surface only with a change that purba needs to work as a command](purbas-public-surface-starts-empty-and-has-no-plugin-api.md#decision-outcome), so the cap waits for one.

## Evidence

- **[tag-fault-lines-rating](../evidence/a-suppression-is-an-outcome-and-not-a-switch/tag-fault-lines-rating/).** The report of a blind rating of two lines, on a misspelled tag prefix and on an unused registered tag. Three raters, each in a fresh context, scored two wordings of each line beside pytest and oxitest.
- **[unused-suppression-line-rating](../evidence/a-suppression-is-an-outcome-and-not-a-switch/unused-suppression-line-rating/).** The report of a blind rating of the line of a suppression that reaches no test. Three raters, each in a fresh context, scored two wordings of the line beside pytest and oxitest.
- **[no-test-line-rating](../evidence/a-suppression-is-an-outcome-and-not-a-switch/no-test-line-rating/).** A blind rating of two wordings of the line of a module's suppression in a module with no test. Three raters in fresh contexts scored each wording beside pytest and oxitest, on ports of loguru and dateutil tests. A tick marks each claim of a rater that a fresh probe confirmed.
- **[bracket-line-probe](../evidence/a-suppression-is-an-outcome-and-not-a-switch/bracket-line-probe/).** The agent's probe on the pull request [docs(selection): say that a bracket can name no strict check](https://github.com/kalonji-tools/purba/pull/1340), as it read on 2026-11-30. On a clone of `f0a0ab22`, it runs the plain wheel, and shows that purba prints the three brackets after `project error:`.

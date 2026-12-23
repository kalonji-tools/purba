# The decision records, by area

`mise run fmt:index` writes this page from the `**Area:**` line of each record.

## Product design

- [A concern is what no part can own](decisions/a-concern-is-what-no-part-can-own.md)
- [A concern's shared names may live in a part](decisions/a-concerns-shared-names-may-live-in-a-part.md)
- [A crate joins when its relief exceeds its pain](decisions/a-crate-joins-when-its-relief-exceeds-its-pain.md)
- [A design in depth waits for what it assumes](decisions/a-design-in-depth-waits-for-what-it-assumes.md)
- [A forecast finds the crates for each stated need](decisions/a-forecast-finds-the-crates-for-each-stated-need.md)
- [A gate refuses each invariant a tool can see, from the first code it reads](decisions/a-gate-refuses-each-invariant-a-tool-can-see.md)
- [A pinned candidate decides when a milestone is done](decisions/a-pinned-candidate-decides-when-a-milestone-is-done.md)
- [An invariant needs no design of its own](decisions/an-invariant-needs-no-design-of-its-own.md)
- [Each fact about a run is found once, by the part that sees it, and crosses as plain data](decisions/each-fact-is-found-once-by-the-part-that-sees-it.md)
- [Each part is a crate](decisions/each-part-is-a-crate.md)
- [Every crate lives under crates/](decisions/every-crate-lives-under-crates.md)
- [Every part of the skeleton is Rust, inside the extension module](decisions/every-part-of-the-skeleton-is-rust-inside-the-extension-module.md)
- [A script calculates the order of design, and only a changed input moves it](decisions/only-a-changed-input-moves-the-order-of-design.md)
- [purba divides by responsibility and not by language](decisions/purba-divides-by-responsibility-and-not-by-language.md)
- [purba ranks an honest outcome first](decisions/purba-ranks-an-honest-outcome-first.md)
- [purba runs inside the tester's interpreter](decisions/purba-runs-inside-the-testers-interpreter.md)
- [purba runs on Linux and macOS, and a Windows user runs it under WSL](decisions/purba-runs-on-linux-and-macos.md)
- [purba supports a Python that has two years left](decisions/purba-supports-a-python-with-two-years-left.md)
- [purba's public surface starts empty and has no plugin API](decisions/purbas-public-surface-starts-empty-and-has-no-plugin-api.md)

## One part or concern

### command

- [A command test checks only command's rules](decisions/a-command-test-checks-only-commands-rules.md)
- [A test module keeps its asserts under -O, and a run under -O warns that no other assert runs](decisions/a-test-module-keeps-its-asserts-under-o.md)
- [A tester reads a line for each case](decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md)
- [Command lends one parse to selection and assertion](decisions/command-lends-one-parse-to-selection-and-assertion.md)

### selection

- [A module resets at its top, and purba has no `@before` and neither calls nor refuses `setup_module` or `setup_function`](decisions/a-module-resets-at-its-top-and-purba-has-no-before-and-neither-calls-nor-refuses-setup-module-or-setup-function.md)
- [A stand-in enters a test as an argument, so selection refuses a patch and a mock with no spec](decisions/a-stand-in-enters-a-test-as-an-argument.md)
- [A test carries only purba's own decorators](decisions/a-test-carries-only-purbas-own-decorators.md)
- [A test expects a raise by raises and a warning by warns](decisions/a-test-expects-a-raise-by-raises-and-a-warning-by-warns.md)
- [A test module imports no other test framework, so selection refuses an import of pytest](decisions/a-test-module-imports-no-other-test-framework.md)
- [A test returns nothing, and the first part that sees a breach of a test refuses it](decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md)
- [A test that expects a raise names more than its type, so selection refuses an except that only passes](decisions/a-test-that-expects-a-raise-names-more-than-its-type.md)
- [An id spells a case by the name that binds it](decisions/an-id-spells-a-case-by-the-name-that-binds-it.md)
- [An input may sit inside the expected list, tuple, set or dict](decisions/an-input-may-sit-inside-the-expected-list-tuple-set-or-dict.md)
- [`isinstance` takes a class by its name, and `startswith` and `endswith` take an expected value](decisions/isinstance-takes-a-class-by-its-name-and-startswith-and-endswith-take-an-expected-value.md)
- [purba names every name the fewest edits from an unknown word, within a third of it outside a query](decisions/purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query.md)
- [purba picks a test by its name, and the tests of a run by one query](decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md)

### query

- [purba names every name the fewest edits from an unknown word, within a third of it outside a query](decisions/purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query.md)
- [purba picks a test by its name, and the tests of a run by one query](decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md)

### parsing

- [A failed expectation shows its expected value and its reading](decisions/a-failed-expectation-shows-its-expected-value-and-its-reading.md)
- [A failed line quotes each expectation that did not hold, or else the last assert that did not hold, without its comments](decisions/a-failed-line-quotes-the-last-assert-that-did-not-hold-without-its-comments.md)
- [CPython alone refuses a module that its compiler refuses](decisions/cpython-alone-refuses-a-module-that-its-compiler-refuses.md)
- [CPython alone refuses the syntax that its version lacks](decisions/cpython-alone-refuses-the-syntax-that-its-version-lacks.md)
- [Parsing decodes a module by its declaration, with CPython's codecs](decisions/parsing-decodes-a-module-by-its-declaration-with-cpythons-codecs.md)
- [Parsing hands on no tree that ruff recovered](decisions/parsing-hands-on-no-tree-that-ruff-recovered.md)
- [Parsing matches the shape of each expectation in Rust, on ruff's AST](decisions/parsing-matches-the-shape-of-each-expectation-in-rust-on-ruffs-ast.md)
- [Parsing refuses a byte that is not UTF-8 in a comment, as CPython 3.14.1 does](decisions/parsing-refuses-a-byte-that-is-not-utf-8-in-a-comment.md)
- [Parsing refuses a module that opens a bracket inside 200 others](decisions/parsing-refuses-a-module-that-opens-a-bracket-inside-200-others.md)
- [Parsing refuses a module whose chain of operators reaches 6,000](decisions/parsing-refuses-a-module-whose-chain-of-operators-reaches-6000.md)
- [purba parses Python with ruff's parser](decisions/purba-parses-python-with-ruff.md)

### dispatch

- [A worker loads each module once, and command hands each module once](decisions/a-worker-loads-each-module-once.md)
- [Each test runs in a process of its own](decisions/each-test-runs-in-a-process-of-its-own.md)

### execution

- [A case that holds a file descriptor it opened reads its later expectations by replay](decisions/a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay.md)
- [A case that holds a shared mapping it made reads its later expectations by replay](decisions/a-case-that-holds-a-shared-mapping-it-made-reads-its-later-expectations-by-replay.md)
- [A failed expectation shows its expected value and its reading](decisions/a-failed-expectation-shows-its-expected-value-and-its-reading.md)
- [A failed line quotes each expectation that did not hold, or else the last assert that did not hold, without its comments](decisions/a-failed-line-quotes-the-last-assert-that-did-not-hold-without-its-comments.md)
- [A known failure is an outcome, and fails its case once each expectation holds](decisions/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds.md)
- [A load that leaves a file descriptor or a shared mapping makes each test load its module](decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md)
- [A module resets at its top, and purba has no `@before` and neither calls nor refuses `setup_module` or `setup_function`](decisions/a-module-resets-at-its-top-and-purba-has-no-before-and-neither-calls-nor-refuses-setup-module-or-setup-function.md)
- [A replay runs to the end of its test and undoes each stock, and what it leaves is a breach of its case](decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md)
- [A test expects a raise by raises and a warning by warns](decisions/a-test-expects-a-raise-by-raises-and-a-warning-by-warns.md)
- [A warning that the test does not expect is a project error of its case](decisions/a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case.md)
- [A worker loads each module once, and command hands each module once](decisions/a-worker-loads-each-module-once.md)
- [Each test runs in a process of its own](decisions/each-test-runs-in-a-process-of-its-own.md)
- [Execution calls a test by its function's name, and reporting prints the identity it is given](decisions/execution-calls-a-test-by-its-functions-name.md)
- [Execution refuses a fixture whose function yields](decisions/execution-refuses-a-fixture-whose-function-yields.md)
- [Execution refuses an async fixture until purba runs an async test](decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md)
- [purba ends each child that the process of a case leaves alive](decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md)
- [purba puts a case's temporary directory back after each fork that reads an expectation alone](decisions/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone.md)

### fixtures

- [A case picks a fixture, sets a fixture's parameter, and nests `use` to reach a deeper one](decisions/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md)
- [A case sits in the module of its test](decisions/a-case-sits-in-the-module-of-its-test.md)
- [A module resets at its top, and purba has no `@before` and neither calls nor refuses `setup_module` or `setup_function`](decisions/a-module-resets-at-its-top-and-purba-has-no-before-and-neither-calls-nor-refuses-setup-module-or-setup-function.md)
- [A replay runs to the end of its test and undoes each stock, and what it leaves is a breach of its case](decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md)
- [A test with no `case(…)` names the fixture of each input](decisions/a-test-names-the-fixture-of-each-input.md)
- [A test names two values of one type by two fixtures](decisions/a-test-names-two-values-of-one-type-by-two-fixtures.md)
- [A test with cases has no default and no duplicate case](decisions/a-test-with-cases-has-no-default-and-no-duplicate-case.md)
- [An id spells a case by the name that binds it](decisions/an-id-spells-a-case-by-the-name-that-binds-it.md)
- [Execution refuses a fixture whose function yields](decisions/execution-refuses-a-fixture-whose-function-yields.md)
- [Execution refuses an async fixture until purba runs an async test](decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md)
- [Fixtures undoes only a stock, even after a first interrupt](decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md)
- [Fixtures undoes stocks in reverse order, and a stock's method that raises is a project error](decisions/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md)
- [purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md)
- [purba names every name the fewest edits from an unknown word, within a third of it outside a query](decisions/purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query.md)

### assertion

- [A bool equals only a bool in an expectation](decisions/a-bool-equals-only-a-bool-in-an-expectation.md)
- [A case that holds a file descriptor it opened reads its later expectations by replay](decisions/a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay.md)
- [A case that holds a shared mapping it made reads its later expectations by replay](decisions/a-case-that-holds-a-shared-mapping-it-made-reads-its-later-expectations-by-replay.md)
- [A failed expectation shows its expected value and its reading](decisions/a-failed-expectation-shows-its-expected-value-and-its-reading.md)
- [A failed line quotes each expectation that did not hold, or else the last assert that did not hold, without its comments](decisions/a-failed-line-quotes-the-last-assert-that-did-not-hold-without-its-comments.md)
- [A line of a breach starts with its test, and a replay names its expectation on the row under it](decisions/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it.md)
- [A loaded module joins sys.modules under its file's name, without .py](decisions/a-loaded-module-joins-sys-modules-under-its-files-name.md)
- [A module that binds a name purba adds is a project error](decisions/a-module-that-binds-a-name-purba-adds-is-a-project-error.md)
- [A module whose load fails leaves sys.modules as it found it](decisions/a-module-whose-load-fails-leaves-sys-modules-as-it-found-it.md)
- [A raises or a warns in a helper of the test module is a project error](decisions/a-raises-or-a-warns-in-a-helper-of-the-test-module-is-a-project-error.md)
- [A test expects a raise by raises and a warning by warns](decisions/a-test-expects-a-raise-by-raises-and-a-warning-by-warns.md)
- [A test module keeps its asserts under -O, and a run under -O warns that no other assert runs](decisions/a-test-module-keeps-its-asserts-under-o.md)
- [A tuple assert keeps CPython's warning, and selection refuses a test that ends with one](decisions/a-tuple-assert-keeps-cpythons-warning-and-counts-as-no-assert.md)
- [An expectation that reads only inputs that no act can change is a project error](decisions/an-expectation-that-reads-only-inputs-that-no-act-can-change-is-a-project-error.md)
- [An input may sit inside the expected list, tuple, set or dict](decisions/an-input-may-sit-inside-the-expected-list-tuple-set-or-dict.md)
- [Assertion's rewrite crosses each part whole, and only assertion opens it](decisions/assertions-rewrite-crosses-each-part-whole-and-only-assertion-opens-it.md)
- [`isinstance` takes a class by its name, and `startswith` and `endswith` take an expected value](decisions/isinstance-takes-a-class-by-its-name-and-startswith-and-endswith-take-an-expected-value.md)
- [purba puts a case's temporary directory back after each fork that reads an expectation alone](decisions/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone.md)

### reporting

- [A bool equals only a bool in an expectation](decisions/a-bool-equals-only-a-bool-in-an-expectation.md)
- [A failed expectation shows its expected value and its reading](decisions/a-failed-expectation-shows-its-expected-value-and-its-reading.md)
- [A failed line quotes each expectation that did not hold, or else the last assert that did not hold, without its comments](decisions/a-failed-line-quotes-the-last-assert-that-did-not-hold-without-its-comments.md)
- [A run exits 0 only when it checked something and every case passed or is a known failure](decisions/a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md)
- [A test that selection refuses prints before any test runs](decisions/a-test-that-selection-refuses-prints-before-any-test-runs.md)
- [Command hands reporting each line from before dispatch takes the module](decisions/command-hands-reporting-each-line-from-before-dispatch-takes-the-module.md)
- [Reporting renders the exit code, and command returns it](decisions/reporting-renders-the-exit-code-and-command-returns-it.md)
- [Reporting writes each line as dispatch hands it the test](decisions/reporting-writes-each-line-as-dispatch-hands-it-the-test.md)
- [The refusal of a check in the practice tier says where a test suppresses it](decisions/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it.md)
- [The report names only the free-threaded flag](decisions/the-report-names-only-the-free-threaded-flag.md)

### the Rust/Python seam

- [A test carries a # purba: comment for what purba alone reads, and a piece for what Python runs](decisions/a-test-carries-a-purba-comment-for-what-purba-alone-reads-and-a-piece-for-what-python-runs.md)
- [The Rust/Python seam is a kit of pieces that a test imports and that fit together](decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md)
- [purba crosses the seam in execution, assertion, parsing, fixtures and kit](decisions/the-skeleton-crosses-the-seam-in-execution-and-assertion.md)

### strictness

- [A case of each strict check shows its refusal and its departure](decisions/a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md)
- [A concern's shared names may live in a part](decisions/a-concerns-shared-names-may-live-in-a-part.md)
- [A known failure is an outcome, and fails its case once each expectation holds](decisions/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds.md)
- [A raises or a warns in a helper of the test module is a project error](decisions/a-raises-or-a-warns-in-a-helper-of-the-test-module-is-a-project-error.md)
- [A stand-in enters a test as an argument, so selection refuses a patch and a mock with no spec](decisions/a-stand-in-enters-a-test-as-an-argument.md)
- [A suppression is an outcome and not a switch](decisions/a-suppression-is-an-outcome-and-not-a-switch.md)
- [A test expects a raise by raises and a warning by warns](decisions/a-test-expects-a-raise-by-raises-and-a-warning-by-warns.md)
- [A test module imports no other test framework, so selection refuses an import of pytest](decisions/a-test-module-imports-no-other-test-framework.md)
- [A test module keeps its asserts under -O, and a run under -O warns that no other assert runs](decisions/a-test-module-keeps-its-asserts-under-o.md)
- [A test that expects a raise names more than its type, so selection refuses an except that only passes](decisions/a-test-that-expects-a-raise-names-more-than-its-type.md)
- [A warning that the test does not expect is a project error of its case](decisions/a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case.md)
- [An expectation that reads only inputs that no act can change is a project error](decisions/an-expectation-that-reads-only-inputs-that-no-act-can-change-is-a-project-error.md)
- [purba ends each child that the process of a case leaves alive](decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md)
- [purba is always strict](decisions/purba-is-always-strict.md)
- [The refusal of a check in the practice tier says where a test suppresses it](decisions/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it.md)

### configuration

- [purba names every name the fewest edits from an unknown word, within a third of it outside a query](decisions/purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query.md)
- [purba reads configuration from six levels, and the higher level overwrites the lower](decisions/purba-reads-configuration-from-six-levels.md)

### interrupt handling

- [A KeyboardInterrupt that no signal caused is the test's own raise](decisions/a-keyboardinterrupt-that-no-signal-caused-is-the-tests-own-raise.md)
- [A process that a test forks has the signal handlers it has without purba](decisions/a-process-that-a-test-forks-has-the-signal-handlers-it-has-without-purba.md)
- [An interrupt puts back no more than a normal end does](decisions/an-interrupt-puts-back-no-more-than-a-normal-end-does.md)
- [An interrupt stops the run, and a second one exits at once](decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md)
- [An interrupted run prints its count, and dies by the signal](decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md)
- [Fixtures undoes only a stock, even after a first interrupt](decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md)
- [purba ends each child that the process of a case leaves alive](decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md)

### errors

- [A blocked test has no outcome](decisions/a-blocked-test-has-no-outcome.md)
- [A case of each kind checks that no failure prints as another kind](decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md)
- [A failure's kind is what the part that first sees it observes](decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md)
- [A line names its kind in the glossary's words](decisions/a-line-names-its-kind-in-the-glossarys-words.md)
- [A line of a breach starts with its test, and a replay names its expectation on the row under it](decisions/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it.md)
- [A load that raised names the top-level line where it stopped, and the frame that raised](decisions/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised.md)
- [A panic inside a test gives that test an internal error](decisions/a-panic-inside-a-test-gives-that-test-an-internal-error.md)
- [A test causes an internal error through a switch that only a test build carries](decisions/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries.md)
- [A test of the wheel makes each fork fail through a library it preloads](decisions/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads.md)
- [An error says its kind, and reporting takes eight ways in](decisions/an-error-says-its-kind-and-reporting-takes-four-ways-in.md)
- [An error stops only the work that depends on it](decisions/an-error-stops-only-the-work-that-depends-on-it.md)
- [An outcome and an error live in a crate that links no Python](decisions/an-outcome-and-an-error-live-in-a-crate-that-links-no-python.md)
- [Fixtures undoes stocks in reverse order, and a stock's method that raises is a project error](decisions/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md)
- [Of the exceptions CPython ignores, only a thread's is a project error](decisions/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error.md)
- [purba names every name the fewest edits from an unknown word, within a third of it outside a query](decisions/purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query.md)

## The pull-request workflow

- [A blind rating shows each form's strong and weak points on the criteria its spec names, and ranks no form](decisions/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md)
- [A change is specified before it is built](decisions/a-change-is-specified-before-it-is-built.md)
- [A commit message outlives its review](decisions/a-commit-outlives-its-review.md)
- [A form that a tester meets is rated blind before it is decided](decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md)
- [A gate's job counts only by a token that GitHub signed for its run](decisions/a-gate-counts-only-by-a-token-github-signed-for-its-run.md)
- [A prototype's branch goes when its map closes](decisions/a-prototypes-branch-goes-when-its-map-closes.md)
- [`main` requires only `Sign-off`, and accepts it only from `purba-sign`](decisions/a-required-check-of-main-counts-only-from-github-actions.md)
- [A standard a gate cannot decide does not become a gate](decisions/a-standard-a-gate-cannot-decide-does-not-become-a-gate.md)
- [A test critique reads a change's tests before its code is pushed](decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md)
- [A test that a finding asks for may pass before the code, when the change keeps what it checks, and then fails under a mutant](decisions/a-test-that-a-finding-asks-for-may-pass-before-the-code.md)
- [An artifact is rewritten until its direction is agreed](decisions/an-artifact-is-rewritten-until-its-direction-is-agreed.md)
- [An implementation follows test-driven development](decisions/an-implementation-follows-test-driven-development.md)
- [An outside contribution is applied, not merged](decisions/an-outside-contribution-is-applied-not-merged.md)
- [Liability is recorded from the act that makes it true](decisions/liability-is-recorded-from-the-act-that-makes-it-true.md)
- [One pull request answers one issue](decisions/one-pull-request-answers-one-issue.md)
- [purba records delegation and does not prevent it](decisions/purba-records-delegation-and-does-not-prevent-it.md)
- [Architectural significance is declared, not detected](decisions/significance-is-declared-not-detected.md)
- [The agent that marks a pull request ready watches it](decisions/the-agent-that-marks-a-pull-request-ready-watches-it.md)
- [The person owns the Decision Outcome](decisions/the-person-owns-the-decision-outcome.md)
- [The `sign` job signs only the pull request into `main`](decisions/the-sign-job-signs-only-the-pull-request-into-main.md)

## How a record is written

- [A claim links what decides it](decisions/a-claim-links-what-decides-it.md)
- [A commit message outlives its review](decisions/a-commit-outlives-its-review.md)
- [A figure in a record is a fence GitHub renders](decisions/a-figure-in-a-record-is-a-fence-github-renders.md)
- [A link whose server does not answer passes the link gate with a warning](decisions/a-link-whose-server-does-not-answer-passes-the-link-gate-with-a-warning.md)
- [A location inherits its readers](decisions/a-location-inherits-its-readers.md)
- [A new question gets a new record](decisions/a-new-question-gets-a-new-record.md)
- [A part-of-speech tagger decides the tense rule](decisions/a-part-of-speech-tagger-decides-the-tense-rule.md)
- [A decision record is rewritten, not amended](decisions/a-record-is-rewritten-not-amended.md)
- [A record keeps a copy of the evidence it cites](decisions/a-record-keeps-a-copy-of-the-evidence-it-cites.md)
- [A record names every location where it applies](decisions/a-record-names-every-location-where-it-applies.md)
- [A record names its area, and docs/README.md lists the records by area](decisions/a-record-names-its-area-and-docs-readme-lists-the-records-by-area.md)
- [A record names the role, not the kind of entity, unless the kind is what it decides](decisions/a-record-names-the-role-not-the-kind-of-entity.md)
- [A refusal states the rule, why it holds, and where it was found](decisions/a-refusal-states-the-rule-why-it-holds-and-where-it-was-found.md)
- [A register belongs to one location](decisions/a-register-belongs-to-one-location.md)
- [A term belongs to the glossary](decisions/a-term-belongs-to-the-glossary.md)
- [An actor is what it does, not what it is](decisions/an-actor-is-what-it-does-not-what-it-is.md)
- [An artifact holds the minimum that conveys its point](decisions/an-artifact-holds-the-minimum-that-conveys-its-point.md)
- [An unpublished comment carries what no other location carries](decisions/an-unpublished-comment-carries-what-no-other-location-carries.md)
- [purba borrows from Simplified Technical English rather than adopting it](decisions/purba-borrows-from-simplified-technical-english-rather-than-adopting-it.md)
- [Architectural significance is declared, not detected](decisions/significance-is-declared-not-detected.md)
- [The decision sentence is the winner, and Considered Options holds only what lost](decisions/the-decision-sentence-is-the-winner-and-considered-options-holds-only-what-lost.md)
- [The glossary stays open, and a gate rewrites each word it avoids](decisions/the-glossary-stays-open-and-a-gate-rewrites-each-word-it-avoids.md)
- [The person owns the Decision Outcome](decisions/the-person-owns-the-decision-outcome.md)

## Repository tooling

- [A change to the landscape starts no job of the build](decisions/a-change-to-the-landscape-starts-no-job-of-the-build.md)
- [A crate joins when its relief exceeds its pain](decisions/a-crate-joins-when-its-relief-exceeds-its-pain.md)
- [A failure report comments only on an issue that `GITHUB_TOKEN` opened](decisions/a-failure-report-comments-only-on-an-issue-that-github-token-opened.md)
- [A forecast finds the crates for each stated need](decisions/a-forecast-finds-the-crates-for-each-stated-need.md)
- [A gate owns the mechanical standard](decisions/a-gate-owns-the-mechanical.md)
- [A gate reads its marks on the base branch](decisions/a-gate-reads-its-marks-on-the-base-branch.md)
- [A gate refuses each invariant a tool can see, from the first code it reads](decisions/a-gate-refuses-each-invariant-a-tool-can-see.md)
- [A normaliser's style is chosen for the reader of the code](decisions/a-normalisers-style-is-chosen-for-the-human-who-reads-the-code.md)
- [A part-of-speech tagger decides the tense rule](decisions/a-part-of-speech-tagger-decides-the-tense-rule.md)
- [A path not marked to skip starts the gate](decisions/a-path-not-marked-to-skip-starts-the-gate.md)
- [A record names its area, and docs/README.md lists the records by area](decisions/a-record-names-its-area-and-docs-readme-lists-the-records-by-area.md)
- [A refusal states the rule, why it holds, and where it was found](decisions/a-refusal-states-the-rule-why-it-holds-and-where-it-was-found.md)
- [A script that needs a Rust library is a cargo script](decisions/a-script-that-needs-a-rust-library-is-a-cargo-script.md)
- [A standard a gate cannot decide does not become a gate](decisions/a-standard-a-gate-cannot-decide-does-not-become-a-gate.md)
- [A task is named for what it does to the tree](decisions/a-task-is-named-for-what-it-does-to-the-tree.md)
- [A test causes an internal error through a switch that only a test build carries](decisions/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries.md)
- [A test of the wheel makes each fork fail through a library it preloads](decisions/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads.md)
- [A workflow is granted an identity, not a power](decisions/a-workflow-is-granted-an-identity-not-a-power.md)
- [A workflow names each action by its commit](decisions/a-workflow-names-each-action-by-its-commit.md)
- [bats tests the installed wheel from outside purba](decisions/bats-tests-the-installed-wheel-from-outside-purba.md)
- [CI runs a lane of the lint only when a path it reads changes](decisions/ci-runs-a-lane-of-the-lint-only-when-a-path-it-reads-changes.md)
- [Configuration takes the first location its tool reads](decisions/configuration-takes-the-first-location-its-tool-reads.md)
- [Dependabot proposes each newer action](decisions/dependabot-proposes-each-newer-action.md)
- [Every crate lives under crates/](decisions/every-crate-lives-under-crates.md)
- [One file marks every tracked path for each gate that can skip](decisions/one-file-marks-every-tracked-path-for-each-gate-that-can-skip.md)
- [One manifest declares each package](decisions/one-manifest-declares-each-package.md)
- [One workflow runs every gate of a pull request](decisions/one-workflow-runs-every-gate-of-a-pull-request.md)
- [A script calculates the order of design, and only a changed input moves it](decisions/only-a-changed-input-moves-the-order-of-design.md)
- [Only GitHub runs what lives under `.github`](decisions/only-github-runs-what-lives-under-github.md)
- [purba carries no tool manager beside mise, and no compiler of its own](decisions/purba-carries-no-tool-manager-beside-mise-and-no-compiler-of-its-own.md)
- [purba meets the next trait solver before it stabilizes](decisions/purba-meets-the-next-trait-solver-before-it-stabilizes.md)
- [purba runs on Linux and macOS, and a Windows user runs it under WSL](decisions/purba-runs-on-linux-and-macos.md)
- [purba supports a Python that has two years left](decisions/purba-supports-a-python-with-two-years-left.md)
- [purba writes its scripts in bash until purba can test them](decisions/purba-writes-its-scripts-in-bash-until-purba-can-test-them.md)
- [The crate carries an rlib](decisions/the-crate-carries-an-rlib.md)
- [The decision sentence is the winner, and Considered Options holds only what lost](decisions/the-decision-sentence-is-the-winner-and-considered-options-holds-only-what-lost.md)
- [The glossary stays open, and a gate rewrites each word it avoids](decisions/the-glossary-stays-open-and-a-gate-rewrites-each-word-it-avoids.md)
- [The nightly is named by a date](decisions/the-nightly-is-named-by-a-date.md)
- [The zip alerts of check-prose are dismissed as unused](decisions/the-zip-alerts-of-check-prose-are-dismissed-as-unused.md)

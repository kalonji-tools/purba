## Post pass 1 of 69388103: 16 breaches, 11 fixed, 5 for the person to decide

<details open>
<summary><a id="pass-1-breaches"></a>Breaches: 16, of which 11 are fixed and 5 are under "What you must decide"</summary>

Prose (step 4), each fixed by [`9008f967`](https://github.com/kalonji-tools/purba/pull/1578/commits/9008f967):
- **P1.** L83 of the record of a stock's undo left out the noun "faults": "Each other stock has, in this order: …, each method of its bases that it lacks". It now reads "has its faults in this order".
- **P2.** L83 said "both bases, or neither" before it named them, and the record has three bases. It now names `Samples` and `Checkpoints`.
- **P3.** L115 of the record of a case's `use` held two ideas: what stops the walk, and how a stock's faults show. A new paragraph starts at the fault that stops the walk, and the second idea is a sentence of its own.
- **P4.** The last sentence of L83 left out "picked" and "blind rating", and its link text "another" said nothing alone. It now reads "then picked each fault and its exact way out after another blind rating".

Claims (step 5) of the pull request body, each fixed by the body edit at 13:40:46Z:
- **C1.** "It holds the test alone" linked nothing. It now links `2d6c51f8`.
- **C2.** Step 1 said that the `typos` hook rewrites `dicard`, with no probe. The edit drops that reason.
- **C3.** Steps 4 and 5 gave L661, L1026, L83, L181-L184 and L188 with no commit. Each now links its line at `acffea5f`.
- **C4.** Step 5 said that L113 of the record of a case's `use` says the faults of a broken stock show alone. L113 names no stock, and the change edits L115. Step 5 now names L115.
- **C5.** Step 5 linked nothing for "the two lines that the person kept". It now links [the person's comment](https://github.com/kalonji-tools/purba/issues/1563#issuecomment-7766127049).

Claims (step 5) of the spec in #1570. The spec has a type, so they are not fixed. They are under "What you must decide":
- **C6.** "The blind rating of #1563 picked the version 'both'". A blind rating ranks no form. [The person picked it](https://github.com/kalonji-tools/purba/issues/1563#issuecomment-7766127049).
- **C7.** The `! refused:` block under "the runner of the rating prints" is no output of a run. [The runner](https://github.com/kalonji-tools/purba/blob/e4ab4aa3/prototypes/1015-form/rating-1551/forms/both/run.py#L3396-L3398) writes 3 spaces before `!` and 7 before each fault. The block shows 0 and 4.
- **C8.** Row 9 of the facts links a probe of the version "each", not "both". It sources "the person kept that order" to the session, and the person's comment carries it.
- **C9.** "The rating varied only the words", "a line of its own for each fault would pick a form … that no rating has scored" and "The person picked this layout in the session" link nothing, and do not say that they are unmeasured.
- **C10.** "No seed of the rating reaches it" links nothing. [`seed.py` L37-L63](https://github.com/kalonji-tools/purba/blob/e4ab4aa3/prototypes/1015-form/rating-1563/ratings/seed.py#L37-L63) decides it, and it holds.

Claims (step 5) of the record of a stock's undo, each fixed by [`9008f967`](https://github.com/kalonji-tools/purba/pull/1578/commits/9008f967):
- **C11.** L181 took [a probe of the rating's runner](https://github.com/kalonji-tools/purba/blob/e4ab4aa3/prototypes/1015-form/rating-1563/ratings/redteam.txt?plain=1#L6-L13), a script that imitates purba, as the source of purba's order. It now links the person's comment. `test_ported` of `tests/stock.bats` checks the order.
- **C12.** L182 took [another probe of the runner](https://github.com/kalonji-tools/purba/blob/e4ab4aa3/prototypes/1015-form/rating-1563/ratings/redteam.txt?plain=1#L27-L35) as its source. It now gives the cost as a result of the rule of the search, and links the person's comment.
</details>

<details>
<summary><a id="pass-1-records"></a>Records (step 3): no breach, 7 judgements</summary>

Each of these held only through a judgement:
- The layout and the rule that a raise of `inspect` ends the faults were not rated. [The rating record, L34](https://github.com/kalonji-tools/purba/blob/69388103/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L34) asks a rating for a form of the report of a run. The faults use the form that the faults of a case already have, so they pick no new form. L83 says that the rule of `inspect` is a judgement.
- Two of the four Downside lines that the change drops still hold in narrower cases. A stock of both bases with methods of both, or of neither, still gets `drop one of them`, and purba has no reason to prefer a base. A misspelled name below the cutoff of `difflib` still gets `add def`, and such a name is no misspelling. So neither is still a cost.
- [The error record, L42](https://github.com/kalonji-tools/purba/blob/69388103/docs/decisions/an-error-stops-only-the-work-that-depends-on-it.md?plain=1#L42) asks a part to name every error it finds. A stock of both bases or of neither, and a raise of `inspect`, stop the search, so purba does not find the faults after them. The case drops each fault before a broken stock, as it did before this change.
- No line of Confirmation names the new sentence of the record of a case's `use`. `test_after_a_fault` checks it, and L195 of the record of a stock's undo covers it in general words.
- The subject of `8713b1b8` names the test critique, which is review material. git-cliff skips `test:`, and the commits are reduced after the review.
- The fixtures part reads the names of the methods through `purba_kit::is_method`. These are the kit's own data, so [the record of a concern's shared names](https://github.com/kalonji-tools/purba/blob/69388103/docs/decisions/a-concerns-shared-names-may-live-in-a-part.md?plain=1#L30) owes no new row.
- The change rewrites L83 and makes no new record, since L83 already answered how the refusal of a broken stock reads.

The `# Errors` doc of `stock` copied three sentences of L83. That held only through a judgement at `69388103`. [`cf78b2b0`](https://github.com/kalonji-tools/purba/pull/1578/commits/cf78b2b0) cuts it to one line.
</details>

<details>
<summary><a id="pass-1-prose"></a>Prose (step 4): 4 breaches, 5 judgements</summary>

The four breaches are P1 to P4. Each check against a rule of [the prose record](https://github.com/kalonji-tools/purba/blob/69388103/docs/decisions/purba-borrows-from-simplified-technical-english-rather-than-adopting-it.md?plain=1#L46-L49) is a judgement. These held only through one:
- L83: "A raise of `inspect` as it reads a method ends the faults, a judgement that no rating scored." This is one idea, in the form of L81.
- L83: "A stock of both bases with a method of one base alone". "One base alone" can read as one method, and "has no method of it" fixes the reading.
- L181: "a pytest fixture that yields, ported with its `discard` dropped". These are participles, not a passive verb.
- L195: "joined by `; `" is a participle, and purba is plainly the one that joins.
- L200 is a new blank line. It splits a paragraph of eight sentences into six and two, at the change from `tests/stock.bats` to `tests/strictness.bats`.

`9008f967` also takes three weaker judgements of the pass: "The search skips" names the actor that "It skips" left to the reader, "the yield causes the lack" completes "the yield is the cause", and "The search for a rename" replaces "A rename looks".
</details>

<details>
<summary><a id="pass-1-claims"></a>Claims (step 5): 12 breaches, 5 judgements</summary>

The twelve breaches are C1 to C12. Each fact that the changed lines of the records state holds in `kit`, `fixtures` and `tests/stock.bats` at `69388103`. These held only through a judgement:
- Step 1, last item: "The line pins that the raise of `inspect` ends the list". It holds through the line that ends `; LookupError: odd` in probe 1, and through the `async def discard` of `Opaque`. It also needs `inspect` to raise on `Odd()` on each Python, which the probe of the test critique shows on 3.12.14, 3.13.13, 3.14.4 and 3.14.10t.
- Step 2, last item: "`main` prints the lines that the spec gives". The spec gives "keeps its one fault", and its link to `derive.py` L38-L48 gives the words. Probe 2 shows `main` printing both lines.
- Step 4: the link on `near` decides only that `near` is the helper of `difflib`. "picks among the functions of the class's own body that are no method of a base" is the plan's intent, and `own_functions` holds it at the head.
- The first sentence of the spec's "What" links nothing. Rows 1 and 2 of its facts decide it.
- Step 2: "a stock … for each of its five findings" is loose. Finding 3 adds a fixture, and finding 4 adds two stocks. The items list the exact set.
</details>

<details>
<summary><a id="pass-1-improve"></a>Remove or improve: 4 taken, 4 not taken</summary>

Taken, by [`cf78b2b0`](https://github.com/kalonji-tools/purba/pull/1578/commits/cf78b2b0):
1. `walk` read each stock a second time, just after `stops` refused a broken stock, so the `map_err` of [the second read](https://github.com/kalonji-tools/purba/blob/69388103/crates/fixtures/src/lib.rs#L684-L686) could never run. It was [on `main`](https://github.com/kalonji-tools/purba/blob/acffea5f/crates/fixtures/src/lib.rs#L660-L662) before this change. Now `stops` gives the base that it read, and `walk` takes it.
2. `stock` called `hasattr` twice for each method. One `partition` now gives the held and the lacked.
3. The `# Errors` doc of `stock` copied the record. It now says "Each fault of the stock, in the order that it finds them."
4. The doc of `kinds` said that it adds methods, and that only `inspect` raises. It now says that it adds an `Async` or a `Yields` fault, and that a raise as it reads a method ends it.

Not taken:
5. The choice of `drop` sits in `kit`, and the check for a `fingerprint` in `fixtures`. One home would read more simply, but a move changes `Broken` and gives the reader of the line nothing. A judgement.
6. `tests/stock/test_faults.py` puts its stocks and its tests in two blocks each. The case of `tests/stock.bats` pins each line number, so a regroup rewrites twelve lines and changes no behaviour.
7. The body of `69388103` says that the four dropped Downside lines no longer hold. Two still hold in narrower cases (see Records). Its words change when the commits are reduced.
8. The arrow from `fixtures` to `kit` in [`LANDSCAPE.md` L87](https://github.com/kalonji-tools/purba/blob/69388103/LANDSCAPE.md?plain=1#L87) names only "a default". `fixtures` also calls `stock`, `qualname`, `told`, `used`, `cased` and `under` from `main`, and now `is_method`. Not filed: a judgement that the label of an arrow summarizes.
</details>

<details>
<summary><a id="pass-1-lists"></a>Lists of records: 21 on every pull request, 79 named by this change, 383 lines that may hold a stale sentence</summary>

Each record that this change names, at `69388103`:

- [A blocked test has no outcome](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-blocked-test-has-no-outcome.md)
- [A case of each kind checks that no failure prints as another kind](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md)
- [A case of each strict check shows its refusal and its departure](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md)
- [A case picks a fixture, sets a fixture's parameter, and nests `use` to reach a deeper one](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md)
- [A case sits in the module of its test](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-case-sits-in-the-module-of-its-test.md)
- [A concern's shared names may live in a part](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-concerns-shared-names-may-live-in-a-part.md)
- [A failure's kind is what the part that first sees it observes](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md)
- [A figure in a record is a fence GitHub renders](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-figure-in-a-record-is-a-fence-github-renders.md)
- [A gate refuses each invariant a tool can see, from the first code it reads](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-gate-refuses-each-invariant-a-tool-can-see.md)
- [A KeyboardInterrupt that no signal caused is the test's own raise](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-keyboardinterrupt-that-no-signal-caused-is-the-tests-own-raise.md)
- [A known failure is an outcome, and fails its case once each expectation holds](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds.md)
- [A line names its kind in the glossary's words](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-line-names-its-kind-in-the-glossarys-words.md)
- [A load that raised names the top-level line where it stopped, and the frame that raised](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised.md)
- [A loaded module joins sys.modules under its file's name, without .py](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-loaded-module-joins-sys-modules-under-its-files-name.md)
- [A module resets at its top, and purba has no `@before` and neither calls nor refuses `setup_module` or `setup_function`](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-module-resets-at-its-top-and-purba-has-no-before-and-neither-calls-nor-refuses-setup-module-or-setup-function.md)
- [A new question gets a new record](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-new-question-gets-a-new-record.md)
- [A panic inside a test gives that test an internal error](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-panic-inside-a-test-gives-that-test-an-internal-error.md)
- [A part-of-speech tagger decides the tense rule](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-part-of-speech-tagger-decides-the-tense-rule.md)
- [A process that a test forks has the signal handlers it has without purba](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-process-that-a-test-forks-has-the-signal-handlers-it-has-without-purba.md)
- [A decision record is rewritten, not amended](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-record-is-rewritten-not-amended.md)
- [A record names its area, and docs/README.md lists the records by area](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-record-names-its-area-and-docs-readme-lists-the-records-by-area.md)
- [A record names the role, not the kind of entity, unless the kind is what it decides](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-record-names-the-role-not-the-kind-of-entity.md)
- [A replay runs to the end of its test and undoes each stock, and what it leaves is a breach of its case](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md)
- [A run exits 0 only when it checked something and every case passed or is a known failure](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md)
- [A suppression is an outcome and not a switch](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md)
- [A term belongs to the glossary](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-term-belongs-to-the-glossary.md)
- [A test carries a # purba: comment for what purba alone reads, and a piece for what Python runs](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-test-carries-a-purba-comment-for-what-purba-alone-reads-and-a-piece-for-what-python-runs.md)
- [A test carries only purba's own decorators](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-test-carries-only-purbas-own-decorators.md)
- [A test causes an internal error through a switch that only a test build carries](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries.md)
- [A test with no `case(…)` names the fixture of each input](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-test-names-the-fixture-of-each-input.md)
- [A test names two values of one type by two fixtures](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-test-names-two-values-of-one-type-by-two-fixtures.md)
- [A test returns nothing, and the first part that sees a breach of a test refuses it](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md)
- [A test that selection refuses prints before any test runs](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-test-that-selection-refuses-prints-before-any-test-runs.md)
- [A test with cases has no default and no duplicate case](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-test-with-cases-has-no-default-and-no-duplicate-case.md)
- [A tester reads a line for each case](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md)
- [A tuple assert keeps CPython's warning, and selection refuses a test that ends with one](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-tuple-assert-keeps-cpythons-warning-and-counts-as-no-assert.md)
- [A worker loads each module once, and command hands each module once](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/a-worker-loads-each-module-once.md)
- [An error says its kind, and reporting takes eight ways in](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/an-error-says-its-kind-and-reporting-takes-four-ways-in.md)
- [An error stops only the work that depends on it](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/an-error-stops-only-the-work-that-depends-on-it.md)
- [An id spells a case by the name that binds it](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/an-id-spells-a-case-by-the-name-that-binds-it.md)
- [An interrupt puts back no more than a normal end does](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/an-interrupt-puts-back-no-more-than-a-normal-end-does.md)
- [An interrupt stops the run, and a second one exits at once](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md)
- [An interrupted run prints its count, and dies by the signal](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md)
- [An outcome and an error live in a crate that links no Python](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/an-outcome-and-an-error-live-in-a-crate-that-links-no-python.md)
- [Assertion's rewrite crosses each part whole, and only assertion opens it](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/assertions-rewrite-crosses-each-part-whole-and-only-assertion-opens-it.md)
- [bats tests the installed wheel from outside purba](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md)
- [Command hands reporting each line from before dispatch takes the module](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/command-hands-reporting-each-line-from-before-dispatch-takes-the-module.md)
- [Command lends one parse to selection and assertion](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/command-lends-one-parse-to-selection-and-assertion.md)
- [Each fact about a run is found once, by the part that sees it, and crosses as plain data](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/each-fact-is-found-once-by-the-part-that-sees-it.md)
- [Each part is a crate](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/each-part-is-a-crate.md)
- [Each test runs in a process of its own](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/each-test-runs-in-a-process-of-its-own.md)
- [Every crate lives under crates/](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/every-crate-lives-under-crates.md)
- [Every part of the skeleton is Rust, inside the extension module](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/every-part-of-the-skeleton-is-rust-inside-the-extension-module.md)
- [Execution calls a test by its function's name, and reporting prints the identity it is given](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/execution-calls-a-test-by-its-functions-name.md)
- [Execution refuses a fixture whose function yields](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/execution-refuses-a-fixture-whose-function-yields.md)
- [Execution refuses an async fixture until purba runs an async test](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md)
- [Fixtures undoes only a stock, even after a first interrupt](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md)
- [Fixtures undoes stocks in reverse order, and a stock's method that raises is a project error](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md)
- [Of the exceptions CPython ignores, only a thread's is a project error](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error.md)
- [Parsing hands on no tree that ruff recovered](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/parsing-hands-on-no-tree-that-ruff-recovered.md)
- [purba borrows from Simplified Technical English rather than adopting it](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/purba-borrows-from-simplified-technical-english-rather-than-adopting-it.md)
- [purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md)
- [purba divides by responsibility and not by language](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/purba-divides-by-responsibility-and-not-by-language.md)
- [purba ends each child that the process of a case leaves alive](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md)
- [purba is always strict](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/purba-is-always-strict.md)
- [purba parses Python with ruff's parser](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/purba-parses-python-with-ruff.md)
- [purba picks a test by its name, and the tests of a run by one query](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md)
- [purba reads configuration from six levels, and the higher level overwrites the lower](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/purba-reads-configuration-from-six-levels.md)
- [purba runs inside the tester's interpreter](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/purba-runs-inside-the-testers-interpreter.md)
- [purba runs on Linux and macOS, and a Windows user runs it under WSL](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/purba-runs-on-linux-and-macos.md)
- [purba's public surface starts empty and has no plugin API](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/purbas-public-surface-starts-empty-and-has-no-plugin-api.md)
- [Reporting renders the exit code, and command returns it](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/reporting-renders-the-exit-code-and-command-returns-it.md)
- [Reporting writes each line as dispatch hands it the test](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/reporting-writes-each-line-as-dispatch-hands-it-the-test.md)
- [Architectural significance is declared, not detected](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/significance-is-declared-not-detected.md)
- [The crate carries an rlib](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/the-crate-carries-an-rlib.md)
- [The decision sentence is the winner, and Considered Options holds only what lost](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/the-decision-sentence-is-the-winner-and-considered-options-holds-only-what-lost.md)
- [The person owns the Decision Outcome](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/the-person-owns-the-decision-outcome.md)
- [The Rust/Python seam is a kit of pieces that a test imports and that fit together](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md)
- [The skeleton crosses the seam in execution, assertion and parsing](https://github.com/kalonji-tools/purba/blob/69388103ece96af26dafc12afac36d2fee4164f0/docs/decisions/the-skeleton-crosses-the-seam-in-execution-and-assertion.md)

`mise run list:records` prints the first and the third list again from the head.
</details>

<details>
<summary><a id="pass-1-coverage"></a>Coverage: what the pass read, did not measure, and did not judge</summary>

Read:
- The diff `acffea5f..69388103`, its four commit messages, and the two records that it edits, in full.
- The decision sentence and the bold lead of each of the 100 records on the first two lists. The Decision Outcome in full of each record that bears on the change: the rewrite of a record, an error stops only the work that depends on it, the blind rating of a form, the person owns the Decision Outcome, the commit message, the unpublished comment, each fact found once, a concern's shared names, the decision sentence, and the test critique.
- On the third list, each line that names the two edited records, `tests/stock.bats` or `crates/fixtures/`, and each other line that names a stock, the kit, fixtures, a broken stock or a fault. The pass did not read each of the other lines, since a line that names only a directory cannot go stale through this change.
- The pull request body and its edits, the spec in #1570, probe 1, the test critique, probe 2, [the person's comment on #1563](https://github.com/kalonji-tools/purba/issues/1563#issuecomment-7766127049), and the files of the rating at `e4ab4aa3`.

Did not measure:
- The pass ran no probe of purba. That the `map_err` in `walk` could never run comes from a reading of the code.
- A probe of `typos` 1.50.2 checked only whether C2 was true. The body no longer makes that claim.

Did not judge:
- The claims inside the test critique and the probe comments. The reviewer judges them.
- The fixes at `cf78b2b0` and `9008f967`, and the body edit at 13:40:46Z. No context that did not write them has read them. A second pass would.
</details>

Assisted-by: Claude:claude-opus-5-5

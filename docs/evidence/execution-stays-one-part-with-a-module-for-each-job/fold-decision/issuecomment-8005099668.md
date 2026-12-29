_Marked: [post pass 2 of #1739](https://github.com/kalonji-tools/purba/pull/1739#issuecomment-8007850964), breaches 11 to 19 of step 5, names the claims of this spec that link no source. Three commands below cannot reproduce their counts as written: the one for the 13 items, and the two with the placeholders `<sha>` and `<record>`. [The counts probe](https://github.com/kalonji-tools/purba/pull/1739#issuecomment-8007595875) runs each count again, except the 725 and 270 lines of the ten refactors, because the spec names no commit._

## Spec

**Execution runs the modules of a run, and the part named dispatch goes. Command builds what each test carries, and execution adds the stocks that block it. One call, `hand`, is the run's entry for another part. Clippy refuses `attach`, `Purba::zygote` and `Zygote::run` outside execution, and execution's own tests keep those steps.** The person decided this on 2026-12-23, in the three rounds of this grilling. Each line below is at `210b709f`.

1. **Dispatch's source moves into execution, and the crate `purba-dispatch` goes.** `hand`, `Handed` and the loop over the modules ([dispatch lib.rs](https://github.com/kalonji-tools/purba/blob/210b709f/crates/dispatch/src/lib.rs)) become a module of execution. A stock that a case left changed or unchecked still blocks each later test that takes it, in its module and in each later one.
2. **The timeout of a test, the workers and the plan of a run belong to execution.** Each one needs what execution keeps private:
   - A timeout wakes the read of the next frame ([zygote.rs L320-L325](https://github.com/kalonji-tools/purba/blob/210b709f/crates/execution/src/zygote.rs#L320-L325)) and kills a pid.
   - Many workers need the interrupt to follow many tests. It holds one pid ([interrupt.rs L397-L399](https://github.com/kalonji-tools/purba/blob/210b709f/crates/execution/src/interrupt.rs#L397-L399)).
   - [Can purba plan a run as Polars plans a lazy query, and reorganize its tests?](https://github.com/kalonji-tools/purba/issues/691) bundles modules or gives a test its own process. That is how execution forks.

   The three needs of dispatch ([needs.toml L13-L15](https://github.com/kalonji-tools/purba/blob/210b709f/.config/needs.toml#L13-L15)) move to execution.
3. **Command builds what each test carries.** For each test, command gives execution the function's name, the marks other than the stocks that block it, and whether a suppression lets the module warn as it loads. Execution adds the stocks. No trait and no wrapper exist. The code of `impl Test for TestId` ([dispatch lib.rs L42-L65](https://github.com/kalonji-tools/purba/blob/210b709f/crates/dispatch/src/lib.rs#L42-L65)) moves into command. [Execution calls a test by its function's name, L56](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/execution-calls-a-test-by-its-functions-name.md?plain=1#L56) asks for this: "The part that uses another part builds that part's input."
4. **`hand` is the run's one entry for another part.** `attach`, `Purba::zygote` and `Zygote::run` stay `pub`. `.cargo/clippy.toml` refuses a call of each one outside execution, as it refuses `Outcome::new` ([clippy.toml L59-L61](https://github.com/kalonji-tools/purba/blob/210b709f/.cargo/clippy.toml#L59-L61)). Each call in execution's source carries an `#[expect]` with its reason, as [lib.rs L60-L78](https://github.com/kalonji-tools/purba/blob/210b709f/crates/execution/src/lib.rs#L60-L78) does. `lint:rust` runs `cargo clippy --all-targets`. So each of the 11 test files of execution that calls a step carries an `#[expect]` too.
5. **The test that compares selection's names of the checks with execution's moves to command's tests** ([dispatch checks.rs](https://github.com/kalonji-tools/purba/blob/210b709f/crates/dispatch/tests/checks.rs)). Execution does not use selection. [check-wiring.sh L144](https://github.com/kalonji-tools/purba/blob/210b709f/scripts/check-wiring.sh#L144) counts a dev-dependency as a use.
6. **The tests of dispatch move into execution's tests.** Four names collide: `interrupt`, `interrupt_load`, `second_zygote` and `thread`. Each moved file gets a new name, because each interrupt file must run in a process of its own.
7. **One new record holds 1 to 6, as [a new question gets a new record, L46](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/a-new-question-gets-a-new-record.md?plain=1#L46) asks.** No title on `main` says which part runs the modules of a run. Its draft title is "Execution runs the modules of a run through one call, from what command builds for each test". It and [purba divides by responsibility and not by language](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/purba-divides-by-responsibility-and-not-by-language.md) link each other. Its evidence is a copy of this spec.
   - **The rewrite.** A search for the word `dispatch` finds 57 lines in a Decision Outcome and 15 in a Confirmation, in 27 records (the list below). Each one is rewritten. Two titles name dispatch. Both change, and each link to them follows.
   - **What stays.** The lines of a Context, of Considered Options and of Evidence that name dispatch stay as they are. A Context fact is a frozen justification, and an option is what was weighed then. The post pass judges each one.
   - [The parts record, L39](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/purba-divides-by-responsibility-and-not-by-language.md?plain=1#L39) loses dispatch's row. Its Downside on parallel execution ([L61](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/purba-divides-by-responsibility-and-not-by-language.md?plain=1#L61)) changes: purba now keeps it inside execution, as cargo-nextest keeps it inside its executor.
   - [An invariant needs no design of its own, L59](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/an-invariant-needs-no-design-of-its-own.md?plain=1#L59) loses its bullet. Clippy already refuses `Outcome::new` outside execution, and [an outcome and an error live in a crate that links no Python, L37](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/an-outcome-and-an-error-live-in-a-crate-that-links-no-python.md?plain=1#L37) states that rule.
   - [A gate refuses each invariant a tool can see, L49](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/a-gate-refuses-each-invariant-a-tool-can-see.md?plain=1#L49) names a miss: "a type of another part that implements dispatch's `Test`". The miss becomes a type other than selection's identity that command gives execution as a test.

   Outside the records:
   - [The landscape](https://github.com/kalonji-tools/purba/blob/210b709f/LANDSCAPE.md?plain=1#L61): dispatch's line (L61) joins execution's. The arrows at L73, L83 and L84 and the sequence of one run change. The risk "an outcome depends on the worker" (L174) lands on execution. Dispatch leaves the order of design (L183-L186).
   - `PARTS` ([panic.rs L102](https://github.com/kalonji-tools/purba/blob/210b709f/crates/errors/src/panic.rs#L102)) loses `dispatch`. A test that uses `dispatch` as the name of a part takes another part.
   - [docs/README.md L68](https://github.com/kalonji-tools/purba/blob/210b709f/docs/README.md?plain=1#L68) loses its heading `dispatch`, and its two records move under execution.

| what changes | `main` | after |
|---|---|---|
| command calls `purba.zygote(…)` or `zygote.run(…)` | it builds | clippy refuses it |
| a panic in the code of the loop over the modules | `internal error: dispatch: …` | `internal error: execution: …` |
| each other line that purba prints | | none changes (predicted) |

| fact that the person weighed | source |
|---|---|
| 28 commits changed `crates/dispatch/src`. 25 of them also changed `crates/execution/src`. One changed no other crate: "fix: end the zygote after a break at a load's thread" | the first two commands below |
| 13 items of execution reach dispatch's source, and the source of no other crate: `Changed`, `End`, `Gave`, `Marks`, `Purba`, `Ran`, `Rewrite`, `Started`, `Stop`, `Thread`, `Zygote`, `attach` and `Module` | [dispatch lib.rs L12-L15](https://github.com/kalonji-tools/purba/blob/210b709f/crates/dispatch/src/lib.rs#L12-L15), and the third command below |
| none of pytest, cargo-nextest and unittest gives parallel execution a part of its own. cargo-nextest keeps it inside its executor | [the parts record, L16 and L61](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/purba-divides-by-responsibility-and-not-by-language.md?plain=1#L16) |
| of execution's 62 test functions, 36 check only facts that `hand` gives. 16 put the kit in `sys.modules` through `attach` first. 3 read `interrupted()` after a run, which `each` can do. 5 need a point that `hand` does not give. 2 use no step | the table below, from a reading, not a run |
| in ten refactors, the step tests of execution (2,844 lines today) changed by 725 lines, and dispatch's tests (1,228 lines today) by 270 | the fourth command below |

<details><summary>The 5 tests of execution that need a point that <code>hand</code> does not give</summary>

| test | what it needs |
|---|---|
| [interrupt_load.rs L31-L48](https://github.com/kalonji-tools/purba/blob/210b709f/crates/execution/tests/interrupt_load.rs#L31-L48) | it reads `interrupted()` between a load and its first run, and checks that the module loaded (L59-L64). `hand` turns `Started::Unreached` and `Gave::Unreached` into one `Handed::Unreached` ([dispatch lib.rs L193](https://github.com/kalonji-tools/purba/blob/210b709f/crates/dispatch/src/lib.rs#L193), [L240](https://github.com/kalonji-tools/purba/blob/210b709f/crates/dispatch/src/lib.rs#L240)) |
| [interrupt_load_waiting.rs L26-L38](https://github.com/kalonji-tools/purba/blob/210b709f/crates/execution/tests/interrupt_load_waiting.rs#L26-L38) | it runs Python inside `attach` before the zygote, and checks that the module loaded (L44-L49) |
| [interrupt_outside.rs L11-L22](https://github.com/kalonji-tools/purba/blob/210b709f/crates/execution/tests/interrupt_outside.rs#L11-L22) | it runs Python inside `attach`, with no zygote |
| [second_zygote.rs L30-L47](https://github.com/kalonji-tools/purba/blob/210b709f/crates/execution/tests/second_zygote.rs#L30-L47) | it runs Python inside `attach` before the zygote |
| [thread.rs L158](https://github.com/kalonji-tools/purba/blob/210b709f/crates/execution/tests/thread.rs#L158) | it loads a module with no test. `hand` skips such a module ([dispatch lib.rs L168](https://github.com/kalonji-tools/purba/blob/210b709f/crates/dispatch/src/lib.rs#L168)) |

The 16 tests that put the kit in `sys.modules` call [`with_the_kit`, run.rs L1235-L1250](https://github.com/kalonji-tools/purba/blob/210b709f/crates/execution/tests/run.rs#L1235-L1250).
</details>

<details><summary>The 27 records that the rewrite reaches</summary>

The search leaves out two records where "dispatch" is GitHub's dispatch of a workflow: [dependabot proposes each newer action, L52](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/dependabot-proposes-each-newer-action.md?plain=1#L52) and [a workflow is granted an identity, not a power, L93](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/a-workflow-is-granted-an-identity-not-a-power.md?plain=1#L93).

- [Reporting writes each line as dispatch hands it the test](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/reporting-writes-each-line-as-dispatch-hands-it-the-test.md?plain=1#L28): Outcome L28, L35, L38, L40, L41, L42, L45, L46, L50, L53; Confirmation L64, L65
- [Execution calls a test by its function's name, and reporting prints the identity it is given](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/execution-calls-a-test-by-its-functions-name.md?plain=1#L36): Outcome L36, L41, L42, L45, L48, L49, L50, L64; Confirmation L73, L74, L75
- [Assertion's rewrite crosses each part whole, and only assertion opens it](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/assertions-rewrite-crosses-each-part-whole-and-only-assertion-opens-it.md?plain=1#L28): Outcome L28, L38, L39, L45, L54; Confirmation L60, L63
- [A worker loads each module once, and command hands each module once](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/a-worker-loads-each-module-once.md?plain=1#L23): Outcome L23, L32, L33, L35; Confirmation L54
- [Command hands reporting each line from before dispatch takes the module](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/command-hands-reporting-each-line-from-before-dispatch-takes-the-module.md?plain=1#L24): Outcome L24, L33, L38; Confirmation L44
- [A concern's shared names may live in a part](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/a-concerns-shared-names-may-live-in-a-part.md?plain=1#L39): Outcome L39, L45; Confirmation L50
- [Each part is a crate](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/each-part-is-a-crate.md?plain=1#L56): Outcome L56, L66, L67
- [A known failure is an outcome, and fails its case once each expectation holds](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds.md?plain=1#L50): Outcome L50; Confirmation L67
- [A panic inside a test gives that test an internal error](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/a-panic-inside-a-test-gives-that-test-an-internal-error.md?plain=1#L53): Outcome L53; Confirmation L76
- [A tester reads a line for each case](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md?plain=1#L61): Outcome L61; Confirmation L120
- [Command lends one parse to selection and assertion](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/command-lends-one-parse-to-selection-and-assertion.md?plain=1#L53): Outcome L53, L54
- [purba crosses the seam in execution, assertion, parsing, fixtures and kit](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/the-skeleton-crosses-the-seam-in-execution-and-assertion.md?plain=1#L41): Outcome L41; Confirmation L94
- [purba divides by responsibility and not by language](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/purba-divides-by-responsibility-and-not-by-language.md?plain=1#L39): Outcome L39, L60
- [purba reads configuration from six levels, and the higher level overwrites the lower](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/purba-reads-configuration-from-six-levels.md?plain=1#L86): Outcome L86, L87
- [A bool equals only a bool in an expectation](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/a-bool-equals-only-a-bool-in-an-expectation.md?plain=1#L32): Outcome L32
- [A concern is what no part can own](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/a-concern-is-what-no-part-can-own.md?plain=1#L59): Outcome L59
- [A design in depth waits for what it assumes](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/a-design-in-depth-waits-for-what-it-assumes.md?plain=1#L68): Outcome L68
- [A failed expectation shows its expected value and its reading](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/a-failed-expectation-shows-its-expected-value-and-its-reading.md?plain=1#L23): Outcome L23
- [A gate refuses each invariant a tool can see, from the first code it reads](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/a-gate-refuses-each-invariant-a-tool-can-see.md?plain=1#L49): Outcome L49
- [An interrupt puts back no more than a normal end does](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/an-interrupt-puts-back-no-more-than-a-normal-end-does.md?plain=1#L45): Outcome L45
- [An invariant needs no design of its own](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/an-invariant-needs-no-design-of-its-own.md?plain=1#L59): Outcome L59
- [A suppression is an outcome and not a switch](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L95): Outcome L95
- [A warning that the test does not expect is a project error of its case](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case.md?plain=1#L34): Outcome L34
- [Each test runs in a process of its own](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L29): Outcome L29
- [Every part of the skeleton is Rust, inside the extension module](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/every-part-of-the-skeleton-is-rust-inside-the-extension-module.md?plain=1#L37): Outcome L37
- [Parsing hands on no tree that ruff recovered](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/parsing-hands-on-no-tree-that-ruff-recovered.md?plain=1#L29): Outcome L29
- [purba runs on Linux and macOS, and a Windows user runs it under WSL](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/purba-runs-on-linux-and-macos.md?plain=1#L59): Confirmation L59
</details>

<details><summary>How each count was made, at <code>210b709f</code></summary>

```bash
# 28 commits changed dispatch's source; 25 also changed execution's
git log --format=%h 210b709f -- crates/dispatch/src | wc -l
for c in $(git log --format=%h 210b709f -- crates/dispatch/src); do
  git show --name-only --format= "$c" | grep -q '^crates/execution/src' && echo "$c"
done | wc -l
# the crates whose source names an item of execution
git grep -n purba_execution 210b709f -- 'crates/*/src' ':!crates/execution'
# the lines that each refactor changed in the step tests (the refactor that shared the tests' setup left out)
git show --numstat --format= <sha> -- crates/execution/tests/{common/mod,run,thread,second_zygote,interrupt,interrupt_after_call,interrupt_load,interrupt_load_waiting,interrupt_replay_arrived,interrupt_term}.rs
# the lines of a record that name dispatch, by section
git show 210b709f:docs/decisions/<record>.md | awk '/^## /{s=$0} /\<dispatch\>/{print s}'
```
</details>

**Rejected:**

- Keep dispatch as a part, with the timeout in execution, in dispatch through a deadline that execution's run takes, or in no part until a decision admits it.
- Fold dispatch into command. Command then runs the loop, and execution's steps still reach another part.
- Move the worker protocol back into dispatch. It undoes [Dispatch asks execution for one loaded zygote, and nothing else](https://github.com/kalonji-tools/purba/issues/1119) and [Execution forks, waits for and refuses each reader of an expectation, and assertion asks it once](https://github.com/kalonji-tools/purba/issues/1675), and it splits the protocol again.
- For what a test carries: a `Test` trait in execution, which command implements on a wrapper of the identity. Execution reading selection's identity, which breaks [execution calls a test by its function's name](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/execution-calls-a-test-by-its-functions-name.md) and draws an arrow from execution to selection.
- For the steps: `pub` with no guard. `pub(crate)`, with each test of execution going through `hand`; 5 tests then need a hook that only tests use, and 16 need another way to put the kit in `sys.modules`.

**The costs that the person accepted:**

- The rewrite reaches 72 lines in 27 records, two titles, the landscape and the index of records.
- Execution grows by the loop over the modules, before [Each long file of assertion, parsing, selection and execution holds one job](https://github.com/kalonji-tools/purba/issues/1687) splits its files.
- The steps stay `pub`. A part can still call one under its own `#[expect]`, and 11 test files of execution carry an `#[expect]`.
- The map grows past its row "what dispatch owns", whose end was "the records say what dispatch owns".
- A panic in the code of the loop names execution, where it named dispatch.

**Not checked:**

- Whether the fold changes a line that purba prints. Nothing was built. The tests that move with the code check it.
- Whether the 16 tests can put the kit in `sys.modules` without `attach`. They keep `attach`, so this spec does not need it.
- The open issues that name dispatch in their body, such as the plan of a run.
- macOS: nothing ran.

## What comes next

One pull request lands 1 to 7. No behaviour of a tester changes, and the moved tests cover the moved code. So the plan comes when the draft opens, and it says that it follows the implementation. The pull request probes the clippy guard red, with a call of `Zygote::run` from command, and then green.

When the person agrees, this issue gets its type, and it blocks [Each long file of assertion, parsing, selection and execution holds one job](https://github.com/kalonji-tools/purba/issues/1687). The Destination of [the map](https://github.com/kalonji-tools/purba/issues/1673) changes when this issue closes. [Name each tied name, and a near name by rustc's edits](https://github.com/kalonji-tools/purba/pull/1736) also edits `LANDSCAPE.md`, so the pull request that merges second rebases.

Assisted-by: Claude:claude-opus-5-5



# Execution runs the modules of a run through one call, from what command builds for each test

## Context and Problem Statement

Dispatch became a part so that the worker protocol had one owner and the timeout of a test had a home.
Execution came to hold both ends of the protocol.
No timeout exists.
Each part needs a reason to stand alone.
The run of each module needs one owner.

| fact | source |
|---|---|
| the record of the parts made dispatch a part for the worker protocol and the timeout of a test | [purba divides by responsibility and not by language, L39 at `210b709f`](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/purba-divides-by-responsibility-and-not-by-language.md?plain=1#L39) |
| both ends of the worker protocol sit in execution | [frame.rs](https://github.com/kalonji-tools/purba/blob/210b709f/crates/execution/src/frame.rs), [zygote.rs](https://github.com/kalonji-tools/purba/blob/210b709f/crates/execution/src/zygote.rs) and [forked.rs](https://github.com/kalonji-tools/purba/blob/210b709f/crates/execution/src/forked.rs) at `210b709f` |
| no timeout exists outside a test | `git grep -n timeout 210b709f -- 'crates/*/src/*'` gives only `recv_timeout`, in the tests of `zygote.rs` from [L688](https://github.com/kalonji-tools/purba/blob/210b709f/crates/execution/src/zygote.rs#L688) |
| 28 commits changed the source of dispatch, 25 of them changed the source of execution too, and one changed no other crate | [issuecomment-8005099668.md L38](../evidence/execution-runs-the-modules-of-a-run/fold-decision/issuecomment-8005099668.md) |
| 13 items of execution reach the source of dispatch, and the source of no other crate | [issuecomment-8005099668.md L39](../evidence/execution-runs-the-modules-of-a-run/fold-decision/issuecomment-8005099668.md) |
| a timeout wakes the read of the next frame and kills a pid, many workers need the interrupt to follow many tests where it follows one, and a plan of a run changes how execution forks | [issuecomment-8005099668.md L8-L13](../evidence/execution-runs-the-modules-of-a-run/fold-decision/issuecomment-8005099668.md) |
| none of pytest, cargo-nextest and unittest gives parallel execution a part of its own, and cargo-nextest keeps it inside its executor | [issuecomment-8005099668.md L40](../evidence/execution-runs-the-modules-of-a-run/fold-decision/issuecomment-8005099668.md) |
| of the 62 test functions of execution, 5 need a point that one call for a run does not give | [issuecomment-8005099668.md L41, L48-L52](../evidence/execution-runs-the-modules-of-a-run/fold-decision/issuecomment-8005099668.md) |

## Considered Options

- **Keep dispatch as a part, with the timeout in execution, in dispatch through a deadline that execution takes, or in no part.** The source of dispatch changed with the source of execution in nearly every commit. Each job planned for dispatch needs what execution keeps private.
- **Fold dispatch into command.** Command then runs the loop. Another part still calls the steps of execution.
- **Move the worker protocol back into dispatch.** It splits the protocol again. It also undoes [Dispatch asks execution for one loaded zygote, and nothing else](https://github.com/kalonji-tools/purba/issues/1119) and [Execution forks, waits for and refuses each reader of an expectation, and assertion asks it once](https://github.com/kalonji-tools/purba/issues/1675).
- **A trait in execution that command implements on a wrapper of the identity.** Command then unwraps the identity at each call that names a test.
- **Execution reads the identity that selection gives.** It breaks [execution calls a test by its function's name](execution-calls-a-test-by-its-functions-name.md). It also draws an arrow from execution to selection.
- **The steps of a zygote, public with no guard.** Nothing then stops a part that calls a step in place of `hand`.
- **Each step private to execution, `attach` too.** A test of execution that runs Python before a zygote then needs a hook that only a test uses.

## Decision Outcome

**Reach:** `crates/**` `/LANDSCAPE.md` `/.cargo/clippy.toml` `/.config/needs.toml`

**Area:** execution

**Execution runs the modules of a run.**
No part named dispatch exists.
Execution runs the tests of each module in turn.
A stock that a case left changed or unchecked blocks each later test that takes it, in its module and in each later one. A `Shared` stock is an exception, as [the cases of a run can share one stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) says.

The timeout of a test and the cases that run at once belong to execution too.
Each one needs the read of a frame, a pid or the way that execution forks.

- **Command builds what each test carries.** It gives execution the name of the test's function, its suppressions, the reason of its known failure and the name of its case. It also says whether a suppression lets the module warn as it loads. Execution adds each stock that blocks the test. [Execution calls a test by its function's name](execution-calls-a-test-by-its-functions-name.md#decision-outcome) holds why the caller builds the input.
- **`hand` is the one call that another part makes for a run.** The tests of execution call it too. `attach` stays public, for a test that runs Python before a run. Clippy refuses a call of `attach` outside execution. Each call inside execution carries an `#[expect]` with its reason.
- **`Purba::zygote` and `Zygote::run` become private to execution, and no build lands that yet.** On `main`, both are public, so that the tests of execution reach each step. The same lint and the same `#[expect]` guard them. [Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) holds why they become private.

[purba divides by responsibility and not by language](purba-divides-by-responsibility-and-not-by-language.md#decision-outcome) names the parts.
[purba can run the cases of a module side by side from the module's zygote, and runs the modules in turn](purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md#decision-outcome) holds what runs at once.
[purba stops a test that runs past a time limit](purba-stops-a-test-that-runs-past-a-time-limit.md#decision-outcome) holds whether a test stops at a time limit.
[purba seeds `random` in each case, and a replay and a reader draw what their case drew](purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew.md#decision-outcome) holds whether purba seeds `random`.
[purba seeds each generator that a test leaves unseeded](purba-seeds-each-generator-that-a-test-leaves-unseeded.md#decision-outcome) holds which other generators purba seeds.
[purba makes no plan of a run](purba-makes-no-plan-of-a-run.md#decision-outcome) holds why execution has no plan of a run.

**Downside:**

- **Execution grows by the loop over the modules.**
- **A part can still call `attach` under its own `#[expect]`.** On `main`, it can call `Purba::zygote` and `Zygote::run` in the same way. The reviewer reads each `#[expect]`.
- **Each test file of execution that calls `attach` carries an `#[expect]`.** On `main`, each test file that calls `Purba::zygote` or `Zygote::run` carries one too.
- **A panic in the code of the loop names execution, where it named dispatch.**

## Confirmation

`mise run lint:rust` runs clippy over each target, and refuses a call of `attach`, `Purba::zygote` or `Zygote::run` outside execution.
Once `Purba::zygote` and `Zygote::run` are private, the compiler refuses that call of them.
[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) makes them private.
`mise run lint:wiring` refuses a crate that the landscape does not name.
The tests of `hand` live in `crates/execution/tests/`, in each file whose name starts with `hand`.

[What does dispatch own, now that execution holds the worker protocol and no timeout exists?](https://github.com/kalonji-tools/purba/issues/1686) decided this record.
[What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decided which steps become private.

## Evidence

- **[fold-decision](../evidence/execution-runs-the-modules-of-a-run/fold-decision/).** The agent's spec on [What does dispatch own, now that execution holds the worker protocol and no timeout exists?](https://github.com/kalonji-tools/purba/issues/1686), as it read on 2026-12-23. It counts the commits of dispatch and execution, and names the items that cross between them. It also reads which tests of execution need a step that one call for a run hides. The person agreed to it.

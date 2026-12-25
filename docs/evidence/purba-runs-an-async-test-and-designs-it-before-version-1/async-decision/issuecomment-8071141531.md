## Spec

**purba runs an async test, and designs it before version 1.** The person decided this on 2026-12-25, from two criteria. Async is part of core Python, so a test library supports it. The cost of a design now, before version 1, weighs against the cost of a new design after it. Each purba line below is at `ec981eba`. No line of `crates/` changes.

1. **One new record holds the decision, as [a new question gets a new record, L43](https://github.com/kalonji-tools/purba/blob/ec981eba/docs/decisions/a-new-question-gets-a-new-record.md?plain=1#L43) asks.** A judgement: no title on `main` says whether purba runs an async test. The new record and [Execution refuses an async fixture until purba runs an async test](https://github.com/kalonji-tools/purba/blob/ec981eba/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md) link each other, each in one line. The draft title is "purba runs an async test, and designs it before version 1".
   - **Decision Outcome.** Reach: `crates/**`. Area: execution, selection, fixtures. purba runs an `async def` test. Async is part of core Python, and purba never loads a plugin, so no other tool can run one inside purba. The design comes before version 1, so the one talk of the shape of execution carries it. No build lands on today's execution, and that talk decides when the build lands.
   - **Considered Options.** Refuse an async test, as `main` does: a tester then runs a loop inside a sync test, though async is part of core Python. Design it after version 1: the form that a tester writes would only grow, but the design would open the shape of execution again, and could break what version 1 holds.
   - **Downside.** More design comes before version 1: the details, their prototype and the risk at [L168](https://github.com/kalonji-tools/purba/blob/ec981eba/LANDSCAPE.md?plain=1#L168) enter the design of execution. An async case takes longer than a sync case, as the rows of time below show.
   - **Confirmation.** No command checks it yet. [On which loop and in which task does purba run an async test and an async fixture?](https://github.com/kalonji-tools/purba/issues/1781) decides how, after the workers and the timeout of a test. [Which part holds each job of execution, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides which part holds it. [Does purba run an async test?](https://github.com/kalonji-tools/purba/issues/1814) decided this record.
   - **Evidence.** A copy of the research answer, of each file of the prototype that a fact row cites, and of this spec.

| fact that the person weighed | source |
|---|---|
| CPython ships `asyncio`, and `unittest` ships a test case for async code | [`async_case.py` L1, L10 at `v3.13.13`](https://github.com/python/cpython/blob/v3.13.13/Lib/unittest/async_case.py#L1-L10) |
| pytest fails an `async def` test that no plugin runs: "async def functions are not natively supported" | [`python.py` L167-L177 at `9.2.0`](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/python.py#L167-L177) |
| purba never loads a plugin | [the record of the public surface, L46](https://github.com/kalonji-tools/purba/blob/ec981eba/docs/decisions/purbas-public-surface-starts-empty-and-has-no-plugin-api.md?plain=1#L46) |
| purba refuses an `async def` test and an async fixture | [`reason.rs` L149](https://github.com/kalonji-tools/purba/blob/ec981eba/crates/selection/src/reason.rs?plain=1#L149), [the record of an async fixture, L31](https://github.com/kalonji-tools/purba/blob/ec981eba/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md?plain=1#L31) |
| a sync test that calls `asyncio.run` passed on `main` | [`today-main.out` at `e1efce76`](https://github.com/kalonji-tools/purba/blob/e1efce76/proto/1781/raw/probes/today-main.out) |
| nothing joins the public surface except through the issue that needs it | [the record of the public surface, L41](https://github.com/kalonji-tools/purba/blob/ec981eba/docs/decisions/purbas-public-surface-starts-empty-and-has-no-plugin-api.md?plain=1#L41) |
| purba has no tag and no GitHub release, and the person closed [chore(release): cut v0.1.0](https://github.com/kalonji-tools/purba/pull/304) unmerged | `git tag` and `gh release list` printed nothing on 2026-12-25 |
| the prototype built each sync input before the loop opened, and broke the order of the test's parameters | [`order-proto.out` at `e1efce76`](https://github.com/kalonji-tools/purba/blob/e1efce76/proto/1781/raw/probes/order-proto.out) |
| a fork inside a running loop broke a reading that awaits | [`read-early.out` at `e1efce76`](https://github.com/kalonji-tools/purba/blob/e1efce76/proto/1781/raw/probes/read-early.out) |
| anyio 4.0.0 moved all tests and fixtures into one task, "BACKWARDS INCOMPATIBLE"; pytest-asyncio 0.23 "breaks some existing test suites" | [the research, rows L77 and L81](https://github.com/kalonji-tools/purba/issues/1780#issuecomment-8052309813) |
| 100 sync tests took 286 ms, 100 async tests 506 ms, and 100 async tests in a module that imports nothing 3,178 ms | [`time.md` at `e1efce76`](https://github.com/kalonji-tools/purba/blob/e1efce76/proto/1781/raw/time/time.md) |

**Disclosed:**

- "Version 1" is the person's word. No record defines it.
- The title says "runs", though `main` refuses an async test, as the record of the workers says "can run" before any build.
- Part of the 506 ms is the prototype's own helper, which each case compiles. It is unmeasured apart.

> [Post pass 1 of #1816](https://github.com/kalonji-tools/purba/pull/1816#issuecomment-8071840312) found five breaches in this spec, in C7, C8 and C9 of [its breaches](https://github.com/kalonji-tools/purba/pull/1816#user-content-pass-1-breaches). The record corrects each one that it repeats, and the pull request asks the person about each under "What you must decide".
>
> - "The person decided this on 2026-12-25": no posted comment holds the decision (C7).
> - Item 1, Considered Options, "would only grow": a judgement that does not say so (C9).
> - The fact table, "`git tag` and `gh release list` printed nothing": no probe shows the command and its output (C9).
> - Disclosed, "No record defines it": no probe shows the search (C8).
> - Disclosed, "the record of the workers says 'can run'": it links no line (C9).

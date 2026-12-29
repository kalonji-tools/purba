# purba runs an async test, and designs it before version 1

## Context and Problem Statement

[Execution refuses an async fixture until purba runs an async test, L33 at `32cee0eb`](https://github.com/kalonji-tools/purba/blob/32cee0eb/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md?plain=1#L33) waited for the design of execution to say how purba runs an async test.

| fact | source |
|---|---|
| CPython ships `asyncio`, and `unittest` ships a test case for async code | [`async_case.py` L1, L10 at `v3.13.13`](https://github.com/python/cpython/blob/v3.13.13/Lib/unittest/async_case.py#L1-L10) |
| pytest fails an `async def` test that no plugin runs: "async def functions are not natively supported" | [`python.py` L167-L177 at `9.2.0`](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/python.py#L167-L177) |
| purba never loads a plugin | [the record of the public surface, L46 at `ec981eba`](https://github.com/kalonji-tools/purba/blob/ec981eba/docs/decisions/purbas-public-surface-starts-empty-and-has-no-plugin-api.md?plain=1#L46) |
| purba refuses an `async def` test and an async fixture | [`reason.rs` L149 at `ec981eba`](https://github.com/kalonji-tools/purba/blob/ec981eba/crates/selection/src/reason.rs?plain=1#L149), [the record of an async fixture, L31 at `ec981eba`](https://github.com/kalonji-tools/purba/blob/ec981eba/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md?plain=1#L31) |
| a sync test that calls `asyncio.run` passed on `main` | [`test_today.py` L10 at `991b5224`](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/async-prototype/test_today.py), [`probes.sh` L35 at `991b5224`](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/async-prototype/probes.sh), [`today-main.out` L1 at `991b5224`](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/async-prototype/today-main.out) |
| nothing joins the public surface except through the issue that needs it | [the record of the public surface, L41 at `ec981eba`](https://github.com/kalonji-tools/purba/blob/ec981eba/docs/decisions/purbas-public-surface-starts-empty-and-has-no-plugin-api.md?plain=1#L41) |
| purba has no tag and no GitHub release, and the person closed [chore(release): cut v0.1.0](https://github.com/kalonji-tools/purba/pull/304) unmerged | [`counts.txt` L1-L2](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/release-probe/counts.txt) |
| the prototype built a test's sync input before its async input, against the order of the test's parameters | [`test_order.py` L18 at `991b5224`](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/async-prototype/test_order.py), [`probes.sh` L34 at `991b5224`](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/async-prototype/probes.sh), [`order-proto.out` L3-L4 at `991b5224`](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/async-prototype/order-proto.out) |
| a fork inside a loop that runs leaves the child no loop, and broke a reading that awaits when the prototype opened its loop early | [issuecomment-8052309813.md L131](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/async-research/issuecomment-8052309813.md), [`probes.sh` L29 at `991b5224`](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/async-prototype/probes.sh), [`test_read.py` L22 at `991b5224`](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/async-prototype/test_read.py), [`read-early.out` L2 at `991b5224`](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/async-prototype/read-early.out) |
| anyio 4.0.0 moved all tests and fixtures into one task, "BACKWARDS INCOMPATIBLE"; pytest-asyncio 0.23 "breaks some existing test suites" | [issuecomment-8052309813.md L77, L81](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/async-research/issuecomment-8052309813.md) |
| on the prototype, 100 sync tests took 286 ms, 100 async tests 506 ms, and 100 async tests in a module that imports nothing 3,178 ms | [`time.sh` L2 at `991b5224`](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/async-prototype/time.sh), [`test_bare1.py` L1 at `991b5224`](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/async-prototype/test_bare1.py), [`time.md` L5, L7-L8 at `991b5224`](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/async-prototype/time.md) |

## Considered Options

- **Refuse an async test, as `main` does.** A tester then runs a loop inside a sync test, though async is part of core Python.
- **Design it after version 1.** A judgement: the form that a tester writes would only grow. But the design would open the shape of execution again, and could break what version 1 holds.

## Decision Outcome

**Reach:** `crates/**`

**Area:** execution, selection, fixtures

**purba runs an `async def` test.**
Async is part of core Python, and purba never loads a plugin, so no other tool can run one inside purba.
The design comes before version 1, so the one talk of the shape of execution carries it.
No build lands on today's execution.

**Downside:**

- **More design comes before version 1.** The details, their prototype and the [risk](https://github.com/kalonji-tools/purba/blob/ec981eba/LANDSCAPE.md?plain=1#L168) that an async fixture leaves its loop or its task enter the design of execution.
- **An async case takes longer than a sync case.** A tester waits longer for a run of async tests, as the prototype's [`time.md` L5, L7-L8 at `991b5224`](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/async-prototype/time.md) shows.

## Confirmation

No command checks it yet.
[purba runs an async case on a loop of its own, in one task from its first input to its last undo](purba-runs-an-async-case-on-a-loop-of-its-own-in-one-task-from-its-first-input-to-its-last-undo.md#decision-outcome) decides how.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) puts it in the module `worker` of execution.
[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) builds it.

[Does purba run an async test?](https://github.com/kalonji-tools/purba/issues/1814) decided this record.

## Evidence

- **[async-research](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/async-research/).** The agent's answer to [How do test runners run an async test and an async fixture: on which loop, in which task, and with which undo?](https://github.com/kalonji-tools/purba/issues/1780), as it read on 2026-12-25. It reads how other runners run an async test and what that cost them, and probes a loop across a fork.
- **[async-prototype](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/async-prototype/).** Files of the branch `proto/1781-async-test` at `991b5224`. `probes.sh` and `time.sh` ran each probe on CPython 3.13.13. Each probe ran on the release wheel of `main` at `c1792f58` or of the prototype at `396b7605`, as `machine.txt` and `wheels.txt` name them.
- **[release-probe](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/release-probe/).** The count of tags that `git ls-remote --tags origin` printed, then the count of releases that `gh release list --json tagName --jq length` printed, on 2026-12-25.
- **[async-decision](../evidence/purba-runs-an-async-test-and-designs-it-before-version-1/async-decision/).** The agent's spec on [Does purba run an async test?](https://github.com/kalonji-tools/purba/issues/1814), as it read on 2026-12-25. It reads `main` at `ec981eba`. Unmeasured: the person made its decisions on that day, in a session that no posted comment holds. A mark at its end names the breaches that post pass 1 found in it.

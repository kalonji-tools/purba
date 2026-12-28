# purba makes no plan of a run

## Context and Problem Statement

[Execution runs the modules of a run](execution-runs-the-modules-of-a-run.md#decision-outcome) gave execution the plan of a run.
No title on `main` answers whether purba makes one.
Polars plans a query before it runs it, and rewrites the plan into a cheaper one.

| fact | source |
|---|---|
| Polars runs its optimizations on a plan, and `explain` shows that plan | [lazy API](https://docs.polars.io/user-guide/concepts/lazy-api/), [optimizations](https://docs.polars.io/user-guide/lazy/optimizations/) |
| execution holds the plan of a run | [the record of a run, L42 at `8126b019`](https://github.com/kalonji-tools/purba/blob/8126b019/docs/decisions/execution-runs-the-modules-of-a-run.md?plain=1#L42) |
| a plan of a run could make four rewrites, and records or an open issue already held three | [issue-1903.md L7, L10-L15](../evidence/purba-makes-no-plan-of-a-run/plan-rewrites/issue-1903.md) |

## Considered Options

- **A plan that purba rewrites into a cheaper run, as Polars does.** Each of its four rewrites has a record or an open issue of its own, and none of the records needs a plan.
- **A form that shows the plan, as `explain` does.** With no plan, it has nothing to show.

## Decision Outcome

**Reach:** `crates/**` `/.config/needs.toml`

**Area:** execution

**purba makes no plan of a run.**
It won because each rewrite that a plan could make has a record or an open issue, and no record needs a plan.

| the rewrite | what holds it |
|---|---|
| run many tests in one process | [each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) |
| run the tests in another order | [purba starts the next test when a case ends, and prints the lines in the order of the tests](purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md#decision-outcome) |
| build an input once for many tests | [Does purba let the cases of a run share one stock, such as a server?](https://github.com/kalonji-tools/purba/issues/1841) |
| load a library once for many modules | [a holder loads the libraries at the top of a module](a-holder-loads-the-libraries-at-the-top-of-a-module.md#decision-outcome) |

**Downside:**

- **A later rewrite finds no plan to change.** Each one needs its own way into execution.

## Confirmation

No command checks it. A reviewer reads a change of execution for a plan.

[Can purba plan a run as Polars plans a lazy query, and reorganize its tests?](https://github.com/kalonji-tools/purba/issues/691) decided this record.

## Evidence

- **[plan-rewrites](../evidence/purba-makes-no-plan-of-a-run/plan-rewrites/).** The body that the agent wrote for [Does sharing the load of a library between modules keep each outcome, and how much time does it save?](https://github.com/kalonji-tools/purba/issues/1903), as it read on 2026-12-28. It names the four rewrites, and what holds each one.
- **[plan-decision](../evidence/purba-makes-no-plan-of-a-run/plan-decision/).** The agent's spec on [Can purba plan a run as Polars plans a lazy query, and reorganize its tests?](https://github.com/kalonji-tools/purba/issues/691), as it read on 2026-12-28, before post pass 1 marked it. It reads `main` at `1652588e`. The person agreed to its two drafts.

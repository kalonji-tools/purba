# purba divides by responsibility and not by language

## Context and Problem Statement

The landscape names purba's parts.
Each part is designed in depth on its own.
The division decides which part waits on another.
oxitest divided by language, into Rust modules and one Python package with a bridge between them.

| fact | source |
|---|---|
| oxitest's `bridge.rs` drew 17.8 `fix` commits per 1,000 production lines | [issuecomment-6100239730.md L323, L331](../evidence/purba-divides-by-responsibility-and-not-by-language/oxitest-parts-research/issuecomment-6100239730.md) |
| two oxitest files held 89% of its 202 calls from Rust back into Python | [issuecomment-6100239730.md L533](../evidence/purba-divides-by-responsibility-and-not-by-language/oxitest-parts-research/issuecomment-6100239730.md) |
| no oxitest code that builds a fixture ever lived in Rust | [issuecomment-6100239730.md L730](../evidence/purba-divides-by-responsibility-and-not-by-language/oxitest-parts-research/issuecomment-6100239730.md) |
| oxitest spread its worker protocol over six modules, where `worker_session` drew 30 and `parallel` 26.8 `fix` commits per 1,000 production lines | [issuecomment-6100239730.md L563, L745, L747](../evidence/purba-divides-by-responsibility-and-not-by-language/oxitest-parts-research/issuecomment-6100239730.md) |
| pytest, cargo-nextest and unittest share eight parts, and none of them gives parallel execution a part of its own | [issuecomment-6100161159.md L268, L289, L314, L318, L320](../evidence/purba-divides-by-responsibility-and-not-by-language/runner-parts-research/issuecomment-6100161159.md) |
| cargo-nextest spreads process-per-test over five places | [issuecomment-6100161159.md L160](../evidence/purba-divides-by-responsibility-and-not-by-language/runner-parts-research/issuecomment-6100161159.md) |
| the query language and static prescan are one design | [issuecomment-5593350290.md L36](../evidence/purba-divides-by-responsibility-and-not-by-language/feature-set-resolution/issuecomment-5593350290.md) |
| one module owns parsing, and every other module takes its AST | [purba parses Python with ruff's parser](https://github.com/kalonji-tools/purba/blob/381217a5/docs/decisions/purba-parses-python-with-ruff.md?plain=1#L72) |

## Considered Options

- **Divide by language, into a Rust core and a Python package with a bridge between them.** The bridge becomes a dependency of every part. oxitest's bridge drew the cost that the Context shows.
- **Divide into the parts that the three comparable runners share.** None of them gives parallel execution a part of its own. Each makes the result model a part, where purba makes it an interface.

## Decision Outcome

**Reach:** `/LANDSCAPE.md` `/CONTEXT.md` `crates/**`

**Area:** design

**purba divides into parts by responsibility, and not by language.**
A part owns what it decides, and has one interface.
Each [part](../../CONTEXT.md#part) may hold Rust, Python or both.
[The landscape](../../LANDSCAPE.md#the-parts-and-their-dependencies) names each part and draws which part depends on which.

| part | why it is a part of its own |
|---|---|
| selection | discovery and the query are one design, and it owns what a selected test is |
| parsing | selection and assertion both depend on its AST |
| assertion | it rewrites the source a test runs, and no other part does |
| execution | the worker protocol needs one owner, and the timeout of a test belongs inside execution. Execution owns the outcome that reporting reads, so the text and the data come from one outcome |

[Execution runs the modules of a run through one call, from what command builds for each test](execution-runs-the-modules-of-a-run.md#decision-outcome) holds why the cases that run at once and the plan of a run belong to execution too.

**What is not a part:**

- **The Rust/Python seam, strictness, configuration and interrupt handling.** Each one is a [concern](../../CONTEXT.md#concern).
- **Async.** It is a property of execution. The async invariants tie it to fixtures. [An invariant needs no design of its own](an-invariant-needs-no-design-of-its-own.md#decision-outcome) names them.

**What stays off the diagram:**

- **The `inspect` TUI and doctest.** [Decide the distilled feature set](https://github.com/kalonji-tools/purba/issues/10) refused them, in [issuecomment-5593350290.md L50, L52, L54-L55](../evidence/purba-divides-by-responsibility-and-not-by-language/feature-set-resolution/issuecomment-5593350290.md).
- **A plugin API.** [purba's public surface starts empty and has no plugin API](purbas-public-surface-starts-empty-and-has-no-plugin-api.md#decision-outcome) refuses it.
- **The cache, affected tests, retry, the debugger and coverage.** No decision admits them yet.
- **Built-in fixtures and JUnit output.** Built-in fixtures belong inside fixtures, and JUnit output belongs inside reporting.

**Downside:**

- **The cost of the seam spreads over several parts.** Each part whose job needs a live Python object crosses the seam, and no single part holds that cost.
- **A test that hangs has no timeout yet.** A hung test threatens an honest outcome.

## Confirmation

No check judges whether the parts divide by responsibility, because [a standard a gate cannot decide does not become a gate](a-standard-a-gate-cannot-decide-does-not-become-a-gate.md).
The reviewable-core scenario in [the landscape](../../LANDSCAPE.md#the-driver-scenarios) checks the division once code exists.

[The landscape](../../LANDSCAPE.md#the-cross-cutting-concerns) names the parts each concern crosses.
[A concern is what no part can own](a-concern-is-what-no-part-can-own.md#decision-outcome) holds why each one is a concern.
[The landscape](../../LANDSCAPE.md#the-order-of-design) ranks each of these parts whose line does not link its design.
[A design in depth waits for what it assumes](a-design-in-depth-waits-for-what-it-assumes.md#decision-outcome) holds why.

## Evidence

- **[oxitest-parts-research](../evidence/purba-divides-by-responsibility-and-not-by-language/oxitest-parts-research/).** The findings of the agent's research on [How did oxitest divide into parts, and what did each part cost?](https://github.com/kalonji-tools/purba/issues/464), as they read on 2026-10-10. They count the lines and the `fix` commits of each part of oxitest, and the calls from Rust into Python. They also trace which boundaries moved, and in which pull requests.
- **[runner-parts-research](../evidence/purba-divides-by-responsibility-and-not-by-language/runner-parts-research/).** The findings of the agent's research on [Which parts and cross-cutting concerns do comparable test runners have?](https://github.com/kalonji-tools/purba/issues/465), as they read on 2026-10-10. They compare the parts of pytest, cargo-nextest and unittest.
- **[feature-set-resolution](../evidence/purba-divides-by-responsibility-and-not-by-language/feature-set-resolution/).** The resolution of [Decide the distilled feature set](https://github.com/kalonji-tools/purba/issues/10), as it read on 2026-09-08. It keeps the query language as a feature of its own, and refuses the `inspect` TUI and doctest. It sits under the login of the person, on a day when agents shared that login.

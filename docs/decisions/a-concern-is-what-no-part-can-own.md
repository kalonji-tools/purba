# A concern is what no part can own

## Context and Problem Statement

The landscape names purba's cross-cutting concerns.
The order of design must rank each concern beside the parts.
If a concern is anything that two parts touch, almost anything is a concern.
The landscape needs a test that keeps out what a part can own.

| fact | source |
|---|---|
| the parts record names the Rust/Python seam, strictness, configuration and interrupt handling as concerns | [purba divides by responsibility and not by language](purba-divides-by-responsibility-and-not-by-language.md#decision-outcome) |
| the parts record puts the timeout of a test inside dispatch, and async inside execution | [purba divides by responsibility and not by language, L39 and L48 at `210b709f`](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/purba-divides-by-responsibility-and-not-by-language.md?plain=1#L39) |
| arc42 says "Pick only the most-needed topics for your system" | [issuecomment-6099871177.md L69](../evidence/a-concern-is-what-no-part-can-own/design-methods-research/issuecomment-6099871177.md) |
| rust-analyzer lists nine cross-cutting concerns, among them Cancellation, Error Handling and Configurability | [issuecomment-6099871177.md L160](../evidence/a-concern-is-what-no-part-can-own/design-methods-research/issuecomment-6099871177.md) |
| pytest, cargo-nextest and unittest each handle an interrupt, each in a different way: as an exception, as an event or as a flag | [issuecomment-6100161159.md L212, L217](../evidence/a-concern-is-what-no-part-can-own/runner-parts-research/issuecomment-6100161159.md) |
| pytest has an exit code for an internal error, and cargo-nextest models "the full space of errors" in its events | [issuecomment-6100161159.md L212, L220](../evidence/a-concern-is-what-no-part-can-own/runner-parts-research/issuecomment-6100161159.md) |
| of the oxitest parts outside the distilled feature set, the `inspect` TUI and configuration were the largest by lines, and configuration held 2,395 Rust production lines | [issuecomment-6100239730.md L650, L654, L656](../evidence/a-concern-is-what-no-part-can-own/oxitest-parts-research/issuecomment-6100239730.md) |
| oxitest's shared errors held 1,026 Python production lines, and drew 12.7 `fix` commits per 1,000 | [issuecomment-6100239730.md L370, L377](../evidence/a-concern-is-what-no-part-can-own/oxitest-parts-research/issuecomment-6100239730.md) |
| `unknown` is shown and counted, and never confused with clean | [issuecomment-5600829294.md L43](../evidence/a-concern-is-what-no-part-can-own/always-strict-resolution/issuecomment-5600829294.md) |
| a value that names a fact about the project is not a switch | [issuecomment-5600829294.md L45, L49, L53-L54](../evidence/a-concern-is-what-no-part-can-own/always-strict-resolution/issuecomment-5600829294.md) |

## Considered Options

- **A concern is anything that two or more parts touch.** Output capture, the timeout of a test, a selected test's identity and async would each join the list, though each has an owner.

## Decision Outcome

**Reach:** `/LANDSCAPE.md` `/CONTEXT.md` `scripts/check-wiring.sh`

**Area:** design

**A [concern](../../CONTEXT.md#concern) is what no part can own.**
Two or more parts follow a concern, and a concern is designed in depth on its own.
The definition keeps out what a part owns, and what has no design of its own.
[The landscape](../../LANDSCAPE.md#the-cross-cutting-concerns) names each concern and the parts it crosses.

| concern | why no part can own it |
|---|---|
| the Rust/Python seam | parsing, execution, fixtures, kit and assertion each hold a live Python object |
| strictness | each part that makes or shows an outcome must refuse to show as passed what was not checked |
| configuration | the part that reads a value owns what it means, and every reader follows one rule: a value states a fact about the project, tightens a check, or changes behaviour that no check reads, and never loosens a check, except the count of cases at once, as [purba is always strict](purba-is-always-strict.md#decision-outcome) says |
| interrupt handling | each part that holds a test while it runs must stop the test, and each part that holds what was built for it must tear that down |
| errors | every part can fail, and each failure is a test's outcome, an invocation error, a project error or an internal error |

[purba is always strict](purba-is-always-strict.md#decision-outcome) holds why no switch turns strictness off.
[A suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) holds why a value that tightens a check is not a switch.
[A concern's shared names may live in a part](a-concerns-shared-names-may-live-in-a-part.md#decision-outcome) holds which part keeps the names that a concern's parts share.
[An outcome and an error live in a crate that links no Python](an-outcome-and-an-error-live-in-a-crate-that-links-no-python.md#decision-outcome) holds the crate of errors, which uses no part.
[purba reads configuration from six levels, and the higher level overwrites the lower](purba-reads-configuration-from-six-levels.md#decision-outcome) holds where each value of configuration comes from, and which value wins.

**A part crosses the seam when its job needs a live Python object.**
Command takes the arguments and returns an exit code, both data, so it does not cross the seam.
Reporting passes data, so it does not cross the seam.

**What is not a concern:**

- **Output capture, warnings and stray exceptions.** They belong inside execution, which wraps the test and its fixtures and owns the outcome.
- **The timeout of a test.** It belongs inside execution, as [purba divides by responsibility and not by language](purba-divides-by-responsibility-and-not-by-language.md#decision-outcome) says.
- **A log of purba's own work.** No decision admits one yet.
- **Lazy work.** It has no design of its own, so it is not a concern.
  It is an invariant.
  [The landscape](../../LANDSCAPE.md#the-invariants) states it.
  [An invariant needs no design of its own](an-invariant-needs-no-design-of-its-own.md#decision-outcome) holds why.
  [purba ranks an honest outcome first](purba-ranks-an-honest-outcome-first.md#decision-outcome) makes it a mechanism of fast feedback.

**Downside:**

- **The errors concern crosses every part.** The interface of each part waits on the kinds of failure that errors keeps apart.
- **The seam rule rests on the invariant that an outcome is data.** [The landscape](../../LANDSCAPE.md#the-invariants) states that invariant. A breach of it puts each part that passes an outcome across the seam.
- **The line between a fact about the project and a switch is thin.** [What does always-strict mean, and which checks can exist under it?](https://github.com/kalonji-tools/purba/issues/32) names it a risk, in [issuecomment-5600829294.md L56](../evidence/a-concern-is-what-no-part-can-own/always-strict-resolution/issuecomment-5600829294.md).

## Confirmation

`mise run lint:wiring` reads the seam's line, as [each part is a crate](each-part-is-a-crate.md#decision-outcome) decides.
It refuses a part that names PyO3 outside its dev-dependencies, when the line does not name the part.

It also reads the crate that a concern's line names.
It refuses that crate when it names PyO3 outside its dev-dependencies.
It refuses a part that uses that crate when the line does not name the part.
It refuses a part that the crate uses.
No check reads the rest of a concern's line, because [a standard a gate cannot decide does not become a gate](a-standard-a-gate-cannot-decide-does-not-become-a-gate.md).

[The landscape](../../LANDSCAPE.md#the-order-of-design) ranks each of these concerns whose line does not link its design.
[A design in depth waits for what it assumes](a-design-in-depth-waits-for-what-it-assumes.md#decision-outcome) holds why.

## Evidence

- **[design-methods-research](../evidence/a-concern-is-what-no-part-can-own/design-methods-research/).** The findings of the agent's research on [What do established design methods say about drawing a landscape before a deep design?](https://github.com/kalonji-tools/purba/issues/462), as they read on 2026-10-10. The agent checked each quote against a downloaded copy of its source.
- **[runner-parts-research](../evidence/a-concern-is-what-no-part-can-own/runner-parts-research/).** The findings of the agent's research on [Which parts and cross-cutting concerns do comparable test runners have?](https://github.com/kalonji-tools/purba/issues/465), as they read on 2026-10-10. They compare the parts of pytest, cargo-nextest and unittest.
- **[oxitest-parts-research](../evidence/a-concern-is-what-no-part-can-own/oxitest-parts-research/).** The findings of the agent's research on [How did oxitest divide into parts, and what did each part cost?](https://github.com/kalonji-tools/purba/issues/464), as they read on 2026-10-10. They count the lines and the `fix` commits of each part of oxitest.
- **[always-strict-resolution](../evidence/a-concern-is-what-no-part-can-own/always-strict-resolution/).** The resolution of [What does always-strict mean, and which checks can exist under it?](https://github.com/kalonji-tools/purba/issues/32), as it read on 2026-09-09. It sits under the login of the person, on a day when agents shared that login.

# purba's public surface starts empty and has no plugin API

## Context and Problem Statement

A tester writes each test file against purba, so each name that purba exposes becomes a promise.
[Decide the distilled feature set](https://github.com/kalonji-tools/purba/issues/10) settled the surface and refused a plugin API, in [issuecomment-5593350290.md L44, L48](../evidence/purbas-public-surface-starts-empty-and-has-no-plugin-api/feature-set-resolution/issuecomment-5593350290.md).
No record holds its reasons.
That issue found that xdist and pytest-asyncio are plugins only because pytest's core refuses to grow.
A runner that refuses plugins must say how an integration reaches a test.

| fact | source |
|---|---|
| 2,149 `pytest-*` packages exist | [issuecomment-5593350290.md L42](../evidence/purbas-public-surface-starts-empty-and-has-no-plugin-api/feature-set-resolution/issuecomment-5593350290.md) |
| xdist is in 15.2% of pytest installs, and pytest-asyncio in 27.6% | [issuecomment-5593350290.md L24, L42](../evidence/purbas-public-surface-starts-empty-and-has-no-plugin-api/feature-set-resolution/issuecomment-5593350290.md) |
| a pytest maintainer: "About any kind of external extension to pytest, in any language, is at principle a no-go for the pytest core" | [issuecomment-5593350290.md L42](../evidence/purbas-public-surface-starts-empty-and-has-no-plugin-api/feature-set-resolution/issuecomment-5593350290.md) |
| no named third-party project was found that would prove a plugin API | [issuecomment-5593350290.md L44](../evidence/purbas-public-surface-starts-empty-and-has-no-plugin-api/feature-set-resolution/issuecomment-5593350290.md) |
| an up-front scope written as paths and nodeids was refused | [issuecomment-5561583582.md L33](../evidence/purbas-public-surface-starts-empty-and-has-no-plugin-api/milestone-and-feature/issuecomment-5561583582.md) |
| the extension module added no name, and `pyproject.toml` declared no command | [`src/lib.rs`](https://github.com/kalonji-tools/purba/blob/c215783c48e04543ba502ec2ea8d80f2a8188441/src/lib.rs#L15-L19), [`pyproject.toml`](https://github.com/kalonji-tools/purba/blob/c215783c48e04543ba502ec2ea8d80f2a8188441/pyproject.toml) |
| on 2026-12-02 the repository held no GitHub milestone and no pinned candidate, and the change that added `# purba: tag[…]` merged with none | [issuecomment-7344640376.md L3, L6-L12](../evidence/purbas-public-surface-starts-empty-and-has-no-plugin-api/milestone-tag-probe/issuecomment-7344640376.md), [a pinned candidate decides when a milestone is done, L68](https://github.com/kalonji-tools/purba/blob/e067dda4/docs/decisions/a-pinned-candidate-decides-when-a-milestone-is-done.md?plain=1#L68) |

## Considered Options

- **A plugin API, as pytest's hooks.** A hook runs for tests that never named it, so it breaks the [explicit quality](../../LANDSCAPE.md#the-quality-priorities).
  It also breaks the invariant that [the diagram is the only wiring](../../LANDSCAPE.md#the-invariants).
  purba carries what xdist and pytest-asyncio do.
  [purba divides by responsibility and not by language, L39, L48 and L61 at `210b709f`](https://github.com/kalonji-tools/purba/blob/210b709f/docs/decisions/purba-divides-by-responsibility-and-not-by-language.md?plain=1#L39) put parallel runs in dispatch, and made async a property of execution.
- **A first surface decided up front, as oxitest's `__all__`.** It writes down names that no candidate asked for.
  [Decide the distilled feature set](https://github.com/kalonji-tools/purba/issues/10) refused it, because it re-imports the up-front scope that [Distinguish a milestone from a feature](https://github.com/kalonji-tools/purba/issues/16) refused, in [issuecomment-5593350290.md L48](../evidence/purbas-public-surface-starts-empty-and-has-no-plugin-api/feature-set-resolution/issuecomment-5593350290.md) and [issuecomment-5561583582.md L33](../evidence/purbas-public-surface-starts-empty-and-has-no-plugin-api/milestone-and-feature/issuecomment-5561583582.md).
- **A name that a test uses waits for a milestone.** The first piece of the kit then waits for a pinned candidate and its approved desired-state suite.
  It also waits for the harness that runs that candidate.
  The change that added `# purba: tag[…]` already merged with no milestone.
- **A name that a desired-state suite needs joins before its milestone, and each other name waits.** Such a suite marks an excluded test with `skip_if` or a [known failure](../../CONTEXT.md#known-failure), as [a pinned candidate decides when a milestone is done](a-pinned-candidate-decides-when-a-milestone-is-done.md#decision-outcome) says.
  Two rules then decide when a name joins.

## Decision Outcome

**Reach:** `/LANDSCAPE.md` `/CONTEXT.md` `/pyproject.toml` `crates/**`

**Area:** design

**purba's [public surface](../../CONTEXT.md#public-surface) starts empty, and nothing joins it except through the issue that needs it.**

- **A name that a test uses joins through the issue that needs it, and so does a `# purba:` comment.** The issue answers each row of the checklist in [the Rust/Python seam is a kit of pieces that a test imports and that fit together](the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md#decision-outcome).
  A flag or an exit code joins with a change that purba needs to work as a command.
  [A pinned candidate decides when a milestone is done](a-pinned-candidate-decides-when-a-milestone-is-done.md#decision-outcome) holds the rule for a flag and an exit code.
- **purba never loads a plugin.** A third-party integration, such as Django or Hypothesis, reaches a test only as a library that the test imports by name.
  Its author is the [library author](../../CONTEXT.md#library-author).

**Downside:**

- **Each pytest plugin that a candidate uses becomes a library or a fixture that the test names.**
- **A library author has only the [pieces](../../CONTEXT.md#piece) of the kit to build against.**
- **No candidate proves that a test needs a name before the name joins.** The issue that needs the name, and the review of its pull request, judge the need.
- **An integration that changes the whole run must become a fixture that each test names.** A Django database for each session is one example.

## Confirmation

No command checks it.
No gate can decide whether an issue needs a name, so [a standard a gate cannot decide does not become a gate](a-standard-a-gate-cannot-decide-does-not-become-a-gate.md) applies.
The review of each pull request that adds a name checks that its issue needs the name.
[purba runs inside the tester's interpreter](purba-runs-inside-the-testers-interpreter.md#decision-outcome) keeps a plugin off the context diagram.
[purba divides by responsibility and not by language](purba-divides-by-responsibility-and-not-by-language.md#decision-outcome) keeps a plugin API off the parts diagram.

## Evidence

- **[feature-set-resolution](../evidence/purbas-public-surface-starts-empty-and-has-no-plugin-api/feature-set-resolution/).** The resolution of [Decide the distilled feature set](https://github.com/kalonji-tools/purba/issues/10), as it read on 2026-09-08. It names the eight items of the skeleton. It refuses a plugin API: the two main plugins of pytest are plugins only because its core keeps them out. It sits under the login of the person, on a day when agents shared that login.
- **[milestone-and-feature](../evidence/purbas-public-surface-starts-empty-and-has-no-plugin-api/milestone-and-feature/).** The resolution of [Distinguish a milestone from a feature](https://github.com/kalonji-tools/purba/issues/16), as it read on 2026-09-06. It refuses a scope written up front as paths and node ids, and puts a pinned candidate and its desired suite in its place. It sits under the login of the person, on a day when agents shared that login.
- **[milestone-tag-probe](../evidence/purbas-public-surface-starts-empty-and-has-no-plugin-api/milestone-tag-probe/).** The agent's probe on [Does a name that a test imports wait for a milestone before it joins purba's public surface?](https://github.com/kalonji-tools/purba/issues/1387), as it read on 2026-12-02. It counts the milestones of the repository, and reads the milestone of the pull request that added the tag.

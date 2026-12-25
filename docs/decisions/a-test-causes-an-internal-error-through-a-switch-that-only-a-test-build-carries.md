# A test causes an internal error through a switch that only a test build carries

## Context and Problem Statement

[Wayfinder: purba's errors, telling each kind of failure apart from the first part that sees it](https://github.com/kalonji-tools/purba/issues/652) ends with a test of the wheel.
That test runs purba on a project, and causes an [internal error](../../CONTEXT.md#internal-error) inside one of its tests on purpose.
No file of a tester causes one on demand, and the [public surface](../../CONTEXT.md#public-surface) has no switch for it.

| fact | source |
|---|---|
| a panic in the assert hook ends the run with exit 3, and prints no line for any test | [issuecomment-6415193768.md L5, L9, L11](../evidence/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries/internal-error-prototype/issuecomment-6415193768.md) |
| a module named `builtins.py` gives a project error | [issuecomment-6415193768.md L7, L22](../evidence/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries/internal-error-prototype/issuecomment-6415193768.md) |
| a module that declares `coding: latin-1` and holds UTF-8 bytes gives `failed`, where CPython passes | [issuecomment-6415193768.md L9, L16](../evidence/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries/internal-error-prototype/issuecomment-6415193768.md) |
| a cargo test that hands dispatch a broken rewrite reads the line and the exit code | [proto_657.rs at cb318024](../evidence/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries/broken-rewrite-cargo-test/proto_657.rs) |

## Considered Options

- **A file of a tester that breaks purba.** `builtins.py` gives a project error. The fix of that defect turns the test red.
- **A test of a part that hands the next part a broken value.** It never starts the console script, so it misses the exit code of a panic.
- **A switch in the wheel that a tester installs.** The switch then adds to the public surface.

## Decision Outcome

**Reach:** `crates/**` `/.config/tasks.toml` `tests/**` `.github/workflows/ci.yml` `.github/workflows/daily.yml` `.github/workflows/publish.yml` `/pyproject.toml`

**Area:** errors, tooling

**A test causes an internal error through a switch that only a test build carries.**
The switch causes the internal error through the console script that the wheel installs.

- **The cargo feature `fault` makes a part panic, or raise an error purba never expects, at the point that `PURBA_FAULT` names.** The wheel that a tester installs leaves the feature out, so the public surface does not change.
- **The test that causes an internal error runs on a second wheel, which `mise run test:wheel` builds with `fault` and installs.** Every other test of the wheel runs on the wheel without `fault`, as [bats tests the installed wheel from outside purba](bats-tests-the-installed-wheel-from-outside-purba.md#decision-outcome) decides.

**Downside:**

- **`mise run test:wheel` builds two wheels.** Each local `mise run check` waits for both.
- **The wheel under the test of an internal error differs from the wheel a tester installs.** The code that `fault` adds runs only in the test build.
- **The switch cannot cause a wrong answer inside purba.** No part sees a wrong answer during a run, so the tests of each part guard against a wrong answer.

## Confirmation

`mise run test:wheel`, and the `wheel` job of `ci.yml` on each Linux cell, run `tests/fault.bats`.
The `wheel` job of `daily.yml` runs it on each macOS cell.
`tests/fault.bats` checks that the `fault` wheel panics under `PURBA_FAULT=assert`, `PURBA_FAULT=command`, `PURBA_FAULT=parse`, `PURBA_FAULT=rewrite` and `PURBA_FAULT=selection`.
It checks that a test passes on the `fault` wheel without the variable.
It checks that the wheel without `fault` panics under none of them.

[A test of the wheel makes each fork fail through a library it preloads](a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads.md#decision-outcome) causes an error that purba expects, a refused fork.

## Evidence

- **[broken-rewrite-cargo-test](../evidence/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries/broken-rewrite-cargo-test/).** A cargo test that hands dispatch four rewrites, three of them broken, and prints each line and exit code. A prototype added it, beside a cargo feature that causes a defect inside purba during a test.
- **[internal-error-prototype](../evidence/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries/internal-error-prototype/).** The agent's answers of round 1 on [How does a test cause a defect inside purba during a run?](https://github.com/kalonji-tools/purba/issues/657), as they read on 2026-10-26. A prototype ran on wheels built from `9e35ee0`. It gives the line and the exit code of seven faults in a plain test, and of five in one that catches `BaseException`. Two answers say when a line prints, and that a new issue designs the hand-off to reporting.

# A test names a module beside it only by its import line

## Context and Problem Statement

[purba puts a test module's base folder first on sys.path](purba-puts-a-test-modules-base-folder-first-on-sys-path.md#decision-outcome) lets a test import a module beside it.
A tester could also name that module in a second place.

| fact | source |
|---|---|
| nothing affects a test unless the test or its case names it | [`LANDSCAPE.md` L19 at `e7075189`](https://github.com/kalonji-tools/purba/blob/e7075189/LANDSCAPE.md?plain=1#L19) |

## Considered Options

- **A second list of the modules beside a test, in `pyproject.toml`.** It names one module in two places. It also breaks the rule of the name and the folder, in [purba puts a test module's base folder first on sys.path](purba-puts-a-test-modules-base-folder-first-on-sys-path.md#decision-outcome).

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** assertion, execution

**A test names a module beside it only by its `import` line.**
The `import` line names each module once.
No build lands on today's execution.

**Downside:**

- **No list names the modules beside a test in one place.** A reader finds them only in the `import` lines of each test. That a reader needs such a list is a judgement.

## Confirmation

No command checks it yet.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) gives the folders on `sys.path` to assertion.
[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) builds what this record decides.

[How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637) decided this record.

## Evidence

- **[import-answers](../evidence/a-test-names-a-module-beside-it-only-by-its-import-line/import-answers/).** The agent's table of the answers on [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637), as it read on 2026-12-27.
- **[import-decision](../evidence/a-test-names-a-module-beside-it-only-by-its-import-line/import-decision/).** The agent's spec on [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637), as it read on 2026-12-27. It reads `main` at `e7075189`.

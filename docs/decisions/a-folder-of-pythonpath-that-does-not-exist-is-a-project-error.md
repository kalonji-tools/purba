# A folder of pythonpath that does not exist is a project error

## Context and Problem Statement

[purba puts the folders of pythonpath after the base folder](purba-puts-the-folders-of-pythonpath-after-the-base-folder.md#decision-outcome) lets a tester list folders of the root under `pythonpath`.
A tester can list a folder that does not exist.

| fact | source |
|---|---|
| under the prototype's `package`, an import root that does not exist blocks each module with a project error | [`README.md` L55, L62, L82, L89 at `cc2adeea`](../evidence/a-folder-of-pythonpath-that-does-not-exist-is-a-project-error/import-prototype/README.md) |
| `main` gives an unknown key under `[tool.purba]` a project error of `pyproject.toml`, names the nearest key where one is near, and exits 4 | [`probe.out` L36-L43 at `f97c3fc4`](../evidence/a-folder-of-pythonpath-that-does-not-exist-is-a-project-error/import-line-fixes-rating/probe.out), [`probe.sh` at `f97c3fc4`](../evidence/a-folder-of-pythonpath-that-does-not-exist-is-a-project-error/import-line-fixes-rating/probe.sh) |
| a key in a file gives a project error, because purba finds the file itself | [the record of configuration, L75 at `e7075189`](https://github.com/kalonji-tools/purba/blob/e7075189/docs/decisions/purba-reads-configuration-from-six-levels.md?plain=1#L75) |
| `scr` is one edit from `src`, and a word of three characters is near within one edit | [the record of the nearest name, L49-L50 at `e7075189`](https://github.com/kalonji-tools/purba/blob/e7075189/docs/decisions/purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query.md?plain=1#L49-L50) |
| on criterion 8, what the line tells, the line of a folder that does not exist that names the nearest folder scored 5.00 beside 4.00, for each rater | [`means.txt` L1, L4-L5 at `f97c3fc4`](../evidence/a-folder-of-pythonpath-that-does-not-exist-is-a-project-error/import-line-fixes-rating/means.txt), [`issuecomment-8118808795.md` L3, L5-L6, L17](../evidence/a-folder-of-pythonpath-that-does-not-exist-is-a-project-error/import-line-fixes-rating/issuecomment-8118808795.md) |

## Considered Options

- **A folder of `pythonpath` that does not exist is an invocation error, with exit 3.** A key in a file gives a project error.
- **A project error for each module, as the prototype printed in [`README.md` L89 at `cc2adeea`](../evidence/a-folder-of-pythonpath-that-does-not-exist-is-a-project-error/import-prototype/README.md).** Each module gets the same line.
- **The words A of the second rating, which name no near folder.** They scored lower than the words B on the line of a folder that does not exist, for each rater.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** configuration

**A folder of `pythonpath` that does not exist is a [project error](../../CONTEXT.md#project-error).**
A key in a file gives a project error, because purba finds the file itself.

- **The error names `pyproject.toml`, and purba exits 4 before any module runs.** A project error for each module gives each module the same line.
- **The line names the folder once, and also names the nearest folder, in the words below.** It takes the words B of the second rating. The second rating scored the line that names the nearest folder above the line that names none. [purba names every name the fewest edits from an unknown word](purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query.md#decision-outcome) decides which folder is nearest.

  ```text
  pythonpath under [tool.purba] names <folder>, which is no folder of the root; the nearest is <name>
  ```
- **The nearest folder is one that sits beside the folder that does not exist.** For `a/lob`, purba looks in `a/`. A `/` at the end of an item counts as no edit. An item that is no string, or is `/`, gets no nearest folder.
- **An item that is no string, a file, a path outside the root or a path with `..` gives the line above.** [purba puts the folders of pythonpath after the base folder](purba-puts-the-folders-of-pythonpath-after-the-base-folder.md#decision-outcome) admits only folders of the root.
- **A value that is no list gives `pythonpath under [tool.purba] is <kind>; write a list, such as ["src"]`.** These are the words of `test-files`.

**Downside:**

- **"which is no folder of the root" reads awkwardly to each rater of the second rating,** in [`issuecomment-8118808795.md` L27](../evidence/a-folder-of-pythonpath-that-does-not-exist-is-a-project-error/import-line-fixes-rating/issuecomment-8118808795.md).
- **No rater saw the line of a value that is no list.**
- **purba refuses an item with `..`, also when it leads to a folder of the root.** `src/../lib` gets the line although `lib` exists.

## Confirmation

In `tests/imports.bats`, `mise run test:wheel` checks both lines.
It checks there that no module runs, and that each other error of the project's file prints too.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) gives the dial `pythonpath` to assertion.

[How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637) decided this record.
[Do the candidates for the name of a test module, its folder on `sys.path` and the import roots hold?](https://github.com/kalonji-tools/purba/issues/1846) and [How do raters who know nothing of the design score the lines of a failed import and of a missing folder of `pythonpath`, with the fixes that the first rating asked for?](https://github.com/kalonji-tools/purba/issues/1851) measured it.

## Evidence

- **[import-answers](../evidence/a-folder-of-pythonpath-that-does-not-exist-is-a-project-error/import-answers/).** The agent's table of the answers on [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637), as it read on 2026-12-27.
- **[import-decision](../evidence/a-folder-of-pythonpath-that-does-not-exist-is-a-project-error/import-decision/).** The agent's spec on [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637), as it read on 2026-12-27. It reads `main` at `e7075189`.
- **[import-prototype](../evidence/a-folder-of-pythonpath-that-does-not-exist-is-a-project-error/import-prototype/).** A file of the branch `proto/1846-import-names` at `cc2adeea`: its `proto/1846/README.md`.
- **[import-line-fixes-rating](../evidence/a-folder-of-pythonpath-that-does-not-exist-is-a-project-error/import-line-fixes-rating/).** The agent's findings on [How do raters who know nothing of the design score the lines of a failed import and of a missing folder of `pythonpath`, with the fixes that the first rating asked for?](https://github.com/kalonji-tools/purba/issues/1851), as they read on 2026-12-27. It holds `proto/1851/ratings/means.txt` of the branch `proto/1851-line-fixes` at `f97c3fc4`, and its `proto/1851/probes/probe.sh` and `proto/1851/probes/probe.out` as `probe.sh` and `probe.out`.

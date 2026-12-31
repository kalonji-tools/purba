# purba puts the folders of pythonpath after the base folder

## Context and Problem Statement

[purba puts a test module's base folder first on sys.path](purba-puts-a-test-modules-base-folder-first-on-sys-path.md#decision-outcome) lets a test import a module beside it.
Code in no base folder, as in a `src/` layout or at the root, then fails to import unless it is installed.
`main`, `folder`, `package` and `root` name the candidates of the prototype, in [`README.md` L9-L14 at `cc2adeea`](../evidence/purba-puts-the-folders-of-pythonpath-after-the-base-folder/import-prototype/README.md).

| fact | source |
|---|---|
| under `main`, `folder` and `package`, code at the root that is not installed and a `src/` layout fail to import; each passes under each candidate when the prototype's roots name `.` or `src` | [`README.md` L65, L67, L80-L81 at `cc2adeea`](../evidence/purba-puts-the-folders-of-pythonpath-after-the-base-folder/import-prototype/README.md) |
| pytest's `pythonpath` adds its folders to the head of `sys.path` for the session, with no check that each exists, and its `prepend` mode then inserts the root of each test module at `sys.path[0]` | [`reference.rst` L2389-L2397 at pytest 9.2.0](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/reference/reference.rst?plain=1#L2389-L2397), [`config/__init__.py` L1543-L1547](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/config/__init__.py#L1543-L1547), [`pathlib.py` L634-L636](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/pathlib.py#L634-L636) |
| on criterion 9, what the key tells, `pythonpath` scored 4.33 and `import-roots` 3.33 | [`means.txt` L11-L12 at `11f3dfec`](../evidence/purba-puts-the-folders-of-pythonpath-after-the-base-folder/import-words-rating/means.txt), [`issuecomment-8117396563.md` L5-L6, L20](../evidence/purba-puts-the-folders-of-pythonpath-after-the-base-folder/import-words-rating/issuecomment-8117396563.md) |

## Considered Options

- **The key `import-roots`.** It scored below `pythonpath` on what the key tells.
- **No setting.** A `src/` layout and code at the root that is not installed then fail.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** assertion, configuration, execution

**purba puts the folders of `pythonpath` after the [base folder](../../CONTEXT.md#base-folder).**
With them, a `src/` layout and code at the root that is not installed pass.

- **`pythonpath` under `[tool.purba]` lists folders of the root, and holds none by default.** `pythonpath` scored above `import-roots` on what the key tells. purba takes pytest's key, and its order: the root of a test module comes before the folders of `pythonpath`. purba departs where a folder does not exist: pytest puts it on `sys.path` as it is, and [a folder of pythonpath that does not exist is a project error](a-folder-of-pythonpath-that-does-not-exist-is-a-project-error.md#decision-outcome) refuses it.

  [purba refuses a file that hides another module](purba-refuses-a-file-that-hides-another-module.md#decision-outcome) refuses a file in a folder of `pythonpath` that hides another module.
- **`pythonpath` sits only under `[tool.purba]`.** Python's own `PYTHONPATH` covers a shell, and reaches the processes of purba, in [`README.md` L48, L87 at `cc2adeea`](../evidence/purba-puts-the-folders-of-pythonpath-after-the-base-folder/import-prototype/README.md). [purba reads configuration from six levels](purba-reads-configuration-from-six-levels.md#decision-outcome) keeps the key in the project's file. That `pythonpath` sits only under `[tool.purba]` is a judgement, which no round put to the person.

**Downside:**

- **The key does not say that its folders are relative to the root,** as each rater of the first rating found, in [`issuecomment-8117396563.md` L29](../evidence/purba-puts-the-folders-of-pythonpath-after-the-base-folder/import-words-rating/issuecomment-8117396563.md).
- **loguru's `pyproject.toml` holds `[tool.purba.tags]` and no `[tool.purba]`, so `pythonpath = ["."]` written at the end of the file lands in `[tool.purba.tags]`.** Rater 1 of the second rating found it, in [`issuecomment-8118808795.md` L28](../evidence/purba-puts-the-folders-of-pythonpath-after-the-base-folder/import-line-fixes-rating/issuecomment-8118808795.md). The check of tags then reads the key as a tag, and asks for its meaning in a string, in [`tag.rs` L36-L40 at `e7075189`](https://github.com/kalonji-tools/purba/blob/e7075189/crates/selection/src/tag.rs#L36-L40). That line does not say that `pythonpath` belongs under `[tool.purba]`, and no run printed it.

## Confirmation

`mise run test:wheel` checks in `tests/imports.bats` that a test imports from `src` and from the root.
It checks there the order of the folders on `sys.path`, and that their paths hold no `.` and no last `/`.
It checks there that a folder can be a symbolic link to a folder outside the root.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) gives it to assertion.

[How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637) decided this record.
[Do the candidates for the name of a test module, its folder on `sys.path` and the import roots hold?](https://github.com/kalonji-tools/purba/issues/1846) and [How do raters who know nothing of the design score the key of the import roots, and the lines that tell a tester why the import of a test module failed or was refused?](https://github.com/kalonji-tools/purba/issues/1849) measured it.

[purba says where it finds a module that a test fails to import](purba-says-where-it-finds-a-module-that-a-test-fails-to-import.md#decision-outcome) says which folder to add to `pythonpath`.

## Evidence

- **[import-answers](../evidence/purba-puts-the-folders-of-pythonpath-after-the-base-folder/import-answers/).** The agent's table of the answers on [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637), as it read on 2026-12-27.
- **[import-decision](../evidence/purba-puts-the-folders-of-pythonpath-after-the-base-folder/import-decision/).** The agent's spec on [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637), as it read on 2026-12-27. It reads `main` at `e7075189`.
- **[import-prototype](../evidence/purba-puts-the-folders-of-pythonpath-after-the-base-folder/import-prototype/).** A file of the branch `proto/1846-import-names` at `cc2adeea`: its `proto/1846/README.md`.
- **[import-words-rating](../evidence/purba-puts-the-folders-of-pythonpath-after-the-base-folder/import-words-rating/).** The agent's findings on [How do raters who know nothing of the design score the key of the import roots, and the lines that tell a tester why the import of a test module failed or was refused?](https://github.com/kalonji-tools/purba/issues/1849), as they read on 2026-12-27. It holds `proto/1849/ratings/means.txt` of the branch `proto/1849-import-words` at `11f3dfec`.
- **[import-line-fixes-rating](../evidence/purba-puts-the-folders-of-pythonpath-after-the-base-folder/import-line-fixes-rating/).** The agent's findings on [How do raters who know nothing of the design score the lines of a failed import and of a missing folder of `pythonpath`, with the fixes that the first rating asked for?](https://github.com/kalonji-tools/purba/issues/1851), as they read on 2026-12-27.
